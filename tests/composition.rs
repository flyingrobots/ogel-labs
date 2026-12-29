//! Two precomputed plans must commute exactly when their footprints permit it.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]
use ogel_labs::Refusal;
use ogel_labs::composition::Block::{A, B, C};
use ogel_labs::composition::Policy::{Elements, Whole};
use ogel_labs::composition::{Article, Block, Element, Policy};

fn both_orders(left: Block, right: Block, expected: &str) {
    let base = Article::default();
    let l = base.plan(left).unwrap();
    let r = base.plan(right).unwrap();
    assert!(l.independent(&r));
    assert!(r.independent(&l));
    for (first, second) in [(&l, &r), (&r, &l)] {
        let mut page = base.clone();
        page.accept(first, Elements).unwrap();
        page.accept(second, Elements).unwrap();
        assert_eq!(page.html(), expected);
    }
}
#[test]
#[ignore = "pending article composition"]
fn heading_and_paragraph_commute() {
    both_orders(
        A,
        B,
        "<article>\n  <h1>PORTFOLIO</h1>\n  <p>Selected projects: Wesley, Echo</p>\n  <footer>James</footer>\n</article>",
    );
}
#[test]
#[ignore = "pending article composition"]
fn paragraph_and_footer_commute() {
    both_orders(
        B,
        C,
        "<article>\n  <h1>Portfolio</h1>\n  <p>Selected projects: Wesley, Echo</p>\n  <footer>James — Portfolio</footer>\n</article>",
    );
}
#[test]
#[ignore = "pending article composition"]
fn only_the_fine_policy_preserves_the_original_paragraph_plan() {
    let base = Article::default();
    let [a, b, c] = [A, B, C].map(|block| base.plan(block).unwrap());
    assert!(!a.independent(&c));
    assert!(!c.independent(&a));
    assert_eq!((c.read(), c.write()), (Element::Heading, Element::Footer));
    for policy in [Whole, Elements] {
        let mut page = base.clone();
        page.accept(&a, policy).unwrap();
        let before = page.html();
        assert_eq!(page.accept(&c, policy), Err(Refusal::Stale));
        assert_eq!(page.html(), before);
        let outcome = page.accept(&b, policy);
        if policy == Policy::Whole {
            assert_eq!(outcome, Err(Refusal::Stale));
        } else {
            outcome.unwrap();
        }
        let fresh = page.plan(C).unwrap();
        page.accept(&fresh, policy).unwrap();
        assert!(page.html().contains("<footer>James — PORTFOLIO</footer>"));
    }
}
#[test]
#[ignore = "pending article composition"]
fn repeating_c_conflicts_on_its_write_even_if_its_read_is_current() {
    let mut page = Article::default();
    let c = page.plan(C).unwrap();
    page.accept(&c, Elements).unwrap();
    assert_eq!(page.accept(&c, Elements), Err(Refusal::Stale));
}
