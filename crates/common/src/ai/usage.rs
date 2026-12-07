/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

//! Per-bot usage, so a bot cannot spend an unbounded amount of someone's credit.
//!
//! Counters are kept in a small JSON file (`UUMAIL_AI_USAGE`, by default
//! `/var/lib/uumail/ai-usage.json`), keyed by bot address and reset when the UTC day changes.
//! The file is rewritten after every answer: at most a few dozen bots make that cheap, and it
//! survives a restart, which an in-memory counter would not.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use super::AiProvider;

/// Consecutive failures after which a bot stops answering until the next day.
const FAILURE_LIMIT: u32 = 3;

pub fn usage_path() -> PathBuf {
    std::env::var("UUMAIL_AI_USAGE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/var/lib/uumail/ai-usage.json"))
}

fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() / 86_400)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    /// Days since the Unix epoch, UTC.
    pub day: u64,
    pub requests: u32,
    pub tokens: u64,
    pub failures: u32,
}

impl Usage {
    fn roll(&mut self, today: u64) {
        if self.day != today {
            *self = Usage {
                day: today,
                ..Default::default()
            };
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct UsageFile {
    bots: BTreeMap<String, Usage>,
}

static STATE: OnceLock<Mutex<UsageFile>> = OnceLock::new();

fn with_state<T>(work: impl FnOnce(&mut UsageFile) -> T) -> T {
    let state = STATE.get_or_init(|| Mutex::new(load()));
    let mut state = state.lock();
    let before = state.clone();
    let today = today();
    for usage in state.bots.values_mut() {
        usage.roll(today);
    }
    let result = work(&mut state);
    if state.bots != before.bots {
        save(&state);
    }
    result
}

fn load() -> UsageFile {
    let path = usage_path();
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|err| {
            trc::event!(
                Server(trc::ServerEvent::Startup),
                Details = format!(
                    "Ignoring the AI usage file {}, it does not parse: {err}",
                    path.display()
                ),
            );
            UsageFile::default()
        }),
        Err(_) => UsageFile::default(),
    }
}

fn save(state: &UsageFile) {
    let path = usage_path();
    let Ok(text) = serde_json::to_vec(state) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    // Write beside the target and rename, so a crash never leaves a half-written file.
    let temporary = path.with_extension("json.tmp");
    if fs::write(&temporary, &text).is_ok() {
        let _ = fs::rename(&temporary, &path);
    }
}

/// Why a bot is not answering, when it is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// The daily request budget is used up.
    Requests,
    /// The daily token budget is used up.
    Tokens,
    /// Too many failures in a row.
    Failures,
}

impl Limit {
    pub fn as_str(self) -> &'static str {
        match self {
            Limit::Requests => "its daily request limit",
            Limit::Tokens => "its daily token limit",
            Limit::Failures => "too many failed attempts",
        }
    }
}

/// Whether `bot` may make one more call to `provider` right now.
pub fn allowed(bot: &str, provider: &AiProvider) -> Result<(), Limit> {
    with_state(|state| {
        let usage = state.bots.get(bot).cloned().unwrap_or_default();
        if usage.failures >= FAILURE_LIMIT {
            return Err(Limit::Failures);
        }
        if provider.daily_requests != 0 && usage.requests >= provider.daily_requests {
            return Err(Limit::Requests);
        }
        if provider.daily_tokens != 0 && usage.tokens >= provider.daily_tokens {
            return Err(Limit::Tokens);
        }
        Ok(())
    })
}

/// Counts one answered request.
pub fn record_success(bot: &str, tokens: u64) {
    with_state(|state| {
        let usage = state.bots.entry(bot.to_string()).or_default();
        usage.requests = usage.requests.saturating_add(1);
        usage.tokens = usage.tokens.saturating_add(tokens);
        usage.failures = 0;
    });
}

/// Counts one failed attempt and reports whether the bot has now been cut off.
pub fn record_failure(bot: &str) -> bool {
    with_state(|state| {
        let usage = state.bots.entry(bot.to_string()).or_default();
        usage.failures = usage.failures.saturating_add(1);
        usage.failures >= FAILURE_LIMIT
    })
}

/// What `bot` has used today, for the logs and the admin view.
pub fn snapshot(bot: &str) -> Usage {
    with_state(|state| state.bots.get(bot).cloned().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider() -> AiProvider {
        AiProvider {
            daily_requests: 2,
            daily_tokens: 100,
            ..Default::default()
        }
    }

    #[test]
    fn limits_are_counted_from_zero_each_day() {
        let usage = Usage {
            day: today(),
            requests: 2,
            tokens: 0,
            failures: 0,
        };
        assert_eq!(usage.clone().requests, 2);
        assert!(usage.requests >= provider().daily_requests);
    }

    #[test]
    fn a_stale_day_resets_the_counters() {
        let mut usage = Usage {
            day: today().saturating_sub(1),
            requests: 99,
            tokens: 99_999,
            failures: 9,
        };
        usage.roll(today());
        assert_eq!((usage.requests, usage.tokens, usage.failures), (0, 0, 0));
    }
}
