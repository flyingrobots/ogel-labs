//! Interactive comparison. Each pair starts from the same three frozen plans.
#![forbid(unsafe_code)]

use ogel_labs::composition::{
    Article,
    Block::{A, B, C},
    Edit,
    Policy::{self, Elements, Whole},
};
use std::io::{self, Write};

fn pair(base: &Article, label: &str, left: &Edit, right: &Edit) -> Result<(), ogel_labs::Refusal> {
    if !left.independent(right) {
        let overlap = if left.write() == right.read() || left.write() == right.write() {
            left.write()
        } else {
            right.write()
        };
        println!("  {label}   DEPENDENT     conflict on {overlap:?}");
        return Ok(());
    }
    let mut forward = base.clone();
    let mut reverse = base.clone();
    forward.accept(left, Elements)?;
    forward.accept(right, Elements)?;
    reverse.accept(right, Elements)?;
    reverse.accept(left, Elements)?;
    if forward.html() != reverse.html() {
        return Err(ogel_labs::Refusal::UnexpectedPatch);
    }
    println!("  {label}   INDEPENDENT   identical HTML in both orders");
    Ok(())
}

fn verdict(page: &Article, edit: &Edit, policy: Policy) -> &'static str {
    if page.eligible(edit, policy) {
        "eligible"
    } else {
        "STALE"
    }
}

fn show(page: &Article, plans: &[&Edit; 3]) {
    println!("\n{}\n", page.html());
    println!("  Plan   Document    Elements    Proposed text");
    for (name, edit) in ['A', 'B', 'C'].into_iter().zip(plans) {
        println!(
            "    {name}    {:12}{:12}{}",
            verdict(page, edit, Whole),
            verdict(page, edit, Elements),
            edit.replacement()
        );
    }
}

fn review() -> Result<(), ogel_labs::Refusal> {
    let base = Article::default();
    let original = [base.plan(A)?, base.plan(B)?, base.plan(C)?];
    let [a, b, c] = &original;
    println!(
        "OGEL LABS   /   02   AMBYTE + ECHO   /   COMPOSITION\n\n{}",
        base.html()
    );
    for (name, edit) in ['A', 'B', 'C'].into_iter().zip(&original) {
        println!(
            "  {name}   observes {:?} → guards and writes {:?}",
            edit.read(),
            edit.write()
        );
    }
    println!();
    pair(&base, "A+B", a, b)?;
    pair(&base, "A+C", a, c)?;
    pair(&base, "B+C", b, c)?;
    let mut page = base.clone();
    page.accept(a, Elements)?;
    println!("\nA accepted. Both policies now judge the SAME original plans.");
    let mut fresh = None;
    loop {
        let footer = fresh.as_ref().unwrap_or(c);
        show(&page, &[a, b, footer]);
        println!("Apply by element: A/B/C   F refresh C   R reset to original   Q quit");
        print!("> ");
        if io::stdout().flush().is_err() {
            break;
        }
        let mut input = String::new();
        if !matches!(io::stdin().read_line(&mut input), Ok(1..)) {
            break;
        }
        let edit = match input.trim().to_ascii_lowercase().as_str() {
            "a" => a,
            "b" => b,
            "c" => footer,
            "f" => {
                let updated = page.plan(C)?;
                println!("C observed {:?}.", updated.read());
                fresh = Some(updated);
                continue;
            }
            "r" => {
                page = base.clone();
                fresh = None;
                continue;
            }
            "q" => break,
            _ => continue,
        };
        match page.accept(edit, Elements) {
            Ok(()) => println!("Accepted reviewed patch for {:?}.", edit.write()),
            Err(ogel_labs::Refusal::Stale) => println!("Refused stale plan. Document unchanged."),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
fn main() -> Result<(), ogel_labs::Refusal> {
    review()
}
