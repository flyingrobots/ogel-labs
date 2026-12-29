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
}

impl Block {
    pub(super) fn package(self) -> &'static [u8] {
        match self {
            Self::A => include_bytes!(concat!(env!("OUT_DIR"), "/A.cbor")),
            Self::B => include_bytes!(concat!(env!("OUT_DIR"), "/B.cbor")),
            Self::C => include_bytes!(concat!(env!("OUT_DIR"), "/C.cbor")),
        }
    }
}
