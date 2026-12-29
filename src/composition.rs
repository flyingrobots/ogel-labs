//! Pending composition experiment.
use crate::Refusal;
#[derive(Clone, Copy)]
/// Pending the composition experiment.
pub enum Block {
    /// Pending composition.
    A,
    /// Pending composition.
    B,
    /// Pending composition.
    C,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Pending the composition experiment.
pub enum Element {
    /// Pending composition.
    Heading,
    /// Pending composition.
    Paragraph,
    /// Pending composition.
    Footer,
}
#[derive(Clone, Copy, PartialEq, Eq)]
/// Pending the composition experiment.
pub enum Policy {
    /// Pending composition.
    Whole,
    /// Pending composition.
    Elements,
}
#[derive(Clone, Default)]
/// Pending the composition experiment.
pub struct Article(String);
/// Pending the composition experiment.
pub struct Edit;
impl Edit {
    /// Pending the composition experiment.
    pub fn read(&self) -> Element {
        Element::Heading
    }
    /// Pending the composition experiment.
    pub fn write(&self) -> Element {
        Element::Heading
    }
    /// Pending the composition experiment.
    pub fn independent(&self, _other: &Self) -> bool {
        false
    }
}
impl Article {
    /// Pending the composition experiment.
    pub fn plan(&self, _block: Block) -> Result<Edit, Refusal> {
        Err(Refusal::Echo("composition pending"))
    }
    /// Pending the composition experiment.
    pub fn accept(&mut self, _edit: &Edit, _policy: Policy) -> Result<(), Refusal> {
        Err(Refusal::Stale)
    }
    /// Pending the composition experiment.
    pub fn html(&self) -> String {
        self.0.clone()
    }
}
