//! The programs in the guide (`redesign/GUIDE.md`). An agent learns the
//! language from them, so each one must pass `muga check`.

use std::fs;
use std::path::Path;

use crate::support::Scratch;

/// The text of every block that the guide marks as `muga`.
fn programs_of_the_guide() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("redesign/GUIDE.md");
    let guide = fs::read_to_string(path).expect("the guide exists");
    let mut programs = Vec::new();
    let mut program: Option<String> = None;
    for line in guide.lines() {
        match &mut program {
            None if line == "```muga" => program = Some(String::new()),
            None => {}
            Some(text) if line == "```" => {
                programs.push(std::mem::take(text));
                program = None;
            }
            Some(text) => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    assert!(
        program.is_none(),
        "the last block of the guide is not closed"
    );
    programs
}

#[test]
fn every_program_in_the_guide_passes_the_check() {
    let programs = programs_of_the_guide();
    assert!(!programs.is_empty(), "the guide has no `muga` block");
    let scratch = Scratch::new();
    for (index, program) in programs.iter().enumerate() {
        let name = format!("block{}.muga", index + 1);
        scratch.file(&name, program);
        let check = scratch.muga(&["check", &name]);
        assert_eq!(check.out, "", "{program}");
        assert_eq!(check.err, "", "{program}");
        assert_eq!(check.status, Some(0), "{program}");
    }
}
