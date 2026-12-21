# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

By the same author, under the GNU General Public License, version 3. These files come from its folders
[`rlp`](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/rlp) and
[`word`](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/word), at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, and have its copyright line:

| Files | Changes |
|:--|:--|
| `alloy_rlp/src/tests.rt`, `alloy_rlp/specs/Strings.antt`, `alloy_rlp/specs/Lemmas.antt`, `Headers.antt`, `Numbers.antt` and `Unique.antt` in `alloy_rlp/specs/Lemmas`, `alloy_rlp/proofs/Lib.antt`, `alloy_rlp/proofs/Writing.antt` | Copyright lines, imports and the names of modules. `Strings.antt` was `specs/Lib.antt` there |
| `alloy_rlp/src/reading.rt`, `alloy_rlp/src/writing.rt`, `alloy_rlp/proofs/Reading.antt`, `alloy_rlp/proofs/Invariants.antt` | Additions, for numbers of up to 16 bytes |
| `word/specs/Lemmas/Bytes.antt`, `word/proofs/Bytes.antt` | Copyright lines |
| All other files in `word` | Cut down: arithmetic, signs, comparisons and powers are gone |

evm-rattle names these as the sources of its folder `rlp`: the
[Yellow Paper](https://github.com/ethereum/yellowpaper), appendix B, under CC BY-SA 4.0, the package
[ethereum-rlp](https://github.com/ethereum/ethereum-rlp), under CC0 1.0, and for the way that it goes through the bytes
[eth-rattle](https://github.com/jiayaoqijia/eth-rattle), by the same author, under GPL-3.0.

## The Rust crate `alloy-rlp`

By the Alloy contributors, under the [MIT](licenses/alloy-rlp/LICENSE-MIT) or
[Apache-2.0](licenses/alloy-rlp/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `alloy_rlp/src/encode.rt`, `alloy_rlp/src/decode.rt`, `alloy_rlp/src/header.rt` | The names and signatures of its traits, types and functions, in version 0.3.17 |
| `alloy_rlp/src/error.rt` | The names of its errors and their texts, and the order in which it looks for them |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Ethereum's tests

`tests/vector_test/src/published.rs` has the cases of `RLPTests/rlptest.json` and `RLPTests/invalidRLPTest.json` from
[ethereum/tests](https://github.com/ethereum/tests/tree/c67e485ff8b5be9abc8ad15345ec21aa22e290d9/RLPTests), under the
[MIT license](licenses/ethereum-tests/LICENSE). Copyright 2014-2025 Ethereum Foundation.

The examples in `alloy_rlp/src/tests.rt` and `alloy_rlp/proofs/Checks.antt` are those of
[Ethereum's page on RLP](https://ethereum.org/developers/docs/data-structures-and-encoding/rlp).

## md-5-rattle

By the same author, under the GNU General Public License, version 3. The frame of the benchmarks is adapted from
[md-5-rattle](https://github.com/jiayaoqijia/md-5-rattle).

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
