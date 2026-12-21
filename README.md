<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">alloy-rlp-rattle</h1>

<p align="center">
  <strong>Ethereum's RLP, where every value has one encoding, and the proofs say so</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/alloy-rs/rlp"><code>alloy-rlp</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20alloy--rlp%200.3.17-105%2C958%20cases-blue" alt="tested against alloy-rlp 0.3.17: 105,958 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Tested and not proved:** that the results are those of the Rust crate, and which `Error` a refused input gets.
>   That it is refused is proved.
> - **Missing:** the derive macros for your own structs, `decode_raw`, and some of the crate's types.
>   [The list](#what-is-missing).
> - **An input can make a program use memory.** A `Vec<u64>` takes up to eight times as many bytes as its encoding.
>   Limit the length of what you decode.

RLP writes numbers, strings of bytes and lists of these. Ethereum uses it for transactions, blocks and the keys of its
trees. All of these are hashed, so two encodings of one value would be a security problem. This library reads and writes
RLP with the traits `Encodable` and `Decodable` of the Rust crate.

```rust
use alloy_rlp::{Error, decode_exact, encode};

let bytes = encode(vec!["cat", "dog"]);
assert!(bytes == [0xc8, 0x83, b'c', b'a', b't', 0x83, b'd', b'o', b'g']);

let words: Vec<String> = decode_exact(&bytes)?;
assert!(words == [String::from("cat"), String::from("dog")]);

// 9 with a zero in front isn't the encoding of 9.
assert!(decode_exact::<u64>(&[0x82, 0x00, 0x09]) == Err(Error::LeadingZero));
```

| Claim | Basis |
|:--|:--|
| What was encoded comes back when it is decoded | **Proved**, for every value of every type here |
| Only the one shortest encoding is accepted, and an accepted input is the encoding of the result | **Proved**, for every input |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results and errors as the Rust crate, in 105,958 cases, and passes Ethereum's 54 tests for RLP | **Tested** |
| It takes between 0.5 and 1.8 times as long as the Rust crate, depending on what is read or written | **Measured**, on one machine |

**Related work.**
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/rlp) also
has RLP in Rattle with proved contracts, as functions for a `u64`, a string and the header of a list. This library has
the traits, so lists of lists and types of your own work too, and the contracts hold for them.
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle) and [eth-rattle](https://github.com/jiayaoqijia/eth-rattle), by
the same author, read Ethereum's blocks and transactions.

## Features

- **The interface of `alloy-rlp` 0.3.17**: `Encodable`, `Decodable`, `Header`, `Rlp`, `encode`, `encode_list`,
  `decode_exact` and the errors, with the same names.
- **For numbers up to 256 bits, `bool`, strings of bytes, arrays, texts and lists of any of these**, also lists of
  lists.
- **Open to your types.** An `impl Encodable` says what the encoding is, and the contracts for lists and `decode_exact`
  then hold for the new type. The [example](example/src/main.rt) has one.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/alloy-rlp-rattle.git
cd alloy-rlp-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel test //alloy_rlp:alloy_rlp_test
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/rlp.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rlp.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "alloy_rlp_rattle")
local_path_override(module_name = "alloy_rlp_rattle", path = "../alloy-rlp-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@alloy_rlp_rattle//alloy_rlp",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of RLP on numbers and lists of bytes, [`alloy_rlp/specs/Strings.antt`](alloy_rlp/specs/Strings.antt), which
follows appendix B of the Yellow Paper and the package `ethereum-rlp`. This is most of it:

```
header base size = cond (ltb size 0x38) [ base + size ] ((base + 0x37 + byte_length size) ∷ shortest size)

string bytes = cond (is_plain bytes) bytes (header 0x80 (length bytes) ++ bytes)

sequence items = header 0xc0 (length items) ++ items

number n = string (shortest n)
```

`shortest` gives a number's bytes without zeros in front, and `is_plain` is true for a single byte below 0x80.
[`Items.antt`](alloy_rlp/specs/Items.antt) says what a list of values is, and what it means to read a value.
[`Checks.antt`](alloy_rlp/proofs/Checks.antt) tests the definition without any of the code: the proof checker computes
the examples of Ethereum's page on RLP from it.

```mermaid
flowchart LR
    src["<b>alloy_rlp/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>alloy_rlp/specs</b><br/>RLP as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>alloy_rlp/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Each type says what the `encoding` of a value is, and which values it `fits`: a `u8` is a number below 256.

| Function | Promise |
|:--|:--|
| `encode`, `Encodable::encode` | It writes the value's `encoding`, after what is there |
| `Encodable::length`, `list_length` | The length of that, or the largest `usize` if it is longer |
| `Decodable::decode` gives a value | The value fits, the input was its `encoding` and then what is left, and no other value has an encoding with which the input begins |
| `Decodable::decode` gives an error | The input begins with the encoding of no value of the type, and `buf` is as before |
| `decode_exact` | The same for the whole input |
| `Header::decode` | It leaves the payload that the header tells of, or no string and no list comes first |
| `Rlp::get_next` | As `decode`, for the items of a list, and `None` only at its end |

So there are no surprises such as a length with a zero in front, a long form for a short length, a header before a
byte below 0x80, or a length that goes past the input. None of these is the beginning of an encoding, so each gets an
error. Encoding and decoding give the value back, since an error or another value would contradict the contracts. The
[example](example/src/main.rt) has that as a contract of its own, `result ≡ Ok numbers`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the standard, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about which error comes back**, only that one does. They say nothing about time either, and a
program can still end because it has no stack or heap left. A `Vec` that can't grow ends the program too.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 817 | 261 | 1,758 |

The numbers include the type `U256`. Most of the proofs came with the code from evm-rattle: that no encoding is the
beginning of another one, and that numbers and their shortest bytes match. The rest is about lists of values, where the
loop has to know that every other way to read the input would begin with the values that it has.

## Design

```mermaid
flowchart LR
    value["a value"] --> encode["<b>encode</b><br/>by its type"]
    encode --> header["<b>header</b><br/>length first"]
    header --> bytes["bytes"]
    bytes --> read["<b>header</b><br/>only the shortest"]
    read -- "a string" --> number["<b>number</b><br/>no zero in front"]
    read -- "a list" --> items["<b>items</b><br/>until the end"]
    number --> again["the same value"]
    items --> again
    read -- "anything else" --> error["Error"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class encode,header,read,number,items step
    class again done
    class error bad
```

[`reading.rt`](alloy_rlp/src/reading.rt) and [`writing.rt`](alloy_rlp/src/writing.rt) know strings, lists and numbers.
The traits on top of them know types. A reader that refuses an input returns `None`, and only then does
[`error.rt`](alloy_rlp/src/error.rt) look at the input again to find out what was wrong. So the errors cost nothing when
all is well.

A list is written in one pass, after a first one that adds up the lengths. A number of up to eight bytes is read as one
word, if the input is long enough.

## API

| Part | Available |
|:--|:--|
| Functions | `encode`, `encode_list`, `list_length`, `length_of_length`, `decode_exact` |
| `Encodable` | `encode`, `length`. For `u8` to `u128`, `usize`, `bool`, `U256`, `&[u8]`, `[u8; N]`, `Bytes`, `&str`, `String`, `Vec<T>`, `&T` |
| `Decodable` | `decode`. For the same types, but not for references |
| `Header` | `list`, `payload_length`, `decode`, `decode_bytes`, `encode`, `length`, `length_with_payload` |
| `Rlp` | `new`, `get_next` |
| `Error` | All ten errors of the crate, and `Result` |
| Constants | `EMPTY_STRING_CODE`, `EMPTY_LIST_CODE` |
| Not in the Rust crate | The modules `reading` and `writing`, with functions for strings, lists and numbers without the traits |

`Vec<u8>` is a list of numbers, as in the crate. For a string of bytes, take `&[u8]` or `Bytes`.

### What is missing

- The derive macros `RlpEncodable`, `RlpDecodable` and their variants. Write the `impl` by hand, as the example does.
- `Header::decode_raw` with `PayloadView`, `Header::decode_str` and `decode_append`.
- `encode_iter`, `encode_fixed_size`, `MaxEncodedLen` and `MaxEncodedLenAssoc`.
- `Encodable` and `Decodable` for `NonZeroU64` and its kin, IP addresses, `Box`, `Rc`, `Arc`, `Cow`, `BytesMut`,
  `ArrayVec` and `PhantomData`.
- A `no_std` build.

### What differs

- `encode` writes to a `Vec<u8>`, and not to any `BufMut`.
- `Bytes` is a plain wrapper of a `Vec<u8>`, and `U256` a type of this library with little more than what RLP needs. The
  crate takes both from others, `bytes` and `ruint`.
- After an error, `buf` is where it was. The crate leaves it behind the header or the item.
- `decode_exact` takes a `&[u8]`, so write `&bytes` for a `Vec`.
- An `impl Encodable` also says what the encoding is, and an `impl Decodable` which values there are. A type that has
  `Decodable` needs `Encodable` too.
- `encode_list` and `list_length` take a slice of one type that is `Encodable`, and not of anything that can be borrowed
  as one.
- `length` doesn't overflow. It stops at the largest `usize`.

## Use it with an AI model

[`skills/alloy-rlp-rattle`](skills/alloy-rlp-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/alloy-rlp-rattle
/plugin install alloy-rlp-rattle@alloy-rlp-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/alloy-rlp-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a struct for a withdrawal with four numbers, encode it as RLP, and prove that a decoded one has these bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`alloy_rlp/src`](alloy_rlp/src) | The code, with its contracts |
| [`alloy_rlp/specs`](alloy_rlp/specs) | RLP as a definition, the words of the contracts, and lemmas |
| [`alloy_rlp/proofs`](alloy_rlp/proofs) | The proofs |
| [`word`](word) | The type `U256`, with its own contracts and proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 105,958 cases, and compares each with what the Rust crate 0.3.17 gives: the value, what
is left of the input, the length, the encoding, and the error with its text. It reads each input as one or more of 21
types, as a header, or as the items of a list, and it writes the input as numbers and strings. The inputs begin with
every first byte. There are 3,000 random ones up to three lists deep, the same with a mistake, and 3,000 with a long
header that often isn't the shortest one.

The same program checks all [54 tests for
RLP](https://github.com/ethereum/tests/tree/c67e485ff8b5be9abc8ad15345ec21aa22e290d9/RLPTests) that Ethereum's clients
share, 26 of which have to be refused. `bazel test` runs the tests that came with evm-rattle. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a byte below 0x80 with a header of its own is accepted
- a long header for 55 bytes is accepted
- the bytes of a length are added up without their places
- the content of a list is taken from the wrong place
- a number of up to 32 bytes may start with a zero
- a number of up to 16 bytes may start with a zero
- the digits of a number are shifted a byte too little
- the digits of a number count in base 255
- 55 bytes get a long header
- the first byte of a long header is one too large
- the byte 0x80 has no header
- the number 128 has no header
- the number 0 is the byte 0
- a number gets the header of a list
- `length_of_length` is one too small
- the `length` of a number is one byte too many
- `encode_list` writes the header of a string
- `false` is the byte 0
- 2 is `true`
- `true` and `false` are swapped
- `decode_exact` accepts one more byte
- a `[u8; N]` accepts a string that is too short
- a `Vec` leaves the input at its first item
- a `Vec` ends at the first item that can't be read
- `Rlp::get_next` gives an error at the end of the list
- `Rlp::get_next` takes an error for the end of the list
- `Header::decode` reports one byte too many
- `Header::decode` takes 0xc0 for a string
- `Header::encode` swaps lists and strings
- a `u64` may have 9 bytes
- the `length` of a `U256` looks at the wrong bytes

The contract of `Rlp::get_next` was too weak at first: it also held for the version that gives an error at the end of
the list. It now says that an error comes only from a list with something left in it.

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `alloy-rlp` 0.3.17, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Write 1,000 numbers | 11.7 µs | 6.4 µs | 7.2 µs |
| Read 1,000 numbers | 5.9 µs | 5.6 µs | 5.7 µs |
| Write 1,000 hashes of 32 bytes | 5.2 µs | 3.6 µs | 3.2 µs |
| Read 1,000 hashes of 32 bytes | 5.6 µs | 11.8 µs | 11.3 µs |
| Write 1,000 short texts | 9.3 µs | 7.4 µs | 7.4 µs |
| Read 1,000 short texts | 30.5 µs | 45.5 µs | 49.1 µs |
| Read a `u64` of 1 byte | 2.3 ns | 1.9 ns | 2.2 ns |
| Read a `u64` of 8 bytes | 4.9 ns | 4.2 ns | 3.5 ns |
| Write a `u64` of 8 bytes | 8.1 ns | 4.6 ns | 5.7 ns |
| Read the header of 1,000 bytes | 6.0 ns | 8.7 ns | 8.3 ns |

These are the best of 90 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### What does "canonical" mean here?

That each value has one encoding. RLP's rules say how to write a value, and a reader has to refuse everything else. If a
reader is lenient, one transaction can have two hashes.

### How do I prove something about my own struct?

Write `impl Encodable` with a `ghost encoding`, such as the `sequence` of the encodings of its fields. The proof checker
then compares your `encode` with it. The [example](example/src/main.rt) does this for a struct with three fields, and
proves for its reader that an accepted input is the encoding of the result.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `alloy-rlp` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //alloy_rlp:alloy_rlp.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/alloy-rlp-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

alloy-rlp-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

**The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7)**, an Ethereum
virtual machine in Rattle by the same author, at commit `bce2977`.

| Files | Compared with evm-rattle |
|:--|:--|
| `alloy_rlp/specs/Strings.antt`, `alloy_rlp/specs/Lemmas/Headers.antt`, `Numbers.antt`, `Unique.antt`, `alloy_rlp/proofs/Writing.antt`, `alloy_rlp/src/tests.rt` | Unchanged, but for copyright lines, imports and the names of modules |
| `alloy_rlp/src/reading.rt`, `writing.rt`, `alloy_rlp/proofs/Reading.antt`, `Invariants.antt` | Additions: numbers of up to 16 bytes the fast way |
| `word` | Cut down to what RLP needs, from the 256-bit words of the virtual machine |
| All others | New: the traits, the types, headers, errors, their proofs, the example, the tests against the Rust crate, the benchmarks, the pages |

The interface follows [`alloy-rlp`](https://github.com/alloy-rs/rlp) by the Alloy contributors, which is under the MIT
or Apache-2.0 license, as you choose. RLP comes from Gavin Wood's Yellow Paper. None of them has a part in this library.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
