/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

//! Bot mailboxes: an owner writes to `bot-<owner>-<nickname>@<domain>` and a model answers.
//!
//! The whole feature is driven from here, in the background, after the instruction has been
//! delivered: nothing runs on the SMTP hot path beyond spawning this task. See `docs/ai-bots.md`.
//!
//! Safety properties that hold no matter what the model says:
//!
//! - only the owner's mail reaches a bot (`deliver_message` refuses everything else);
//! - bots cannot authenticate, so this module is the only thing that can make one speak;
//! - the answer is addressed to the owner and nowhere else;
//! - a message that already came from a bot or is an auto-reply is never answered, so two bots
//!   cannot talk to each other.

use common::{Server, ai, auth::BuildAccessToken};
use mail_builder::{
    MessageBuilder,
    headers::{HeaderType, address::Address},
    mime::make_boundary,
};
use mail_parser::MessageParser;
use registry::schema::enums::Permission;
use utils::DomainPart;

use crate::{
    mailbox::INBOX_ID,
    message::{
        delivery::SenderAuthentication,
        ingest::{EmailIngest, IngestEmail, IngestSource},
    },
};

/// How much of the instruction is sent to the model.
const MAX_INSTRUCTION_LEN: usize = 12_000;
/// Longest answer accepted, so a runaway model cannot fill a mailbox with one message.
const MAX_ANSWER_LEN: usize = 64_000;

/// Starts answering one message delivered to a bot mailbox. Never blocks delivery.
pub fn spawn(server: &Server, bot_address: &str, owner: &str, raw_message: &[u8], session_id: u64) {
    let server = server.clone();
    let bot_address = bot_address.to_string();
    let owner = owner.to_string();
    let raw_message = raw_message.to_vec();
    tokio::spawn(async move {
        if let Err(err) = answer(&server, &bot_address, &owner, &raw_message, session_id).await {
            trc::event!(
                MessageIngest(trc::MessageIngestEvent::Error),
                Details = format!("Bot {bot_address} could not answer: {err}"),
                SpanId = session_id,
                CausedBy = trc::location!()
            );
        }
    });
}

async fn answer(
    server: &Server,
    bot_address: &str,
    owner: &str,
    raw_message: &[u8],
    session_id: u64,
) -> Result<(), String> {
    let Some(message) = MessageParser::new().parse(raw_message) else {
        return Err("the instruction is not a parsable message".to_string());
    };

    // Never answer a bot or an auto-reply: two bots writing to each other would never stop, and an
    // out-of-office reply is not an instruction.
    let headers = message.headers();
    if headers.contains("X-UUMail-Bot") || headers.contains("Auto-Submitted") {
        return Ok(());
    }

    let config = ai::config();
    let Some(bot) = config.bot(bot_address) else {
        return Ok(());
    };
    if !bot.enable || !bot.allows(ai::BotFeature::Reply) {
        return Ok(());
    }

    let domain = bot_address.domain_part();
    let Some(provider) = config.provider_for(domain, bot.provider_id.as_deref()) else {
        return Err(format!("no AI provider is configured for `{domain}`"));
    };

    // Stop before spending anything once the bot is out of budget or keeps failing.
    if let Err(limit) = ai::usage::allowed(bot_address, provider) {
        trc::event!(
            MessageIngest(trc::MessageIngestEvent::Error),
            Details = format!(
                "Bot {bot_address} is not answering: it reached {}.",
                limit.as_str()
            ),
            SpanId = session_id,
        );
        return Ok(());
    }

    let instruction = instruction_text(&message);
    if instruction.trim().is_empty() {
        return Ok(());
    }

    let subject = message.subject().unwrap_or_default();
    let user_prompt = if subject.is_empty() {
        instruction
    } else {
        format!("Subject: {subject}\n\n{instruction}")
    };

    let (answer, tokens) = match ai::complete(provider, &bot.prompt, &user_prompt, 0).await {
        Ok(answer) => answer,
        Err(err) => {
            let cut_off = ai::usage::record_failure(bot_address);
            return Err(if cut_off {
                format!("{err} (the bot is off for the rest of the day after repeated failures)")
            } else {
                err
            });
        }
    };
    ai::usage::record_success(bot_address, tokens);

    match bot.reply_mode {
        ai::ReplyMode::Silent => {
            trc::event!(
                MessageIngest(trc::MessageIngestEvent::Error),
                Details = format!("Bot {bot_address} produced an answer but replyMode is silent."),
                SpanId = session_id,
            );
            Ok(())
        }
        // A draft without an owner-facing mailbox list would be invisible, so it is delivered as a
        // reply for now; see docs/ai-bots.md §8.
        ai::ReplyMode::Reply | ai::ReplyMode::Draft => {
            let reply = build_reply(&message, bot_address, owner, &bot.nickname, &answer)?;
            deliver(server, bot_address, owner, &reply, session_id).await
        }
    }
}

/// The instruction as text: the decoded text parts of the message, trimmed to a sane size.
fn instruction_text(message: &mail_parser::Message<'_>) -> String {
    let mut text = String::new();
    for part in message.text_bodies() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(part.as_ref());
        if text.len() >= MAX_INSTRUCTION_LEN {
            break;
        }
    }
    if text.len() > MAX_INSTRUCTION_LEN {
        text.truncate(MAX_INSTRUCTION_LEN);
    }
    text
}

fn build_reply(
    original: &mail_parser::Message<'_>,
    bot_address: &str,
    owner: &str,
    nickname: &str,
    answer: &str,
) -> Result<Vec<u8>, String> {
    let answer = if answer.len() > MAX_ANSWER_LEN {
        let mut truncated = answer.to_string();
        truncated.truncate(MAX_ANSWER_LEN);
        truncated
    } else {
        answer.to_string()
    };

    let subject = match original.subject() {
        Some(subject) if !subject.is_empty() => {
            if subject.to_ascii_lowercase().starts_with("re:") {
                subject.to_string()
            } else {
                format!("Re: {subject}")
            }
        }
        _ => format!("Re: message to {nickname}"),
    };

    let mut builder = MessageBuilder::new()
        .from(Address::from((nickname, bot_address)))
        .to(owner)
        .subject(subject)
        .message_id(format!("{}@{}", make_boundary("."), bot_address.domain_part()))
        .header("Auto-Submitted", HeaderType::Text("auto-replied".into()))
        .header("X-UUMail-Bot", HeaderType::Text(bot_address.into()))
        .header("X-UUMail-Bot-Owner", HeaderType::Text(owner.into()));
    if let Some(message_id) = original.message_id() {
        // mail_parser strips the angle brackets; threading needs them back.
        builder = builder.header("In-Reply-To", HeaderType::Text(format!("<{message_id}>").into()));
    }
    builder
        .text_body(answer)
        .write_to_vec()
        .map_err(|err| format!("could not build the answer: {err}"))
}

/// Puts the answer in the owner's inbox. Local delivery, so no SMTP, DKIM or spam path is involved.
async fn deliver(
    server: &Server,
    bot_address: &str,
    owner: &str,
    raw_message: &[u8],
    session_id: u64,
) -> Result<(), String> {
    let owner_id = server
        .account_id_from_email(owner, false)
        .await
        .map_err(|err| format!("owner lookup failed: {err}"))?
        .ok_or_else(|| format!("`{owner}` is not a local account"))?;

    // `email_ingest` refuses a message it does not get the parse of; it would otherwise
    // re-parse for every recipient.
    let parsed = MessageParser::new()
        .parse(raw_message)
        .ok_or_else(|| "the answer is not a parsable message".to_string())?;

    let access_token = server
        .access_token(owner_id)
        .await
        .map_err(|err| format!("owner access token: {err}"))?
        .build()
        .assert_has_permission(Permission::EmailReceive)
        .map_err(|err| format!("owner may not receive email: {err}"))?;

    server
        .email_ingest(IngestEmail {
            raw_message,
            blob_hash: None,
            message: Some(&parsed),
            access_token: &access_token,
            mailbox_ids: vec![INBOX_ID],
            keywords: vec![],
            received_at: None,
            source: IngestSource::Smtp {
                deliver_to: owner,
                envelope_from: bot_address,
                sender_authentication: SenderAuthentication::Submission,
                is_spam: false,
            },
            metadata: None,
            session_id,
        })
        .await
        .map(|_| ())
        .map_err(|err| format!("could not deliver the answer: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTRUCTION: &[u8] = b"From: albertxu@freelamp.com\r\n\
To: bot-albertxu-editor@freelamp.com\r\n\
Subject: hello\r\n\
Message-ID: <abc@freelamp.com>\r\n\
\r\n\
please write the reply\r\n";

    #[test]
    fn the_answer_goes_to_the_owner_and_nowhere_else() {
        let original = MessageParser::new().parse(INSTRUCTION).expect("parses");
        let reply = build_reply(
            &original,
            "bot-albertxu-editor@freelamp.com",
            "albertxu@freelamp.com",
            "editor",
            "Here is the reply.",
        )
        .expect("builds");
        assert!(
            MessageParser::new().parse(&reply).is_some(),
            "the answer has to parse back: {}",
            String::from_utf8_lossy(&reply)
        );
        let reply = String::from_utf8_lossy(&reply);

        assert!(reply.contains("To: <albertxu@freelamp.com>"), "{reply}");
        assert!(reply.contains("<bot-albertxu-editor@freelamp.com>"), "{reply}");
        assert!(reply.contains("Subject: Re: hello"), "{reply}");
        assert!(reply.contains("In-Reply-To: <abc@freelamp.com>"), "{reply}");
        assert!(reply.contains("Auto-Submitted: auto-replied"), "{reply}");
        assert!(reply.contains("X-UUMail-Bot: bot-albertxu-editor@freelamp.com"), "{reply}");
        assert!(reply.contains("Here is the reply."), "{reply}");
        assert!(!reply.contains("simon@"), "the answer must not name anyone else");
    }

    #[test]
    fn the_instruction_is_the_text_of_the_message() {
        let original = MessageParser::new().parse(INSTRUCTION).expect("parses");
        assert_eq!(instruction_text(&original).trim(), "please write the reply");
    }
}
