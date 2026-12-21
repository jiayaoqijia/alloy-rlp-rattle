// Copyright 2026 The alloy-rlp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The types that the Rust crate has from others. tests/oracle has its own version of this file.

pub use alloy_rlp::{Bytes, U256};

pub fn bytes_of(bytes: &Bytes) -> &[u8] {
    &bytes.0
}

pub fn number_of(number: &U256) -> [u8; 32] {
    number.to_be_bytes()
}
