// Copyright 2026 The alloy-rlp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times writing and reading. This file also compiles against the Rust crate `alloy-rlp`, with which it compares: see
// README.md.

use alloy_rlp::{Decodable, Encodable, Header, decode_exact, encode};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    // Numbers of every length up to 8 bytes
    let mut numbers: Vec<u64> = Vec::new();
    let mut hashes: Vec<[u8; 32]> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    for i in 0..1000u64 {
        let number = (i + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        numbers.push(number >> (i * 7 % 64));
        hashes.push([number as u8; 32]);
        words.push(format!("word {}", number >> 40));
    }
    let numbers = black_box(numbers);
    let hashes = black_box(hashes);
    let words = black_box(words);
    let mut out: Vec<u8> = Vec::with_capacity(1 << 16);

    macro_rules! list {
        ($type:ty, $values:expr, $encode:expr, $decode:expr) => {{
            time!($encode, 2_000, {
                out.clear();
                black_box(&$values).encode(&mut out);
            });
            let bytes = black_box(encode(&$values));
            time!($decode, 2_000, {
                black_box(decode_exact::<Vec<$type>>(black_box(&bytes[..])).is_ok());
            });
        }};
    }
    list!(u64, numbers, "write 1,000 numbers", "read 1,000 numbers");
    list!([u8; 32], hashes, "write 1,000 hashes", "read 1,000 hashes");
    list!(String, words, "write 1,000 short texts", "read 1,000 short texts");

    let small = black_box(encode(7u64));
    time!("read a u64 of 1 byte", 2_000_000, {
        black_box(u64::decode(&mut black_box(&small[..])).is_ok());
    });
    let large = black_box(encode(u64::MAX));
    time!("read a u64 of 8 bytes", 2_000_000, {
        black_box(u64::decode(&mut black_box(&large[..])).is_ok());
    });
    time!("write a u64 of 8 bytes", 2_000_000, {
        out.clear();
        black_box(u64::MAX).encode(&mut out);
    });
    let text = black_box(encode(&[7u8; 1000][..]));
    time!("read the header of 1,000 bytes", 2_000_000, {
        black_box(Header::decode_bytes(&mut black_box(&text[..]), false).is_ok());
    });
}
