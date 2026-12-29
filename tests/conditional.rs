//! Differential checks for conditional reads, using the same package twice.
#![cfg(any())] // Pending the conditional package and footprint API.
use ogel_labs::{
    Refusal,
    composition::{
        Article,
        Block::{A, B, C, D},
        Element::{Footer, Heading, Mode, Paragraph},
        Policy::Elements,
    },
};
use std::collections::BTreeSet;

#[test]
fn one_package_two_paths() -> Result<(), Refusal> {
    let ceiling = D.footprint()?;
    assert_eq!(
        ceiling.reads,
        BTreeSet::from([Mode, Heading, Paragraph, Footer])
    );
    assert_eq!(ceiling.writes, BTreeSet::from([Footer]));
    for block in [A, B] {
        assert!(!ceiling.independent(&block.footprint()?));
    }
    let mut original = None;
    for (title, selected, text, conflict, independent) in [
        (true, Heading, "Portfolio", A, B),
        (false, Paragraph, "Selected projects", B, A),
    ] {
        let mut base = Article::default();
        base.set_title_mode(title);
        let d = base.plan(D)?;
        let digest = d.package_id();
        assert_eq!(*original.get_or_insert(digest), digest);
        assert_eq!(
            d.footprint().reads,
            BTreeSet::from([Mode, selected, Footer])
        );
        assert_eq!(d.footprint().writes, ceiling.writes);
        assert_eq!(d.replacement(), text);
        println!(
            "D {}  static {ceiling:?}  executed {:?}  output {text}",
            hex::encode(digest),
            d.footprint()
        );
        for change in [conflict, C] {
            let mut page = base.clone();
            let edit = page.plan(change)?;
            assert!(!d.independent(&edit));
            page.accept(&edit, Elements)?;
            assert_eq!(page.accept(&d, Elements), Err(Refusal::Stale));
        }
        let mut page = base.clone();
        let other = page.plan(independent)?;
        assert!(d.independent(&other));
        page.accept(&other, Elements)?;
        page.accept(&d, Elements)?;
        assert!(page.html().contains(&format!("<footer>{text}</footer>")));
        base.set_title_mode(!title);
        assert_eq!(base.accept(&d, Elements), Err(Refusal::Stale));
        base.set_title_mode(title);
        assert_eq!(base.accept(&d, Elements), Err(Refusal::Stale));
    }
    Ok(())
}
