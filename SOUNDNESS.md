# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Values and encodings match one to one**, where [`alloy_rlp/specs/Strings.antt`](alloy_rlp/specs/Strings.antt) and
[`Items.antt`](alloy_rlp/specs/Items.antt) define the encodings:

- `encode` writes the encoding of the value.
- If `decode` accepts, the input began with the encoding of the result, and `buf` is behind it. No other value of the
  type, with whatever comes after it, gives the same input.
- If `decode` refuses, the input begins with the encoding of no value of the type.
- `decode_exact` says the same of the whole input.

This holds for each type with an `impl` in [`alloy_rlp/src/decode.rt`](alloy_rlp/src/decode.rt), and for lists of any
type that keeps the contract of the trait. The contracts are on the traits, in that file and in
[`alloy_rlp/src/encode.rt`](alloy_rlp/src/encode.rt).

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Which error does a refused input get? | Tested to be the one of the Rust crate. The contracts say only that there is one |
| How much memory does decoding take? | Nothing is claimed. A `Vec<u64>` takes up to eight times the bytes of its encoding, and more while it grows, and a list of empty lists more still |
| How deep can lists be? | As deep as the type says. No function here calls itself, unless a type of yours does |
| Does anything of the input stay in memory? | Yes, it may. Nothing is overwritten when a value goes away |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 105,958 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If `Strings.antt` had a rule of RLP wrong, the code would follow the wrong rule, and the proofs
  would hold. Against that, the proof checker computes published examples from it, in
  [`alloy_rlp/proofs/Checks.antt`](alloy_rlp/proofs/Checks.antt), and the vector test compares the code with the Rust
  crate and with Ethereum's own tests.
- **What `fits` says.** For a `U256` it is a number below 2^256, for a `String` it is UTF-8. A caller has to show it to
  use the contract of a refusal. For a `U256`, call `bounded`, which does nothing at run time.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
