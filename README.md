---
title: OGEL Labs
summary: Preview two competing heading edits using Echo and select one without silently overwriting it.
type: explanation
created: 2026-12-28T19:52:55-08:00
visibility: public
---

# OGEL Labs

Can a Block propose a document change through Echo without committing it? Yes, for one plain-text heading. This experiment uses Echo’s public `EffectPackageHost` to derive a replacement patch and applies the patch to a temporary graph for preview.

## Try a single heading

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

## Compose three Blocks

Run the second experiment with the same Rust toolchain.

```sh
cargo run --locked --example compose
```

The [three rules](src/composition/blocks.rs) each receive only their declared input text. A capitalizes the heading, B extends the paragraph and C writes the observed heading into the footer credit. All three plans start from the same article. The walkthrough applies A+B and B+C in both orders on separate copies and checks the final HTML. It then accepts A alone.

Try **C** to see the stale refusal, **B** to reuse the original paragraph patch, then **F** and **C** to observe the new title and accept the revised credit. Press Enter after each key. **R** restores the initial article and all three original plans. **Q** exits.

The document policy compares the complete revision vector. The element policy checks both the source observation and the destination revision. C reads the heading for content and guards the footer against a competing write. A and C share a dependency even though they write different elements. If C goes first, A can still run, leaving a credit for the earlier heading. The lab checks eligibility at application time and does not automatically refresh previously accepted output.

[OGEL](src/composition.rs) tracks semantic observations and evaluates these policies. Echo sees three separately addressed atoms in one graph. The pinned operation reads its target and derives a guarded replacement. OGEL applies that patch to an overlay of the current graph and publishes the verified target text. The heading that C observed is an OGEL dependency outside the fixture’s own read set. This experiment does not change Echo’s admission rules or commit a patch to an Echo scheduler.
