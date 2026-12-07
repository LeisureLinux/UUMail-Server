/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

//! `AssistProvider/*`: the server's assistant providers, as the desktop client manages them.
//!
//! The shapes come from `apps/desktop/src/backend/assistConvert.ts` of UUMail-Client: a provider
//! is `{ id, name, kind, scope, baseUrl, hasKey, keyHint, model, fastModel, quota, connected }`,
//! and a patch names only the fields it changes. A `null` is treated like an absent field, so a
//! value can be changed but not blanked; nothing in the client does that today.

use utils::map::vec_map::VecMap;

#[derive(Debug)]
pub enum AssistRequest {
    ProviderGet(AssistProviderGetRequest),
    ProviderSet(Box<AssistProviderSetRequest>),
    ProviderModels(AssistProviderModelsRequest),
    Compose(AssistComposeRequest),
}

/// `Assist/compose`: what the page passes on for writing or rewriting a draft. The fields are the
/// ones the client keeps for a server-side assistant (`KEPT` in its `assist_ops.rs`).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct AssistComposeRequest {
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    /// `write`, `rewrite` or `adjust`.
    pub mode: Option<String>,
    pub instruction: Option<String>,
    pub preset: Option<String>,
    pub text: Option<String>,
    pub subject: Option<String>,
    #[serde(rename = "wantSubject")]
    pub want_subject: Option<bool>,
    pub language: Option<String>,
    #[serde(rename = "replyToEmailId")]
    pub reply_to_email_id: Option<String>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct AssistProviderGetRequest {
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    pub ids: Option<Vec<String>>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct AssistProviderSetRequest {
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    pub create: Option<VecMap<String, AssistProviderPatch>>,
    pub update: Option<VecMap<String, AssistProviderPatch>>,
    pub destroy: Option<Vec<String>>,
}

/// Only the fields a client may set.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssistProviderPatch {
    pub name: Option<String>,
    pub kind: Option<String>,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub fast_model: Option<String>,
    pub input_price_per_million: Option<f64>,
    pub output_price_per_million: Option<f64>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct AssistProviderModelsRequest {
    #[serde(rename = "accountId")]
    pub account_id: Option<String>,
    #[serde(rename = "providerId")]
    pub provider_id: Option<String>,
}
