/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

pub mod acl;
pub mod filter;
pub mod lockinfo;
pub mod mkcol;
pub mod propertyupdate;
pub mod propfind;
pub mod report;

#[cfg(all(test, uumail_tests))]
#[rustfmt::skip]
#[path = "../../../../../uumail-tests/unit/dav-proto/src/requests/tests.rs"]
mod tests;
