// Copyright 2026 The alloy-rlp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What one line of the test file says. tests/oracle compiles this file too, against the Rust crate, so both programs make
// the same calls.

use crate::own::{Bytes, U256, bytes_of, number_of};
use alloy_rlp::{Decodable, Encodable, Error, Header, Rlp, decode_exact, encode, encode_list, length_of_length, list_length};

pub fn result(kind: u8, input: &[u8]) -> String {
    match kind {
        b'a' => read::<u8>(input),
        b'b' => read::<u16>(input),
        b'c' => read::<u32>(input),
        b'd' => read::<u64>(input),
        b'e' => read::<u128>(input),
        b'f' => read::<usize>(input),
        b'g' => read::<bool>(input),
        b'h' => read::<U256>(input),
        b'i' => read::<Bytes>(input),
        b'j' => read::<String>(input),
        b'k' => read::<[u8; 0]>(input),
        b'l' => read::<[u8; 1]>(input),
        b'm' => read::<[u8; 4]>(input),
        b'n' => read::<[u8; 60]>(input),
        b'o' => read::<Vec<u8>>(input),
        b'p' => read::<Vec<u64>>(input),
        b'q' => read::<Vec<Bytes>>(input),
        b'r' => read::<Vec<Vec<bool>>>(input),
        b's' => header(input),
        b't' => payload(input),
        b'u' => items(input),
        _ => write(input),
    }
}

pub const KINDS: &[u8] = b"abcdefghijklmnopqrstuw";

/// A value as text
trait Show {
    fn show(&self) -> String;
}

macro_rules! shows {
    ($($type:ident)*) => { $(
        impl Show for $type {
            fn show(&self) -> String {
                format!("{}", self)
            }
        }
    )* };
}

shows! { u8 u16 u32 u64 u128 usize bool }

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::from("x");
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

impl Show for U256 {
    fn show(&self) -> String {
        hex(&number_of(self))
    }
}

impl Show for Bytes {
    fn show(&self) -> String {
        hex(bytes_of(self))
    }
}

impl Show for String {
    fn show(&self) -> String {
        hex(self.as_bytes())
    }
}

impl<const N: usize> Show for [u8; N] {
    fn show(&self) -> String {
        hex(self)
    }
}

impl<T: Show> Show for Vec<T> {
    fn show(&self) -> String {
        let mut out = String::from("[");
        for item in self {
            out.push_str(&item.show());
            out.push(',');
        }
        out.push(']');
        out
    }
}

fn error(error: &Error) -> String {
    format!("{:?}|{}", error, error)
}

/// Reads a value from the front, and as all of the input, and writes it again.
fn read<T: Decodable + Encodable + Show>(input: &[u8]) -> String {
    let mut left = input;
    let first = match T::decode(&mut left) {
        Ok(value) => {
            let mut out = vec![1, 2, 3];
            value.encode(&mut out);
            format!("{} {} {} {}", value.show(), left.len(), value.length(), hex(&out))
        }
        Err(why) => error(&why),
    };
    let whole = match decode_exact::<T>(input) {
        Ok(value) => hex(&encode(value)),
        Err(why) => error(&why),
    };
    format!("{} {}", first, whole)
}

fn header(input: &[u8]) -> String {
    let mut left = input;
    match Header::decode(&mut left) {
        Ok(header) => {
            let mut out = Vec::new();
            header.encode(&mut out);
            format!("{:?} {} {} {} {}", header, left.len(), header.length(), header.length_with_payload(), hex(&out))
        }
        Err(why) => error(&why),
    }
}

fn payload(input: &[u8]) -> String {
    let mut out = String::new();
    for is_list in [false, true] {
        let mut left = input;
        match Header::decode_bytes(&mut left, is_list) {
            Ok(payload) => out.push_str(&format!("{} {} ", hex(payload), left.len())),
            Err(why) => out.push_str(&error(&why)),
        }
    }
    out
}

/// Adds the next item to the text, and says whether there was one.
fn next<T: Decodable + Show>(from: &mut Rlp<'_>, out: &mut String) -> bool {
    match from.get_next::<T>() {
        Ok(Some(value)) => {
            out.push_str(&value.show());
            out.push(' ');
            true
        }
        Ok(None) => {
            out.push_str("none");
            false
        }
        Err(why) => {
            out.push_str(&error(&why));
            false
        }
    }
}

/// The items of a list, one by one, until the end or an error. After an error, the Rust crate may stand elsewhere.
fn items(input: &[u8]) -> String {
    let mut out = String::new();
    match Rlp::new(input) {
        Ok(mut rlp) => {
            let mut more = true;
            while more {
                more = next::<u64>(&mut rlp, &mut out)
                    && next::<Bytes>(&mut rlp, &mut out)
                    && next::<Vec<u16>>(&mut rlp, &mut out);
            }
        }
        Err(why) => out.push_str(&error(&why)),
    }
    out
}

/// Takes the input as numbers and strings, and writes these.
fn write(input: &[u8]) -> String {
    let mut out = Vec::new();
    let mut small: Vec<u8> = Vec::new();
    let mut numbers: Vec<u64> = Vec::new();
    let mut strings: Vec<&[u8]> = Vec::new();
    let mut number: u128 = 0;
    for (i, &byte) in input.iter().enumerate() {
        number = number << 8 | byte as u128;
        small.push(byte);
        numbers.push((number as u64) >> (i % 64));
        strings.push(&input[i / 2..i]);
        if i % 7 == 3 {
            number.encode(&mut out);
            (number as u32).encode(&mut out);
            (&(number as u16)).encode(&mut out);
            (byte % 2 == 0).encode(&mut out);
        }
    }
    input.encode(&mut out);
    "a text".encode(&mut out);
    small.encode(&mut out);
    encode_list(&numbers, &mut out);
    strings.encode(&mut out);
    let lengths = [list_length(&small), list_length(&numbers), strings.length(), input.length(), number.length()];
    let mut sizes = String::new();
    for length in lengths {
        sizes.push_str(&format!("{} {} ", length, length_of_length(length)));
    }
    sizes.push_str(&format!("{} ", length_of_length((number as usize) >> (input.len() % 64))));
    format!("{}{}", sizes, hex(&out))
}
