//! Differential check against a separate TypeScript renderer.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test code fails loudly"
)]
use ogel_labs::Document;
use std::process::Command;

#[test]
#[ignore = "pending grant and TypeScript comparison"]
fn typescript_and_echo_agree_on_static_output() {
    let document = Document::new("Portfolio").unwrap();
    for title in ["Wesley", "Rust & TypeScript", "一 < 二 > zero", ""] {
        let plan = document.propose(title).unwrap();
        let reference=Command::new("node")
            .args(["--input-type=module","-e",
                "import {compile} from './compile.ts'; process.stdout.write(compile(process.argv[1]))",
                "--",title]).output().unwrap();
        assert!(
            reference.status.success(),
            "{}",
            String::from_utf8_lossy(&reference.stderr)
        );
        assert_eq!(String::from_utf8(reference.stdout).unwrap(), plan.preview());
        println!(
            "{} → {}  [{}]",
            document.heading(),
            plan.preview(),
            plan.patch_id()
        );
    }
}
