---
title: OGEL Labs
summary: Preview two competing heading edits using Echo and select one without silently overwriting it.
type: explanation
created: 2026-12-28T19:52:55-08:00
visibility: public
---

# OGEL Labs

Can a Block propose a document change through Echo without committing it? Yes, for one plain-text heading. This experiment uses Echo’s public `EffectPackageHost` to derive a replacement patch and applies the patch to a temporary graph for preview.

## Try it

Use Rust 1.100.1. The first build downloads the pinned Echo revision and Cargo dependencies. This runnable example needs no separate Ambyte compiler.

```sh
cargo run --locked --example review
```

Enter two alternatives such as `Wesley & Echo` and `Ambyte`. Compare the escaped HTML and patch identities. The source still reads `Portfolio`. Choose A or B to accept one edit in memory, or press Enter to leave it unchanged. A separate replay checks that the competing edit is stale after the chosen edit. Exiting discards the session.

## What the experiment proves

The [Echo adapter](src/host.rs) creates a fresh graph containing a root and one editable atom. It checks the pinned package identity, installs the package under an exact policy, admits an invocation and evaluates it in a recording frame. The [authored operation](fixtures/BumpBuffer.edict) reads the atom, computes the expected attachment digest and proposes replacing the bytes. Echo derives the patch without committing it.

The [document model](src/lib.rs) requires a single replacement of the expected atom, checks the preview by reading the overlay back and escapes text for HTML. Each plan retains its source revision and Echo patch. The lab checks write permission and the current revision again at acceptance. These last two checks belong to OGEL. Echo separately refuses a mismatched invocation grant.

The fixture limits each heading to 64 UTF-8 bytes. The caller supplies the replacement text. This experiment uses a precompiled program and implements HTML rendering in Rust. It does not compile a new OGEL lawpack, execute arbitrary HTML transformations, persist history or isolate TypeScript.

## Verify

The runnable checks require Node.js 24 or later for the [TypeScript reference](compile.ts). The parity test compares final HTML for plain text, escaped punctuation, Unicode and an empty heading. It prints the Echo patch IDs. It does not compare two independently generated Echo patches.

```sh
cargo test --locked -- --show-output
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
```

The [proposal tests](tests/proposal.rs) check preview isolation, repeatability, stale proposals, read-only review and the byte limit. The host test exercises Echo’s own grant check.

## Provenance

[Echo’s public attachment digest fixture](https://github.com/flyingrobots/echo/tree/845b53191fa487233b6e99f51af0c02551cdb06b/crates/warp-core/tests/fixtures/edict-attachment-digest) supplies the source and executable package. The package is stored as [bump.hex](fixtures/bump.hex). The adapter uses Echo’s canonical CBOR, BLAKE3 for Echo identities and local revisions, and hex for fixture decoding and readable patch IDs. See [NOTICE](NOTICE) and the [Apache 2.0 license](LICENSE).
