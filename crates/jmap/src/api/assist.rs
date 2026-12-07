/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

//! `AssistProvider/get|set|models`: the assistant providers the desktop client manages.
//!
//! The providers live in `/etc/uumail/ai-bots.json` (see [`common::ai`]), not in the registry, so
//! these three methods are the whole registry surface the client needs: the file is read, edited
//! and written back atomically.

use common::{Server, ai};
use jmap_proto::request::assist::{
    AssistComposeRequest, AssistProviderGetRequest, AssistProviderModelsRequest,
    AssistProviderPatch, AssistProviderSetRequest,
};
use jmap_tools::{Null, Value};
use serde_json::{Map, Value as Json, json};

/// Builds the `jmap_tools` value the response machinery carries, from ordinary JSON.
fn to_value(payload: &Json) -> trc::Result<Value<'static, Null, Null>> {
    let text = serde_json::to_string(payload).map_err(|err| {
        trc::EventType::Server(trc::ServerEvent::ThreadError)
            .into_err()
            .details(format!("could not encode the assistant answer: {err}"))
    })?;
    Value::parse_json(&text)
        .map(Value::into_owned)
        .map_err(|err| {
            trc::EventType::Server(trc::ServerEvent::ThreadError)
                .into_err()
                .details(format!("could not decode the assistant answer: {err}"))
        })
}

fn provider_json(provider: &ai::AiProvider) -> Json {
    let key_hint = if provider.api_key.is_empty() {
        Json::Null
    } else {
        let tail: String = provider.api_key.chars().rev().take(4).collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        Json::String(format!("…{tail}"))
    };
    json!({
        "id": provider.id,
        "name": if provider.description.trim().is_empty() {
            provider.id.clone()
        } else {
            provider.description.clone()
        },
        "kind": provider.kind.as_str(),
        "scope": "server",
        "baseUrl": if provider.host.trim().is_empty() {
            Json::Null
        } else {
            Json::String(provider.host.clone())
        },
        "hasKey": !provider.api_key.is_empty(),
        "keyHint": key_hint,
        "model": provider.model_chat,
        "fastModel": provider.model_cheap,

        "quota": {
            "requestsPerDay": provider.daily_requests,
            "tokensPerDay": provider.daily_tokens,
        },
        "connected": true,
        "enable": provider.enable,
        "features": provider.features.iter().map(|feature| feature.as_str()).collect::<Vec<_>>(),
        "inputPricePerMillion": if provider.input_price_per_million > 0.0 {
            Json::from(provider.input_price_per_million)
        } else {
            Json::Null
        },
        "outputPricePerMillion": if provider.output_price_per_million > 0.0 {
            Json::from(provider.output_price_per_million)
        } else {
            Json::Null
        },
    })
}

fn new_id(config: &ai::AiConfig) -> String {
    let mut index = config.providers.len() + 1;
    loop {
        let candidate = format!("provider-{index}");
        if !config.providers.iter().any(|provider| provider.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

fn apply(provider: &mut ai::AiProvider, patch: &AssistProviderPatch) {
    if let Some(name) = patch.name.as_deref() {
        provider.description = name.trim().to_string();
    }
    if let Some(kind) = patch.kind.as_deref()
        && let Some(kind) = ai::ProviderKind::parse(kind)
    {
        provider.kind = kind;
    }
    if let Some(base_url) = patch.base_url.as_deref() {
        provider.host = base_url.trim().to_string();
    }
    if let Some(api_key) = patch.api_key.as_deref() {
        provider.api_key = api_key.trim().to_string();
    }
    if let Some(model) = patch.model.as_deref() {
        provider.model_chat = model.trim().to_string();
    }
    if let Some(model) = patch.fast_model.as_deref() {
        provider.model_cheap = model.trim().to_string();
    }
    if provider.host.trim().is_empty() {
        provider.host = provider.kind.default_host().to_string();
    }
}

pub async fn provider_get(
    _server: &Server,
    req: AssistProviderGetRequest,
) -> trc::Result<Value<'static, Null, Null>> {
    let config = ai::config();
    let wanted = req.ids.as_ref();
    let list: Vec<Json> = config
        .providers
        .iter()
        .filter(|provider| wanted.is_none_or(|ids| ids.iter().any(|id| id == &provider.id)))
        .map(provider_json)
        .collect();
    to_value(&json!({
        "accountId": req.account_id.unwrap_or_default(),
        "list": list,
        "notFound": Vec::<String>::new(),
    }))
}

pub async fn provider_set(
    _server: &Server,
    req: AssistProviderSetRequest,
) -> trc::Result<Value<'static, Null, Null>> {
    let mut config = (*ai::config()).clone();
    let mut created = Map::new();
    let mut updated = Map::new();
    let mut destroyed: Vec<Json> = Vec::new();
    let mut not_created = Map::new();
    let mut not_updated = Map::new();
    let mut not_destroyed = Map::new();

    for (client_id, patch) in req.create.into_iter().flatten() {
        if patch
            .kind
            .as_deref()
            .and_then(ai::ProviderKind::parse)
            .is_none()
        {
            not_created.insert(
                client_id,
                json!({ "type": "invalidProperties", "description": "unknown provider kind" }),
            );
            continue;
        }
        let mut provider = ai::AiProvider {
            id: new_id(&config),
            allow_http: true,
            ..Default::default()
        };
        apply(&mut provider, &patch);
        if provider.model_chat.trim().is_empty() {
            not_created.insert(
                client_id,
                json!({
                    "type": "invalidProperties",
                    "properties": ["model"],
                    "description": "a model is required",
                }),
            );
            continue;
        }
        let id = provider.id.clone();
        config.providers.push(provider);
        created.insert(client_id, json!({ "id": id }));
    }

    for (id, patch) in req.update.into_iter().flatten() {
        match config.providers.iter_mut().find(|provider| provider.id == id) {
            Some(provider) => {
                apply(provider, &patch);
                updated.insert(id, Json::Null);
            }
            None => {
                not_updated.insert(id, json!({ "type": "notFound" }));
            }
        }
    }

    for id in req.destroy.into_iter().flatten() {
        let before = config.providers.len();
        config.providers.retain(|provider| provider.id != id);
        // A bot pointing at a removed provider falls back to the domain default.
        for bot in config.bots.iter_mut() {
            if bot.provider_id.as_deref() == Some(id.as_str()) {
                bot.provider_id = None;
            }
        }
        if config.providers.len() == before {
            not_destroyed.insert(id, json!({ "type": "notFound" }));
        } else {
            destroyed.push(Json::String(id));
        }
    }

    if let Err(err) = ai::save(&config) {
        return Err(trc::EventType::Server(trc::ServerEvent::ThreadError)
            .into_err()
            .details(format!("could not write the assistant configuration: {err}")));
    }

    to_value(&json!({
        "accountId": req.account_id.unwrap_or_default(),
        "created": created,
        "updated": updated,
        "destroyed": destroyed,
        "notCreated": not_created,
        "notUpdated": not_updated,
        "notDestroyed": not_destroyed,
    }))
}

pub async fn provider_models(
    _server: &Server,
    req: AssistProviderModelsRequest,
) -> trc::Result<Value<'static, Null, Null>> {
    let config = ai::config();
    let Some(provider) = req
        .provider_id
        .as_deref()
        .and_then(|id| config.provider(id))
    else {
        return Err(trc::EventType::Jmap(trc::JmapEvent::UnknownMethod)
            .into_err()
            .details("no such assistant provider"));
    };
    let models = ai::list_models(provider).await.map_err(|err| {
        trc::EventType::Server(trc::ServerEvent::ThreadError)
            .into_err()
            .details(format!("could not list models: {err}"))
    })?;
    to_value(&json!({
        "accountId": req.account_id.unwrap_or_default(),
        "providerId": provider.id,
        "models": models
            .into_iter()
            .map(|id| json!({ "id": id }))
            .collect::<Vec<_>>(),
    }))
}

/// `Assist/compose`: writes or rewrites a draft. Not streamed — the client asks for one answer
/// when the session publishes no `streamUrl` (`stream_or_call` in its `assist/server.rs`).
pub async fn compose(
    _server: &Server,
    req: AssistComposeRequest,
) -> trc::Result<Value<'static, Null, Null>> {
    let config = ai::config();
    // The first enabled provider that may answer for composing.
    let Some(provider) = config.provider_for_feature("", ai::AssistFeature::Compose) else {
        return Err(trc::EventType::Jmap(trc::JmapEvent::UnknownMethod)
            .into_err()
            .details("no assistant provider is configured"));
    };

    let mode = req.mode.as_deref().unwrap_or("write");
    if !matches!(mode, "write" | "rewrite" | "adjust") {
        return Err(trc::EventType::Jmap(trc::JmapEvent::UnknownMethod)
            .into_err()
            .details(format!("unknown way of writing `{mode}`")));
    }
    let instruction = req.instruction.as_deref().unwrap_or_default().trim();
    let draft = req.text.as_deref().unwrap_or_default().trim();
    if instruction.is_empty() && draft.is_empty() && req.preset.is_none() {
        return Err(trc::EventType::Jmap(trc::JmapEvent::UnknownMethod)
            .into_err()
            .details("nothing to write from"));
    }

    let language = req
        .language
        .as_deref()
        .filter(|language| !language.trim().is_empty())
        .unwrap_or("the language of the instruction");
    let system = format!(
        "You are an email writing assistant.\n\
         - Answer with the mail body only: no greeting about being an assistant, no explanation, \n\
           no mail headers (From/To/Subject).\n\
         - Write in {language}.\n\
         - Never invent facts, numbers, names or links; when something is missing, say what.\n"
    );
    let user = match mode {
        "write" => {
            let preset = req.preset.as_deref().unwrap_or_default().trim();
            if preset.is_empty() {
                format!("Write this mail:\n{instruction}")
            } else {
                format!("Write this mail ({preset}):\n{instruction}")
            }
        }
        _ => format!(
            "Rewrite the draft below following the instruction. Answer with the new body only.\n\n\
             Instruction:\n{instruction}\n\nDraft:\n{draft}"
        ),
    };

    let (text, tokens) = ai::complete(provider, &system, &user, 0)
        .await
        .map_err(|err| {
            trc::EventType::Server(trc::ServerEvent::ThreadError)
                .into_err()
                .details(format!("the assistant could not answer: {err}"))
        })?;

    to_value(&json!({
        "accountId": req.account_id.unwrap_or_default(),
        "text": text,
        "subject": Json::Null,
        "providerId": provider.id,
        "providerName": provider.description,
        "model": provider.model_chat,
        "usage": { "tokens": tokens },
    }))
}
