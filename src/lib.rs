//! OGEL lab. Pending proposal implementation.
#![forbid(unsafe_code)]
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Unauthorized,
    Stale,
    TooLong,
    Missing,
}
pub enum Scope {
    Heading,
    ReadOnly,
}
pub struct Document(String);
#[derive(Debug, PartialEq, Eq)]
pub struct Plan;
impl Document {
    pub fn new(text: &str) -> Result<Self, Refusal> {
        Ok(Self(text.into()))
    }
    pub fn heading(&self) -> &str {
        &self.0
    }
    pub fn propose(&self, _text: &str) -> Result<Plan, Refusal> {
        Err(Refusal::Missing)
    }
    pub fn apply(&mut self, _plan: &Plan, _scope: Scope) -> Result<(), Refusal> {
        Ok(())
    }
}
impl Plan {
    pub fn preview(&self) -> String {
        String::new()
    }
    pub fn operation_count(&self) -> usize {
        0
    }
}
