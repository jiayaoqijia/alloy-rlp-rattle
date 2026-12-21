// Copyright 2026 The alloy-rlp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `alloy-rlp` 0.3.17 gives.
//!
//! A line is `KIND INPUT RESULT`. KIND is a letter, which says what `cases.rs` does with the bytes INPUT, in hexadecimal
//! after an `x`. RESULT is the text that it gives.
//!
//! The inputs are bytes with every first byte, encodings of random values, and such encodings with a mistake: cut off,
//! with a byte changed, put in or taken out, or with a header that isn't the shortest one.

#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod own;

use alloy_rlp::{Encodable, Header};
use std::io::Write;

/// SplitMix64
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> usize {
        (self.next() % limit) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        let text = self.below(3) == 0;
        (0..len).map(|_| if text { b' ' + self.below(90) as u8 } else { self.next() as u8 }).collect()
    }

    fn length(&mut self) -> usize {
        match self.below(8) {
            0 => 0,
            1 | 2 => self.below(5),
            3 => self.below(40),
            4 => 53 + self.below(6),
            5 => 60,
            6 => 254 + self.below(4),
            _ => self.below(90),
        }
    }

    /// A number with a random count of bits
    fn number(&mut self) -> u128 {
        let bits = self.below(129) as u32;
        let number = (self.next() as u128) << 64 | self.next() as u128;
        number.checked_shr(128 - bits).unwrap_or(0)
    }
}

/// A random item, at most `deep` lists deep
fn item(random: &mut Random, deep: usize, out: &mut Vec<u8>) {
    match random.below(if deep == 0 { 5 } else { 8 }) {
        0 => random.number().encode(out),
        1 => (random.below(2) == 0).encode(out),
        2 | 3 => {
            let len = random.length();
            random.bytes(len)[..].encode(out)
        }
        4 => {
            // Up to 32 digits, for U256
            let len = 14 + random.below(20);
            let mut digits = random.bytes(len);
            digits[0] |= 1;
            digits[..].encode(out)
        }
        kind => {
            let mut inside = Vec::new();
            for _ in 0..random.below(6) {
                match kind {
                    5 => (random.number() as u64).encode(&mut inside),
                    6 => (random.number() as u8).encode(&mut inside),
                    _ => item(random, deep - 1, &mut inside),
                }
            }
            Header { list: true, payload_length: inside.len() }.encode(out);
            out.extend_from_slice(&inside);
        }
    }
}

/// A header that need not be the shortest
fn long_header(random: &mut Random, len: usize) -> Vec<u8> {
    let digits = 1 + random.below(8);
    let base = if random.below(2) == 0 { 0xb7 } else { 0xf7 };
    let mut out = vec![base + digits as u8];
    out.extend_from_slice(&(len as u64).to_be_bytes()[8 - digits..]);
    out
}

fn inputs(random: &mut Random) -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    for first in 0..=255 {
        all.push(vec![first]);
        for second in [0, 1, 0x37, 0x38, 0x7f, 0x80, 0x81, 0xc0, 0xff] {
            all.push(vec![first, second]);
        }
        for more in [3, 9, 33, 57, 70] {
            let mut input = vec![first];
            input.extend_from_slice(&random.bytes(more));
            all.push(input);
        }
    }
    for round in 0..3000 {
        let mut input = Vec::new();
        item(random, 3, &mut input);
        if round % 3 == 0 {
            item(random, 1, &mut input);
        }
        all.push(input.clone());
        let at = random.below(input.len() as u64);
        let near = random.below(4).min(at);
        match random.below(5) {
            0 => input.truncate(at),
            1 => input[near] = random.next() as u8,
            2 => input[at] ^= 1 << random.below(8),
            3 => input.insert(near, random.next() as u8 & 0x81),
            _ => {
                input.remove(near);
            }
        }
        all.push(input);
        let len = random.length();
        let mut input = long_header(random, len);
        input.extend_from_slice(&random.bytes(len));
        all.push(input);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261221 };
    let mut lines = 0;
    for (i, input) in inputs(&mut random).into_iter().enumerate() {
        // Every kind for each fourth input, and a few for the others
        let some = random.below(6);
        for (k, &kind) in cases::KINDS.iter().enumerate() {
            if i % 4 != 0 && k % 6 != some {
                continue;
            }
            write!(out, "{} x", kind as char).unwrap();
            for byte in &input {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out, " {}", cases::result(kind, &input)).unwrap();
            lines += 1;
        }
    }
    println!("{lines} cases");
}
