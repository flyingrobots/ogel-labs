//! Select a compiled program by name.
/// Independently evaluated article transformations.
#[derive(Clone, Copy, Debug)]
pub enum Block {
    /// Toggle capitalization of the heading.
    A,
    /// Expand the paragraph.
    B,
    /// Credit the author alongside the observed title.
    C,
    /// Copy the mode-selected element into the footer.
    D,
}

impl Block {
    /// Analyze all candidate addresses before running the program.
    /// # Errors
    /// Refuses unknown effects or unsupported address expressions.
    pub fn footprint(self) -> Result<super::Footprint, crate::Refusal> {
        Ok(super::analysis::analyze(self.package())?.ceiling)
    }

    pub(super) fn package(self) -> &'static [u8] {
        match self {
            Self::A => include_bytes!(concat!(env!("OUT_DIR"), "/A.cbor")),
            Self::B => include_bytes!(concat!(env!("OUT_DIR"), "/B.cbor")),
            Self::D => include_bytes!(concat!(env!("OUT_DIR"), "/D.cbor")),
            Self::C => include_bytes!(concat!(env!("OUT_DIR"), "/C.cbor")),
        }
    }
}
