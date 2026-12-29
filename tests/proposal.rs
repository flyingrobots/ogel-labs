//! Acceptance checks for the heading replacement experiment.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]
use ogel_labs::{Document, Refusal, Scope};

#[test]
#[ignore = "pending Echo proposal implementation"]
fn preview_applies_one_echo_patch_without_changing_the_source() {
    let mut page = Document::new("Portfolio").unwrap();
    let plan = page.propose("Wesley & <friends>").unwrap();
    assert_eq!(page.heading(), "Portfolio");
    assert_eq!(plan.preview(), "<h1>Wesley &amp; &lt;friends&gt;</h1>");
    assert_eq!(plan.operation_count(), 1);
    assert_eq!(plan, page.propose("Wesley & <friends>").unwrap());
    page.apply(&plan, Scope::Heading).unwrap();
    assert_eq!(page.heading(), "Wesley & <friends>");
}

#[test]
#[ignore = "pending Echo proposal implementation"]
fn read_only_review_refuses_an_otherwise_valid_edit() {
    let mut page = Document::new("Portfolio").unwrap();
    let edit = page.propose("Wesley").unwrap();
    assert_eq!(
        page.apply(&edit, Scope::ReadOnly),
        Err(Refusal::Unauthorized)
    );
    assert_eq!(page.heading(), "Portfolio");
}

#[test]
#[ignore = "pending Echo proposal implementation"]
fn a_competing_preview_cannot_overwrite_the_selected_version() {
    let mut page = Document::new("Portfolio").unwrap();
    let first = page.propose("Wesley").unwrap();
    let second = page.propose("Echo").unwrap();
    page.apply(&first, Scope::Heading).unwrap();
    assert_eq!(page.apply(&second, Scope::Heading), Err(Refusal::Stale));
    assert_eq!(page.heading(), "Wesley");
}

#[test]
#[ignore = "pending Echo proposal implementation"]
fn the_lawpack_limits_utf8_bytes_in_both_directions() {
    assert!(Document::new(&"é".repeat(33)).is_err());
    let page = Document::new(&"é".repeat(32)).unwrap();
    assert!(matches!(
        page.propose(&"x".repeat(65)),
        Err(Refusal::TooLong)
    ));
    assert!(page.propose(&"x".repeat(64)).is_ok());
}
