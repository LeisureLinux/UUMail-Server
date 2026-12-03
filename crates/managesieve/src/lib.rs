/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

#![warn(clippy::large_futures)]

pub mod core;
pub mod op;

static SERVER_GREETING: &str = "UUMail ManageSieve at your service.";

#[cfg(all(test, uumail_tests))]
#[rustfmt::skip]
#[path = "../../../../uumail-tests/unit/managesieve/src/tests.rs"]
mod tests;
