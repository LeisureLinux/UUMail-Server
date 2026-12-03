/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

pub mod kv;
pub mod read;
pub mod transform;
mod uid;
pub mod write;

pub use read::DecodeError;
pub use uid::Uid;

#[cfg(all(test, uumail_tests))]
#[rustfmt::skip]
#[path = "../../../../../uumail-tests/unit/fdb/src/codec/tests.rs"]
mod tests;
