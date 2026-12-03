/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

pub mod get;
pub mod page;
pub mod query;
pub mod state;

#[cfg(all(test, uumail_tests))]
#[rustfmt::skip]
#[path = "../../../../../uumail-tests/unit/jmap/src/changes/tests.rs"]
mod tests;
