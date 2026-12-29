//! Interactive-only walkthrough of two competing edits.
#![forbid(unsafe_code)]

use ogel_labs::{Document, Plan, Refusal, Scope};
use std::io::{self, Write};

fn ask(prompt: &str) -> io::Result<String> {
    print!("{prompt} ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim_end().into())
}

fn candidate(page: &Document, label: &str) -> io::Result<Option<Plan>> {
    loop {
        let text = ask(label)?;
        if text.is_empty() {
            return Ok(None);
        }
        if text.chars().any(char::is_control) {
            println!("Use plain text without control characters.");
            continue;
        }
        match page.propose(&text) {
            Ok(plan) => {
                println!("  {}\n  Echo patch {}", plan.preview(), plan.patch_id());
                return Ok(Some(plan));
            }
            Err(Refusal::TooLong) => println!("Use at most 64 UTF-8 bytes."),
            Err(reason) => return Err(io::Error::other(format!("proposal failed: {reason:?}"))),
        }
    }
}

fn main() -> io::Result<()> {
    let mut page =
        Document::new("Portfolio").map_err(|err| io::Error::other(format!("{err:?}")))?;
    println!(
        "OGEL / Echo   •   Two edits, one heading\n\nCurrent heading: {}\nEnter two alternatives. A blank line exits.",
        page.heading()
    );
    let Some(a) = candidate(&page, "A >")? else {
        return Ok(());
    };
    let Some(b) = candidate(&page, "B >")? else {
        return Ok(());
    };
    println!("Source after both previews: {}", page.heading());
    let (selected, other) = match ask("Apply A, B or neither? [a/b/Enter]")?
        .to_lowercase()
        .as_str()
    {
        "a" => (&a, &b),
        "b" => (&b, &a),
        _ => {
            println!("Unchanged: {}", page.heading());
            return Ok(());
        }
    };
    page.apply(selected, Scope::Heading)
        .map_err(|err| io::Error::other(format!("application failed: {err:?}")))?;
    println!("Applied {}", selected.preview());
    let mut fork =
        Document::new("Portfolio").map_err(|err| io::Error::other(format!("{err:?}")))?;
    fork.apply(selected, Scope::Heading)
        .map_err(|err| io::Error::other(format!("replay failed: {err:?}")))?;
    if fork.apply(other, Scope::Heading) != Err(Refusal::Stale) {
        return Err(io::Error::other("expected the competing edit to be stale"));
    }
    println!(
        "Replay check: the competing patch was refused as stale.\nFinal heading: {}",
        page.heading()
    );
    Ok(())
}
