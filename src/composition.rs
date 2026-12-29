//! Compare whole-document admission with per-element read and write guards.
mod blocks;
use crate::{Refusal, check, host, wire};
pub use blocks::Block;
use warp_core::{AtomPayload, AttachmentValue, GraphStore, NodeId, NodeRecord, WarpTickPatchV1};

/// Stable addresses within the fixed article.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    /// The h1.
    Heading,
    /// The paragraph.
    Paragraph,
    /// The footer.
    Footer,
}
impl Element {
    fn node(self) -> NodeId {
        match self {
            Self::Heading => host::BUFFER,
            Self::Paragraph => NodeId([0x76; 32]),
            Self::Footer => NodeId([0x77; 32]),
        }
    }
}

/// How much of the original document must still match?
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Policy {
    /// Compare every revision.
    Whole,
    /// Compare only observations and write targets.
    Elements,
}

#[derive(Clone)]
struct Cell {
    text: String,
    revision: [u8; 32],
}
impl Cell {
    fn new(text: &str) -> Self {
        Self {
            text: text.into(),
            revision: wire::hash(b"ogel.element/v1", text.as_bytes()),
        }
    }
    fn escaped(&self) -> String {
        self.text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
}

/// An article with one version chain per element.
#[derive(Clone)]
pub struct Article {
    heading: Cell,
    paragraph: Cell,
    footer: Cell,
}

impl Default for Article {
    fn default() -> Self {
        Self {
            heading: Cell::new("Portfolio"),
            paragraph: Cell::new("Selected projects"),
            footer: Cell::new("James"),
        }
    }
}

/// One immutable expansion and Echo patch, captured before review.
pub struct Edit {
    read: Element,
    write: Element,
    observed: [u8; 32],
    guard: [u8; 32],
    whole: [[u8; 32]; 3],
    next: String,
    patch: WarpTickPatchV1,
}
impl Edit {
    /// Semantic input to the Block.
    pub fn read(&self) -> Element {
        self.read
    }
    /// The replacement target, also guarded against concurrent writes.
    pub fn write(&self) -> Element {
        self.write
    }
    /// Proposed plain text.
    pub fn replacement(&self) -> &str {
        &self.next
    }
    /// A write into either footprint prevents independence.
    pub fn independent(&self, other: &Self) -> bool {
        self.write != other.read && other.write != self.read && self.write != other.write
    }
}
impl Article {
    fn cell(&self, element: Element) -> &Cell {
        match element {
            Element::Heading => &self.heading,
            Element::Paragraph => &self.paragraph,
            Element::Footer => &self.footer,
        }
    }
    fn versions(&self) -> [[u8; 32]; 3] {
        [
            self.heading.revision,
            self.paragraph.revision,
            self.footer.revision,
        ]
    }
    fn graph(&self) -> GraphStore {
        let mut graph = host::graph(&self.heading.text);
        for element in [Element::Paragraph, Element::Footer] {
            let id = element.node();
            graph.insert_node(
                id,
                NodeRecord {
                    ty: host::BUFFER_TYPE,
                },
            );
            let atom = AtomPayload::new(
                host::ATOM_TYPE,
                self.cell(element).text.as_bytes().to_vec().into(),
            );
            graph.set_node_attachment(id, Some(AttachmentValue::Atom(atom)));
        }
        graph
    }
    /// Render the three cells as text in document order.
    pub fn html(&self) -> String {
        format!(
            "<article>\n  <h1>{}</h1>\n  <p>{}</p>\n  <footer>{}</footer>\n</article>",
            self.heading.escaped(),
            self.paragraph.escaped(),
            self.footer.escaped()
        )
    }
    /// Run the Block once, then ask Echo to derive a guarded replacement.
    /// # Errors
    /// Refuses oversized output or a failed Echo evaluation.
    pub fn plan(&self, block: Block) -> Result<Edit, Refusal> {
        self.plan_package(block.package())
    }

    fn plan_package(&self, package: &[u8]) -> Result<Edit, Refusal> {
        let elements = [Element::Heading, Element::Paragraph, Element::Footer];
        let nodes = elements.map(Element::node);
        let anchor = wire::hash(b"ogel.article/v1", self.versions().as_flattened());
        let input = wire::article(anchor, nodes)?;
        let host::Effect {
            mut reads,
            target,
            next,
            patch,
        } = host::evaluate(
            self.graph(),
            "ogel.article@1.expand",
            package,
            &input,
            nodes,
            [9; 32],
        )?;
        check(&next)?;
        let element = |id| {
            elements
                .into_iter()
                .find(|e| e.node() == id)
                .ok_or(Refusal::UnexpectedPatch)
        };
        let write = element(target)?;
        // Every replacement guards its destination. The lab admits at most
        // one additional source, so no observed dependency can be dropped.
        reads.remove(&target);
        let read = element(reads.pop_first().unwrap_or(target))?;
        if !reads.is_empty() {
            return Err(Refusal::UnexpectedPatch);
        }
        let observed = self.cell(read).revision;
        let guard = self.cell(write).revision;
        Ok(Edit {
            read,
            write,
            observed,
            guard,
            whole: self.versions(),
            next,
            patch,
        })
    }
    /// Check the original observation without rerunning the author.
    pub fn eligible(&self, edit: &Edit, policy: Policy) -> bool {
        match policy {
            Policy::Whole => self.versions() == edit.whole,
            Policy::Elements => {
                self.cell(edit.read).revision == edit.observed
                    && self.cell(edit.write).revision == edit.guard
            }
        }
    }
    /// Replay the original patch on a current overlay and publish only its target.
    /// # Errors
    /// Rejects stale observations, clobbered writes or divergent Echo readback.
    pub fn accept(&mut self, edit: &Edit, policy: Policy) -> Result<(), Refusal> {
        if !self.eligible(edit, policy) {
            return Err(Refusal::Stale);
        }
        let text = host::preview_on(self.graph(), edit.write.node(), &edit.patch)?;
        if text != edit.next {
            return Err(Refusal::UnexpectedPatch);
        }
        let cell = Cell {
            text,
            revision: wire::hash(&edit.guard, &edit.patch.digest()),
        };
        match edit.write {
            Element::Heading => self.heading = cell,
            Element::Paragraph => self.paragraph = cell,
            Element::Footer => self.footer = cell,
        }
        Ok(())
    }
}

#[cfg(test)]
mod evidence {
    use super::{
        Article,
        Block::{A, B, C},
        Policy::Elements,
        Refusal,
    };

    #[test]
    fn changing_only_the_program_reverses_the_dependency() -> Result<(), Refusal> {
        let base = Article::default();
        let a = base.plan(A)?;
        let b = base.plan(B)?;
        let c = base.plan(C)?;
        let alternate =
            base.plan_package(include_bytes!(concat!(env!("OUT_DIR"), "/alternate.cbor")))?;
        assert_eq!(alternate.write(), c.write());
        assert_eq!(alternate.replacement(), "James — Selected projects");
        assert!(alternate.independent(&a));
        assert!(!alternate.independent(&b));
        let mut page = base.clone();
        page.accept(&a, Elements)?;
        assert!(!page.eligible(&c, Elements));
        page.accept(&alternate, Elements)?;
        let mut page = base;
        page.accept(&b, Elements)?;
        assert_eq!(page.accept(&alternate, Elements), Err(Refusal::Stale));
        page.accept(&c, Elements)
    }

    #[test]
    fn restored_text_does_not_restore_the_observation() -> Result<(), Refusal> {
        let mut page = Article::default();
        let original = page.html();
        let c = page.plan(C)?;
        let b = page.plan(B)?;
        page.accept(&page.plan(A)?, Elements)?;
        assert_ne!(page.html(), original);
        page.accept(&page.plan(A)?, Elements)?;
        assert_eq!(page.html(), original);
        assert_eq!(page.accept(&c, Elements), Err(Refusal::Stale));
        page.accept(&b, Elements)
    }
}
