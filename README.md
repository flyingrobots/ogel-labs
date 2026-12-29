---
title: OGEL Labs
summary: Derive article dependencies from Ambyte programs evaluated by Echo.
type: explanation
created: 2026-12-28T19:52:55-08:00
visibility: public
---

# OGEL Labs

Which edits survive when a reviewer accepts one proposal? The composition experiment runs three Ambyte programs against the same Echo graph. OGEL uses Echo’s recorded reads and proposed write to answer that question.

## Run from a fresh clone

Install Git, GNU Make, Node.js 24 or later, rustup and the native build tools for Rust. The [toolchain file](rust-toolchain.toml) selects Rust 1.100.1. The first run needs network access.

```sh
git clone https://github.com/flyingrobots/ogel-labs.git
cd ogel-labs
make test
```

Run `make setup` to prepare dependencies alone. Both interactive examples and `make test` run setup automatically. The [setup script](scripts/lab.mjs) verifies the Git revisions and working trees, builds the compiler with its lockfile and passes absolute paths to the [build driver](blocks/build.mjs).

| Dependency | Pin | Build input |
| --- | --- | --- |
| [Echo](https://github.com/flyingrobots/echo) | [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock) | `ECHO_SOURCE` points to the same checkout Cargo uses for the Rust crates, provider and lawpack. |
| [Ambyte](https://github.com/ambyte-lang/ambyte) | Full commit in [scripts/lab.mjs](scripts/lab.mjs) | Git fetches into `target/sources/ambyte-<sha>`. `AMBYTE` points to `target/am-build/debug/ambyte`. |

_Table 1. Pinned sources and paths used by Make._

Subsequent runs reuse both checkouts. A revision mismatch or local source edit stops setup. The article lawpack allows 128 bytes for concatenation. OGEL still rejects results over 64 bytes.

## Run in Docker

With Docker and Make installed, run `make docker-test` from the clone. With Docker alone, use the same two commands directly.

```sh
docker build --target tests -t ogel-labs-test:local .
docker run --rm ogel-labs-test:local
```

The [Dockerfile](Dockerfile) pins the Rust and Node images by digest. The test container runs `make test` against a copy of the sources. It needs network access for dependencies. Each run starts with fresh build outputs and leaves the host checkout untouched.

For development, use **Dev Containers: Reopen in Container** in VS Code. The [Dev Container](.devcontainer/devcontainer.json) runs `make setup` on creation. Run `make test`, `make review` or `make compose` in its terminal. A Docker volume keeps Linux build outputs separate from the host’s `target/` directory.

## Try a single heading

```sh
make review
```

Enter two alternatives such as `Wesley & Echo` and `Ambyte`. Compare the escaped HTML and patch identities. The source still reads `Portfolio`. Choose A or B to accept one edit in memory, or press Enter to leave it unchanged. A separate replay checks that the competing edit is stale after the chosen edit. Exiting discards the session.

## What the experiment proves

The [Echo adapter](src/host.rs) creates a fresh graph containing a root and one editable atom. It computes the compiled package identity, installs the package under an exact policy, admits an invocation and evaluates it in a recording frame. The [authored operation](fixtures/BumpBuffer.edict) reads the atom, computes the expected attachment digest and proposes replacing the bytes. Echo derives the patch without committing it.

The [document model](src/lib.rs) requires a single replacement of the expected atom, checks the preview by reading the overlay back and escapes text for HTML. Each plan retains its source revision and Echo patch. The lab checks write permission and the current revision again at acceptance. These last two checks belong to OGEL. Echo separately refuses a mismatched invocation grant.

The fixture limits each heading to 64 UTF-8 bytes. The caller supplies the replacement text. This experiment compiles the operation from source and implements HTML rendering in Rust. It does not compile a new OGEL lawpack, execute arbitrary HTML transformations, persist history or isolate TypeScript.

## Verify

The runnable checks require Node.js 24 or later for the [TypeScript reference](compile.ts). The parity test compares final HTML for plain text, escaped punctuation, Unicode and an empty heading. It prints the Echo patch IDs. It does not compare two independently generated Echo patches.

```sh
make test
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
```

The [proposal tests](tests/proposal.rs) check preview isolation, repeatability, stale proposals, read-only review and the byte limit. The host test exercises Echo’s own grant check.

## Provenance

[Echo’s public attachment digest fixture](https://github.com/flyingrobots/echo/tree/845b53191fa487233b6e99f51af0c02551cdb06b/crates/warp-core/tests/fixtures/edict-attachment-digest) supplies the single-heading source and the basis for the article programs and lawpack. The original [reference bytes](fixtures/bump.hex) are retained for comparison. The host checks the rebuilt single-heading program against the original package identity. The adapter uses Echo’s canonical CBOR, BLAKE3 for Echo identities and local revisions, and hex for readable patch IDs. See [NOTICE](NOTICE) and the [Apache 2.0 license](LICENSE).

## Compose three Blocks

Run the second experiment with the same Rust toolchain.

```sh
make compose
```

The [three programs](blocks/) receive identical addresses and a revision anchor. A toggles capitalization of the heading, B extends the paragraph and C writes the observed heading into the footer credit. All three plans start from the same article. The walkthrough applies A+B and B+C in both orders on separate copies and checks the final HTML. It then accepts A alone.

Try **C** to see the stale refusal, **B** to reuse the original paragraph patch, then **F** and **C** to observe the new title and accept the revised credit. Press Enter after each key. **R** restores the initial article and all three original plans. **Q** exits.

The document policy compares the complete revision vector. The element policy checks both the source observation and the destination revision. C reads the heading for content and guards the footer against a competing write. A and C share a dependency even though they write different elements. If C goes first, A can still run, leaving a credit for the earlier heading. The lab checks eligibility at application time and does not automatically refresh previously accepted output.

[OGEL](src/composition.rs) projects Echo’s recorded node and attachment reads onto article elements. It gets the destination and replacement from Echo’s single atom mutation. This lab requires a destination read and allows at most one other observed element. Each revision includes the previous revision and patch digest, so restoring the text leaves earlier observations stale.

The source variation test recompiles C with one change from `input.heading` to `input.paragraph`. Its footer then survives A and becomes stale after B. These are runtime observations for the executed path. OGEL still decides eligibility and publishes verified overlay text in memory. The lab does not commit to Echo’s scheduler.
