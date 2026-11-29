/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <contact@freelamp.com>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */

#[cfg(unix)]
pub mod journald;
pub mod log;
pub mod otel;
pub mod stdout;

