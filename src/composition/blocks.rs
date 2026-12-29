//! Each author receives only the one observed string, never the article.
use super::Element::{self, Footer, Heading, Paragraph};

/// Independently evaluated article transformations.
#[derive(Clone, Copy, Debug)]
pub enum Block {
    /// Capitalize the heading.
    A,
    /// Expand the paragraph.
    B,
    /// Credit the author alongside the observed title.
    C,
}

pub(super) struct Rule {
    pub read: Element,
    pub write: Element,
    pub expand: fn(&str) -> String,
}

fn heading(title: &str) -> String {
    title.to_uppercase()
}
fn projects(summary: &str) -> String {
    format!("{summary}: Wesley, Echo")
}
fn credit(title: &str) -> String {
    format!("James — {title}")
}

impl Block {
    pub(super) fn rule(self) -> Rule {
        match self {
            Self::A => Rule {
                read: Heading,
                write: Heading,
                expand: heading,
            },
            Self::B => Rule {
                read: Paragraph,
                write: Paragraph,
                expand: projects,
            },
            Self::C => Rule {
                read: Heading,
                write: Footer,
                expand: credit,
            },
        }
    }
}
