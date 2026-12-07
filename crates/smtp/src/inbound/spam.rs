/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

use crate::core::Session;
use common::{config::mailstore::spamfilter::SpamFilterAction, network::SessionStream};
use mail_auth::{ArcOutput, DkimOutput, DmarcResult, dkim2::Dkim2Output, dmarc::Policy};
use mail_parser::Message;
use spam_filter::{
    MessageTexts, SpamFilterInput,
    analysis::{
        init::SpamFilterInit,
        score::{SpamFilterAnalyzeScore, SpamFilterScore},
    },
};

impl<T: SessionStream> Session<T> {
    pub async fn spam_classify<'x>(
        &'x self,
        message: &'x Message<'x>,
        dkim_result: &'x [DkimOutput<'x>],
        dkim2_result: Option<&'x Dkim2Output<'x>>,
        arc_result: Option<&'x ArcOutput<'x>>,
        dmarc_result: Option<&'x DmarcResult>,
        dmarc_policy: Option<&'x Policy>,
    ) -> SpamFilterAction<SpamFilterScore> {
        let server = &self.server;
        let texts = MessageTexts::new(message, server.core.spam.text_limits);
        let mut ctx = server.spam_filter_init(self.build_spam_input(
            message,
            &texts,
            dkim_result,
            dkim2_result,
            arc_result,
            dmarc_result,
            dmarc_policy,
        ));

        if !self.is_authenticated() {
            // Spam classification
            server.spam_filter_classify(&mut ctx).await
        } else {
            // Do not classify authenticated sessions
            SpamFilterAction::Disabled
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_spam_input<'x>(
        &'x self,
        message: &'x Message<'x>,
        texts: &'x MessageTexts<'x>,
        dkim_result: &'x [DkimOutput<'x>],
        dkim2_result: Option<&'x Dkim2Output<'x>>,
        arc_result: Option<&'x ArcOutput>,
        dmarc_result: Option<&'x DmarcResult>,
        dmarc_policy: Option<&'x Policy>,
    ) -> SpamFilterInput<'x> {
        SpamFilterInput {
            message,
            texts,
            span_id: self.data.session_id,
            arc_result,
            spf_ehlo_result: self.data.spf_ehlo.as_ref(),
            spf_mail_from_result: self.data.spf_mail_from.as_ref(),
            dkim_result,
            dkim2_result,
            dmarc_result,
            dmarc_policy,
            iprev_result: self.data.iprev.as_ref(),
            remote_ip: self.data.remote_ip,
            ehlo_domain: self.data.helo_domain.as_str().into(),
            authenticated_as: self.data.authenticated_as.as_ref().map(|a| a.name()),
            asn: self.data.asn_geo_data.asn.as_ref().map(|a| a.id),
            country: self.data.asn_geo_data.country.as_deref(),
            is_tls: self.stream.is_tls(),
            env_from: self
                .data
                .mail_from
                .as_ref()
                .map(|m| m.address_lcase.as_str())
                .unwrap_or_default(),
            env_from_flags: self
                .data
                .mail_from
                .as_ref()
                .map(|m| m.flags)
                .unwrap_or_default(),
            env_rcpt_rewritten_to: self
                .data
                .rcpt_to
                .iter()
                .map(|r| r.address_lcase.as_str())
                .collect(),
            env_rcpt_orig_to: self.data.rcpt_to.iter().map(|r| r.orig_address()).collect(),
            is_test: false,
            is_train: false,
        }
    }
}

/// A second opinion on a mail the built-in classifier was unsure about.
///
/// Returns the score to use and a header to add, or `None` when the guard is off, the mail is
/// outside the band worth asking about, no provider is configured, or the budget is spent. A
/// `spam` verdict only ever raises the score (mail lands in Junk, it is never rejected or
/// discarded), and only at the configured confidence.
pub(super) async fn ai_spam_second_opinion(
    message: &mail_parser::Message<'_>,
    score: f32,
    spam_threshold: f32,
) -> Option<(f32, String)> {
    let config = common::ai::config();
    let guard = &config.spam;
    if !guard.enable || guard.escalate_at <= 0.0 {
        return None;
    }
    if score < guard.min_score || score >= guard.max_score {
        return None;
    }
    let provider = config.provider_for("", guard.provider_id.as_deref())?;

    // Budget: one shared pot for the deployment, so a spam wave cannot cost a fortune.
    let mut probe = provider.clone();
    probe.daily_requests = guard.daily_requests;
    probe.daily_tokens = 0;
    if common::ai::usage::allowed("spam-guard", &probe).is_err() {
        return None;
    }

    let digest = spam_digest(message, guard.max_chars);
    let (verdict, tokens) = common::ai::spam_verdict(provider, guard, &digest)
        .await
        .map_err(|err| {
            trc::event!(
                Spam(trc::SpamEvent::Classify),
                Result = "ai-error",
                Reason = err.to_string(),
            );
            err
        })
        .ok()?;
    common::ai::usage::record_success("spam-guard", tokens);

    trc::event!(
        Spam(trc::SpamEvent::Classify),
        Result = if verdict.spam { "ai-spam" } else { "ai-ham" },
        Reason = format!("{} (score {score:.1}, confidence {:.2})", verdict.reason, verdict.confidence),
    );

    if verdict.spam && verdict.confidence >= guard.escalate_at {
        // Just enough that `is_spam` turns true, so delivery files it under Junk.
        let raised = score.max(spam_threshold + 0.5);
        Some((
            raised,
            format!(
                "X-UUMail-AI-Spam: spam; confidence={:.2}; reason={}\r\n",
                verdict.confidence,
                header_safe(&verdict.reason)
            ),
        ))
    } else {
        None
    }
}

/// The parts of a mail a spam model needs, cut to `max_chars`.
fn spam_digest(message: &mail_parser::Message<'_>, max_chars: usize) -> String {
    let addresses = |list: Option<mail_parser::AddressList<'_>>| {
        list.map(|list| {
            list.iter()
                .map(|address| match address {
                    mail_parser::Address::Mailbox(mailbox) => {
                        mailbox.address().unwrap_or_default().to_string()
                    }
                    mail_parser::Address::Group(group) => group
                        .mailboxes()
                        .filter_map(|mailbox| mailbox.address())
                        .collect::<Vec<_>>()
                        .join(", "),
                })
                .filter(|address| !address.is_empty())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
    };
    let mut digest = String::with_capacity(512);
    for (name, value) in [
        ("From", addresses(message.from())),
        ("To", addresses(message.to())),
        ("Reply-To", addresses(message.reply_to())),
        ("Subject", message.subject().unwrap_or_default().to_string()),
    ] {
        if !value.is_empty() {
            digest.push_str(name);
            digest.push_str(": ");
            digest.push_str(&value);
            digest.push('\n');
        }
    }
    let limit = if max_chars == 0 { 3000 } else { max_chars };
    let mut left = limit.saturating_sub(digest.len());
    for part in message.text_bodies() {
        if left == 0 {
            break;
        }
        let text: String = part.chars().take(left).collect();
        left = left.saturating_sub(text.chars().count());
        digest.push_str(&text);
        digest.push('\n');
    }
    digest
}

/// Header values cannot hold control characters or newlines.
fn header_safe(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(160)
        .collect()
}
