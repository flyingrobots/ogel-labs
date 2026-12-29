//! Preview and compose guarded Echo patches on document elements.
#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]
mod host;
mod wire;

/// Reasons the lab refuses to produce or apply a proposal.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// The reviewer cannot change the heading.
    Unauthorized,
    /// Echo refused the authority grant carried by an invocation.
    GrantMismatch,
    /// A different revision is now current.
    Stale,
    /// The Echo fixture accepts at most 64 UTF-8 bytes.
    TooLong,
    /// Echo rejected this phase of evaluation.
    Echo(&'static str),
    /// The patch or its readback violated the single-heading contract.
    UnexpectedPatch,
    /// Echo observed an access outside the compiled address set.
    OutsideFootprint,
}

/// Permission granted by the embedding application.
#[derive(Clone, Copy)]
pub enum Scope {
    /// Change the existing heading.
    Heading,
    /// Inspect only.
    ReadOnly,
}

/// One editable heading with a history-sensitive revision.
pub struct Document {
    text: String,
    revision: [u8; 32],
}

/// A preview backed by the actual Echo patch. Only the host can construct one.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    basis: [u8; 32],
    next: String,
    patch: warp_core::WarpTickPatchV1,
}

impl Document {
    /// Create a document.
    /// # Errors
    /// Refuses text exceeding the lawpack bound.
    pub fn new(text: &str) -> Result<Self, Refusal> {
        check(text)?;
        Ok(Self {
            text: text.into(),
            revision: wire::hash(b"ogel.heading/v1", text.as_bytes()),
        })
    }
    /// Current text before HTML escaping.
    pub fn heading(&self) -> &str {
        &self.text
    }
    /// Derive a patch and read back its isolated preview.
    /// # Errors
    /// Refuses oversized input, failed evaluation or an unexpected write.
    pub fn propose(&self, text: &str) -> Result<Plan, Refusal> {
        check(text)?;
        let patch = host::derive(self.revision, &self.text, text)?;
        let next = host::preview(&self.text, &patch)?;
        if next != text {
            return Err(Refusal::UnexpectedPatch);
        }
        Ok(Plan {
            basis: self.revision,
            next,
            patch,
        })
    }
    /// Accept a reviewed patch against its original revision.
    /// # Errors
    /// Refuses insufficient authority, a stale revision or divergent readback.
    pub fn apply(&mut self, plan: &Plan, scope: Scope) -> Result<(), Refusal> {
        if matches!(scope, Scope::ReadOnly) {
            return Err(Refusal::Unauthorized);
        }
        if plan.basis != self.revision {
            return Err(Refusal::Stale);
        }
        let next = host::preview(&self.text, &plan.patch)?;
        if next != plan.next {
            return Err(Refusal::UnexpectedPatch);
        }
        self.revision = wire::hash(&self.revision, &plan.patch.digest());
        self.text = next;
        Ok(())
    }
}
fn check(text: &str) -> Result<(), Refusal> {
    if text.len() > 64 {
        Err(Refusal::TooLong)
    } else {
        Ok(())
    }
}
impl Plan {
    /// Static HTML for this preview, with plain text escaped.
    pub fn preview(&self) -> String {
        let escaped = self
            .next
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!("<h1>{escaped}</h1>")
    }
    /// Number of operations in the derived Echo patch.
    pub fn operation_count(&self) -> usize {
        self.patch.ops().len()
    }
    /// Hex identity of the derived patch.
    pub fn patch_id(&self) -> String {
        hex::encode(self.patch.digest())
    }
}
/// Composition experiment.
pub mod composition;

// The portable harness runs the original integration tests in one WASI module.
#[cfg(all(test, target_os = "wasi"))]
extern crate self as ogel_labs;
#[cfg(all(test, target_os = "wasi"))]
#[path = "../tests/composition.rs"]
mod composition_tests;
#[cfg(all(test, target_os = "wasi"))]
#[path = "../tests/conditional.rs"]
mod conditional;
#[cfg(all(test, target_os = "wasi"))]
#[path = "../tests/proposal.rs"]
mod proposal_tests;
