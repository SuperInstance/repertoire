//! The tape's chain rules and its rewind.

use repertoire_stage_manager::{MemoryTape, SceneRecord, StageError, Tape, TapeBackend, TapeEntry};

fn scene(setup: &str) -> SceneRecord {
    SceneRecord {
        setup: setup.to_string(),
        cast: vec![String::from("rust-surgeon")],
        context_refs: vec![String::from("ctx: the failing test")],
        deadband: None,
        change: None,
        scars: vec![],
        recorded_at: String::from("2027-01-01T00:00:00Z"),
    }
}

#[test]
fn the_first_scene_has_no_parent_and_the_next_one_does() {
    let mut tape = Tape::new(MemoryTape::new());
    let first = tape.stage(scene("first")).expect("taped");
    let second = tape.stage(scene("second")).expect("taped");
    assert_eq!(first.entry.parent, None);
    assert_eq!(second.entry.parent, Some(first.commit.clone()));
    assert!(tape.validate_chain().is_ok());
}

#[test]
fn rewinding_writes_a_sibling_and_not_a_child() {
    // The discriminating test: a rewind that parented the new commit on
    // the rewound commit would be a child, and the tape could never go
    // back to where it was.
    let mut tape = Tape::new(MemoryTape::new());
    let first = tape.stage(scene("first")).expect("taped");
    let second = tape.stage(scene("second")).expect("taped");
    let again = tape
        .rewind(&second.commit, "use the other parser")
        .expect("rewound");
    assert_eq!(again.entry.parent, Some(first.commit.clone()));
    assert_ne!(again.entry.parent, Some(second.commit.clone()));
    assert_ne!(again.commit, second.commit);
}

#[test]
fn the_rewound_moment_stays_on_the_tape() {
    let mut tape = Tape::new(MemoryTape::new());
    let first = tape.stage(scene("first")).expect("taped");
    tape.rewind(&first.commit, "a different way")
        .expect("rewound");
    let moments = tape.moments();
    assert_eq!(moments.len(), 2);
    assert!(moments.iter().any(|m| m.commit == first.commit));
}

#[test]
fn the_scars_come_along_with_the_rewind() {
    let mut tape = Tape::new(MemoryTape::new());
    let mut scarred = scene("first");
    scarred.scars.push(repertoire_stage_manager::Scar {
        kind: String::from("verification"),
        detail: String::from("the patch did not apply"),
    });
    let first = tape.stage(scarred).expect("taped");
    let again = tape.rewind(&first.commit, "try again").expect("rewound");
    assert_eq!(again.entry.scars.len(), 1);
    assert_eq!(again.entry.scars[0].detail, "the patch did not apply");
}

#[test]
fn a_rewind_records_the_one_change() {
    let mut tape = Tape::new(MemoryTape::new());
    let first = tape.stage(scene("first")).expect("taped");
    let again = tape
        .rewind(&first.commit, "use the other parser")
        .expect("rewound");
    assert_eq!(again.entry.change.as_deref(), Some("use the other parser"));
}

#[test]
fn rewinding_a_commit_that_is_not_on_the_tape_is_refused() {
    let mut tape = Tape::new(MemoryTape::new());
    tape.stage(scene("first")).expect("taped");
    assert!(matches!(
        tape.rewind("c0000nope", "again").expect_err("must refuse"),
        StageError::UnknownCommit { .. }
    ));
}

#[test]
fn a_dangling_parent_is_refused() {
    let mut backend = MemoryTape::new();
    let entry = TapeEntry {
        commit: String::new(),
        parent: Some(String::from("c0000missing")),
        setup: String::from("first"),
        cast: vec![String::from("rust-surgeon")],
        context_refs: vec![],
        deadband: None,
        change: None,
        scars: vec![],
        recorded_at: String::from("2027-01-01T00:00:00Z"),
    };
    backend.write(entry).expect("written");
    let tape = Tape::new(backend);
    assert!(matches!(
        tape.validate_chain().expect_err("must refuse"),
        StageError::DanglingParent { .. }
    ));
}

#[test]
fn a_backend_that_hands_back_a_cycle_is_caught() {
    let tape = Tape::new(CycleTape);
    assert!(matches!(
        tape.validate_chain().expect_err("must refuse"),
        StageError::Cycle { .. }
    ));
}

/// A backend that does not keep its entries in order.
struct CycleTape;

impl TapeBackend for CycleTape {
    fn write(&mut self, _entry: TapeEntry) -> Result<String, StageError> {
        Err(StageError::Backend {
            message: String::from("this backend does not write"),
        })
    }

    fn get(&self, _commit: &str) -> Option<TapeEntry> {
        None
    }

    fn list(&self) -> Vec<TapeEntry> {
        let entry = |commit: &str, parent: &str| TapeEntry {
            commit: commit.to_string(),
            parent: Some(parent.to_string()),
            setup: String::from("s"),
            cast: vec![String::from("rust-surgeon")],
            context_refs: vec![],
            deadband: None,
            change: None,
            scars: vec![],
            recorded_at: String::from("2027-01-01T00:00:00Z"),
        };
        // The second entry names the first as its parent, but the first
        // comes after it: that is a cycle.
        vec![entry("b", "a"), entry("a", "b")]
    }
}

#[test]
fn a_scene_without_a_cast_is_refused() {
    let mut tape = Tape::new(MemoryTape::new());
    let mut empty = scene("first");
    empty.cast.clear();
    assert!(matches!(
        tape.stage(empty).expect_err("must refuse"),
        StageError::EmptyCast
    ));
}

#[test]
fn the_entry_survives_a_json_round_trip() {
    let mut tape = Tape::new(MemoryTape::new());
    let mut with_deadband = scene("first");
    with_deadband.deadband = Some(repertoire_stage_manager::Deadband {
        band: 0.05,
        yaw_ms: 300_000,
    });
    let staged = tape.stage(with_deadband).expect("taped");
    let json = staged.entry.to_json();
    let read = TapeEntry::from_json(&json).expect("reads back");
    assert_eq!(read, staged.entry);
}
