# AI Assistant Guide for digitan

## Project Overview

`digitan` is a Rust library with arbitrary precision integers, `BigUint` and
`BigInt`. The names of its types, methods, and errors follow num-bigint.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The public names |
| `src/uint.rs`, `src/int.rs` | `BigUint` and `BigInt`, their representation and conversions |
| `src/ops.rs` | The arithmetic operators, and the choice of the division algorithm |
| `src/bits.rs` | The bit operators, `set_bit`, `count_ones`, and `trailing_ones` |
| `src/limbs.rs` | The arithmetic on slices of 64-bit limbs |
| `src/monty.rs` | `modpow` |
| `src/gcd.rs` | `gcd` and `modinv` |
| `src/roots.rs` | `pow`, `sqrt`, `cbrt`, and `nth_root` |
| `src/radix.rs` | Text and digits of any radix |
| `tests/` | One test file for each module |
| `benches/compare.rs` | The times next to those of num-bigint |
| `fuzz/` | The fuzz target `compare`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing the
representation, an algorithm, or a threshold, and update it in the same change.
Its section Invariants lists what every change keeps. Read
[`docs/claude/ci.md`](docs/claude/ci.md) before changing a workflow, Dependabot,
or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test
cargo +nightly fmt
cargo +nightly clippy --all-targets -- -D warnings
cargo bench --bench compare
cargo +nightly fuzz run compare -- -runs=100000
```

## Code Conventions

- The crate has no `unsafe`, calls no C code, and has no dependency.
  `num-bigint` is a dev-dependency for the benchmark. A new dependency needs
  the approval of the maintainer and an exact version when it is a
  dev-dependency.
- Every result is built through `from_vec`, `from_slice`, or `normalize`, so
  that a value below 2^128 stays `Repr::Small` and equal values are equal in
  memory.
- The names, the messages, and the rules of reading text stay those of
  num-bigint.
- Every public item has a doc comment that says what it returns and when it
  panics, and the README is the documentation of the crate. Source files carry
  no other comments. Add one only when the maintainer asks for it.
- Clippy pedantic passes with `-D warnings`. The lints that are off stand in
  `[lints.clippy]` of `Cargo.toml`, and no file adds an `#[allow]`.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as `\u{...}` escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes an algorithm, and
  compare the head with the base. No operation gets slower.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
