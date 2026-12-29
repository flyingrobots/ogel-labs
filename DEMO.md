# Does this edit invalidate my work?

Two people edit a portfolio while a third prepares its footer. The footer copies either the heading or the paragraph, depending on a setting. Someone changes the heading. **Should the reviewer have to start over?**

Only if the footer used the heading. Before the program runs, either source is possible. Once it runs, Echo records which source it actually read. The reviewer can keep the original proposal when an unrelated edit lands.

## Try both paths

[Download the tested ZIP](https://github.com/flyingrobots/ogel-labs/archive/1c4dea95a4852a31749e1d41235e65e4c731928a.zip), extract it and run this command from the extracted folder with Node.js 24 or later.

```sh
node verify.mjs conditional
```

Look for the same package ID on both lines. The static read set includes both possible sources. The executed set contains only the selected source, the setting and the guarded footer.

| Selected source | Heading edited | Paragraph edited | Proposed footer |
| --- | --- | --- | --- |
| Title | Stale | Eligible | Portfolio |
| Paragraph | Eligible | Stale | Selected projects |

_Table 1. Eligibility of the original footer proposal after one edit._

Change the setting or the footer itself and the proposal becomes stale in either case. Changing the setting back still leaves a newer revision. That protects against a review accidentally approving work based on an earlier state that happens to look identical.

## Inspect the evidence

The [program](blocks/D.ambyte) selects the address. The [analyzer](src/composition/analysis.rs) follows both paths through Ambyte’s compiled representation. The [Echo adapter](src/host.rs) records the actual reads and mutation. The [test](tests/conditional.rs) checks both selections and the revision guards.

Run `node verify.mjs` for the complete portable suite. It executes the supplied packages in WebAssembly. [Rebuild from source](README.md#run-with-node-alone) to check compilation separately. This experiment covers a bounded subset of Ambyte and makes no throughput claim.
