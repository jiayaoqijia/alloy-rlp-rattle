---
name: alloy-rlp-rattle
description: "Use alloy-rlp-rattle, Ethereum's encoding RLP (the crate alloy-rlp 0.3.17) with proofs for Rattle. Use when Rattle code (.rt files) uses `alloy_rlp::Encodable`, `Decodable`, `Header` or `decode_exact`, has to read or write RLP for Ethereum, when porting Rust code that uses the `alloy-rlp` crate, or when a proof has to say what an RLP encoding is or that each value has only one."
license: GPL-3.0-only
---

# alloy-rlp-rattle

RLP with the interface of the Rust crate `alloy-rlp` 0.3.17. Its contracts are proved: what was encoded comes back, only
the shortest encoding is accepted, and an accepted input is the encoding of the result.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `alloy-rlp-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/alloy-rlp-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "alloy_rlp_rattle")
   local_path_override(module_name = "alloy_rlp_rattle", path = "../alloy-rlp-rattle")
   ```

3. Add `"@alloy_rlp_rattle//alloy_rlp"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use alloy_rlp::{Bytes, Decodable, Encodable, Header, Rlp, U256, decode_exact, encode};

let bytes: Vec<u8> = encode(vec![1u64, 300]);         // or value.encode(&mut out), after what is in `out`
let numbers: Vec<u64> = decode_exact(&bytes)?;        // the whole input, with nothing after it

let mut left = &bytes[..];
let first = Vec::<u64>::decode(&mut left)?;           // the item that comes first; `left` moves past it

let mut items = Rlp::new(&bytes)?;                    // a list of different types, one by one
let one: Option<u64> = items.get_next()?;
```

- **A `Vec<u8>` is a list of numbers**, as in the crate. A string of bytes is a `&[u8]`, `[u8; N]` or `Bytes`.
- `Bytes(vec)` wraps a `Vec<u8>`, and `U256` comes from this library. `U256::new` takes four `u64`, the lowest first.
- After an error, `buf` hasn't moved. In the crate it may have.
- There are no derive macros. For a struct, write `impl Encodable` by hand, as in the example.
- `decode_raw`, `encode_iter`, `encode_fixed_size` and the impls for `NonZeroU64`, `Box`, `Arc` and IP addresses are
  missing.
- Limit the length of an input from the network. A decoded list can take several times the bytes of its encoding.

## Prove with it

`Rattle.alloy_rlp.specs` has the words:

| Word | Meaning |
|:--|:--|
| `number n`, `string bytes` | The encoding of a number, and of a string of bytes |
| `sequence items` | The list whose items have these encodings, one after the other |
| `list encoding values` | The list of these values, if `encoding` gives the bytes of one |
| `Reads`, `Only`, `None_fits` | What an accepted and a refused input are, in the contract of `decode` |

| After | The fact is |
|:--|:--|
| `encode(value)` | `result ≡ T-Encodable.encoding value`, such as `number 300` |
| `decode_exact::<u64>(bytes)` gives `Ok it` | `bytes.now ≡ number it`, and no other number has these bytes |
| `decode_exact::<u64>(bytes)` gives an error | `bytes.now` is the encoding of no number below `2 ^ 64` |

A contract for a round trip, which the tactic below proves:

```rattle
#[total]
pub fn there_and_back(numbers: Vec<u64>) -> Result<Vec<u64>>
    ensures { result ≡ Ok numbers }
{
    decode_exact(&encode(&numbers))
}
```

For a type of your own, the `impl` names its encoding, from a function in your `specs/Lib.antt`:

```rattle
impl Encodable for Payment {
    ghost encoding = { specs.encoding };
    // fn encode and fn length, as in the crate
}
```

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the tactic that proves all of this:

```antt
pub ruleset default_tactic = (with_elements, elements, lengths, append-nil, append_assoc)
```

An error's name isn't in the contracts, so no proof can use it. A proof about a `U256` that needs `n < 2 ^ 256` gets it
by calling `number.bounded()`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
