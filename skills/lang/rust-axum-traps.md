---
name: rust-axum-traps
description: The Rust Axum traps the probes verified — Json rejections that are not one 400, a derived struct that accepts an array, route syntax that panics, async ports that are not dyn, silent workspace lints, lost tracing, panic-layer order, non-finite floats — and what archlint, the boundary tests, and the domain review cannot see.
tags: [rust, axum, traps, verification]
stability: experimental
---

# Rust Axum traps

## When to use

Use this with `lang/rust-axum.md` when a `rust-axum-*` stack writes or reviews
a handler, an extractor, a port, the lints, or the composition root, and
before trusting a passing check. The object-first read the traps name is in
the Boundaries section of `lang/rust-axum.md`. The stack is experimental, as
`lang/rust-axum.md` says.

## Traps

- **`Json<T>` rejections are not one 400.** Verified: axum 0.8.9 answers 400
  for malformed JSON, 422 for a missing, `null`, or mistyped field, 415 for a
  missing or wrong `Content-Type`, and 413 for a 3 MiB body (the default limit
  is 2 MiB), each as `text/plain` quoting serde's detail. Map every
  `JsonRejection`.
- **A derived struct accepts an array.** Verified: `[2,"ADD",3]` deserializes
  into the request struct; the object-first read answers 400 and keeps the
  last of two duplicate keys.
<!-- PENDING-T3: keep, with "Verified:" and the axum version, only if the slices reference's `%FF` path test returns the 400 envelope; otherwise delete this trap. -->
- **`Path<String>` refuses a segment that is not UTF-8.** A `%FF` segment fails
  before the ID's `FromStr` runs; an ID extractor that maps the `PathRejection`
  answers the 400 envelope, and a handler taking `Path<String>` answers `text/plain`.
<!-- PENDING-T3: not among T3's planned tests; keep without "Verified:" only if the coordinator accepts it from serde's derive, otherwise delete this trap. -->
- **`deny_unknown_fields` does not refuse an array.** A derived struct still
  reads `[..]` in field order. The object-first read refuses one only at the
  top level; a nested struct field still accepts an array.
- **`/:id` panics.** Verified: axum 0.8 refuses `/:id` and `/*rest` at
  registration; write `/{id}` and `/{*rest}`.
- **Native `async fn` ports are not `dyn`.** Verified: on Rust 1.100 an
  `async fn` in a trait held as `Arc<dyn _>` fails with `E0038`; the same
  port with `#[async_trait]` builds and answers 200 in a handler.
- **A member without `lints.workspace = true` is silent.** Verified: Clippy
  reports nothing in it, prints only `cargo::missing_lints_inheritance`, and
  `-D warnings` still exits 0. `#![deny(..)]` in `lib.rs` is silent in
  `tests/`.
- **`tests/` helpers in a workspace member trip the lints.** Verified: with
  `clippy.toml`'s `allow-unwrap-in-tests`, a non-`#[test]` helper in a
  member's `tests/` still fails `unwrap_used`; start that file with
  `#![allow(clippy::unwrap_used, clippy::expect_used)]`.
- **`tracing` without a subscriber prints nothing.** Verified: an `error!`
  before `tracing_subscriber::fmt().init()` is lost. Call `init()` in `main`
  only; a test that reads logs scopes one with
  `tracing::subscriber::set_default`.
- **The panic layer's place decides the headers.** Verified: middleware added
  before `CatchPanicLayer` (inside it) loses its header on the 500. The last
  `.layer` is the outermost.
- **A non-finite `f64` is `null`.** Verified: serde_json writes an
  overflowing result as `null`; the references' domain rejects a non-finite
  operand or result instead.

## What the checks cannot see

- archlint reads a layer from a file's own folder: a role-named file in a
  subfolder (`controller/http/order_controller.rs`) is `L1 misplaced`, and a
  file without a role name there escapes `L2`. `tests/architecture.rs` still
  reads subfolders.
- The layered framework lists are deny-lists. `tests/architecture.rs` names
  only the crates the layered reference uses, and the review does not know
  `jiff`: add every crate the project brings in. The hexagonal allow-list has
  no such gap.
- `tests/architecture.rs` drops only text after `//`; the CQRS
  `boundaries.rs` looks for the bare word `command` or `query`, so a local
  variable named `query` on the command side fails it.
- archlint `C1` matches names: `HashMap::insert` in a query service is
  reported; a mutation under another name is not.
- Collection copies, factories without `Default`, and where `#[async_trait]`
  sits are code-review items.
