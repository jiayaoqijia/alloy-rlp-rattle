# Security

RLP is read from the network, so an input may come from an attacker. An input that isn't the encoding of a value but is
accepted, or an encoding that is refused, is a security bug here.

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/alloy-rlp-rattle/security/advisories/new), and not in a public issue. Say which
commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or that the Yellow Paper doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- The proofs say nothing about time, memory use or timing attacks. The compiler behind Rattle, rustc, can add branches
  that the source lacks.
- Bytes of the input stay in memory after a value goes away.
- A program can end because it has no stack or heap left.
- Memory that a decoded value takes, in proportion to its input. Limit the length of what you decode.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `alloy-rlp` (looked up on 2026-12-21).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
