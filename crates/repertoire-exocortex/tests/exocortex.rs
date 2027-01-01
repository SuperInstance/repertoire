//! The house: the band, the yaw time, the log, and the index.

use repertoire_exocortex::{
    Deadband, DeterministicSealer, EarnedLog, EarnedRecord, ExoArtifact, ExoDecision, ExoError,
    ExoIndex, Flows, Gate, Judgment, Receipts, Sealer, WakeReason,
};

fn record(scene: &str, role: &str) -> EarnedRecord {
    EarnedRecord {
        scene_commit: scene.to_string(),
        role: role.to_string(),
        judgments: vec![Judgment {
            subject: String::from("src/parser.rs"),
            question: String::from("questions/clean.diff"),
            judge: String::from("judges/rust-surgeon"),
            noul: 0.91,
        }],
        flows: Flows {
            gradient: 18.0,
            curl: 0.4,
            harmonic: 0.0,
        },
        tokens: 412,
        receipts: Receipts {
            teacher: None,
            gpu_ms: 5120,
        },
        recorded_at: String::from("2027-01-01T00:00:00Z"),
    }
}

fn artifact() -> ExoArtifact {
    ExoArtifact {
        situation_hash: String::from("sit-abc"),
        script: String::from("exoj/patch_clean.exp.json"),
        band: 0.05,
        yaw_ms: 300_000,
        rung: 3,
        weave_version: String::from("weave-7"),
        seal: String::new(),
        promoted_via: String::from("jacquard standing-rule #12"),
    }
}

#[test]
fn a_measurement_inside_the_band_plays_the_scene() {
    let deadband = Deadband::new(0.05, 300_000).expect("a usable deadband");
    let decision = deadband.evaluate(0.97, 1000).expect("judged");
    assert!(decision.in_band);
    assert!(!decision.yaw_expired);
    assert_eq!(decision.gate, Gate::Autoplay);
}

#[test]
fn the_edge_of_the_band_is_inside_the_band() {
    let deadband = Deadband::new(0.05, 300_000).expect("a usable deadband");
    // A deviation of exactly the band is inside.
    let decision = deadband.evaluate(0.95, 0).expect("judged");
    assert!(decision.in_band);
    assert_eq!(decision.gate, Gate::Autoplay);
    // One step outside it is not.
    let decision = deadband.evaluate(0.949, 0).expect("judged");
    assert!(!decision.in_band);
    assert_eq!(decision.gate, Gate::Wake);
}

#[test]
fn the_yaw_time_expires_after_its_time_and_not_before() {
    let deadband = Deadband::new(0.05, 300_000).expect("a usable deadband");
    // At exactly the yaw time the whisper is still running.
    let decision = deadband.evaluate(0.99, 300_000).expect("judged");
    assert!(!decision.yaw_expired);
    assert_eq!(decision.gate, Gate::Autoplay);
    // One millisecond later it has expired, and the cast wakes even though
    // the band still held.
    let decision = deadband.evaluate(0.99, 300_001).expect("judged");
    assert!(decision.yaw_expired);
    assert!(decision.in_band);
    assert_eq!(decision.gate, Gate::Wake);
}

#[test]
fn a_band_or_a_yaw_that_cannot_be_used_is_refused() {
    assert!(matches!(
        Deadband::new(1.5, 1000).expect_err("must refuse"),
        ExoError::InvalidBand { .. }
    ));
    assert!(matches!(
        Deadband::new(0.05, 0).expect_err("must refuse"),
        ExoError::InvalidYaw { .. }
    ));
}

#[test]
fn the_earned_record_survives_a_json_round_trip() {
    let original = record("abc123", "rust-surgeon");
    let json = original.to_json();
    let read = EarnedRecord::from_json(&json).expect("reads back");
    assert_eq!(read, original);
    assert_eq!(json.get("type").and_then(|v| v.as_str()), Some("earned"));
}

#[test]
fn the_log_refuses_a_second_record_for_the_same_scene_and_role() {
    // The discriminating test: an append-only log that takes both records
    // would have two truths about one scene and one role.
    let mut log = EarnedLog::new();
    log.append(record("abc123", "rust-surgeon"))
        .expect("appended");
    let err = log
        .append(record("abc123", "rust-surgeon"))
        .expect_err("must refuse");
    assert!(matches!(err, ExoError::Duplicate { .. }), "{err:?}");
    assert_eq!(log.records().len(), 1);
    // A different role on the same scene is fine.
    log.append(record("abc123", "doc-writer"))
        .expect("appended");
    assert_eq!(log.for_scene("abc123").len(), 2);
}

#[test]
fn the_log_refuses_a_record_that_breaks_the_law() {
    let mut log = EarnedLog::new();
    let mut broken = record("abc123", "rust-surgeon");
    broken.judgments[0].noul = 1.5;
    assert!(matches!(
        log.append(broken).expect_err("must refuse"),
        ExoError::NoulOutOfRange { .. }
    ));
    assert_eq!(log.records().len(), 0);
}

#[test]
fn the_index_plays_the_script_when_the_band_holds() {
    let mut index = ExoIndex::new();
    index.insert(artifact()).expect("indexed");
    let decision = index.decide("sit-abc", 0.99, 1000).expect("decided");
    assert_eq!(
        decision,
        ExoDecision::Autoplay {
            script: String::from("exoj/patch_clean.exp.json"),
            band: 0.05,
            yaw_ms: 300_000,
        }
    );
}

#[test]
fn the_index_wakes_the_cast_when_the_band_is_breached() {
    let mut index = ExoIndex::new();
    index.insert(artifact()).expect("indexed");
    let decision = index.decide("sit-abc", 0.50, 1000).expect("decided");
    match decision {
        ExoDecision::Wake { reason } => {
            assert!(
                matches!(reason, WakeReason::BandBreach { .. }),
                "{reason:?}"
            );
        }
        other => panic!("expected a wake, got {other:?}"),
    }
}

#[test]
fn the_index_wakes_the_cast_when_the_yaw_time_has_run_out() {
    let mut index = ExoIndex::new();
    index.insert(artifact()).expect("indexed");
    let decision = index.decide("sit-abc", 0.99, 300_001).expect("decided");
    match decision {
        ExoDecision::Wake { reason } => {
            assert_eq!(
                reason,
                WakeReason::YawExpired {
                    elapsed_ms: 300_001
                }
            );
        }
        other => panic!("expected a wake, got {other:?}"),
    }
}

#[test]
fn a_new_index_is_empty() {
    let index = ExoIndex::new();
    assert!(index.is_empty());
    assert_eq!(index.len(), 0);
}

#[test]
fn an_unknown_situation_has_no_script() {
    let index = ExoIndex::new();
    assert_eq!(
        index.decide("sit-nope", 0.99, 0).expect("decided"),
        ExoDecision::NoMatch
    );
}

#[test]
fn an_artifact_with_the_wrong_seal_is_refused() {
    let sealer = DeterministicSealer;
    let mut forged = artifact();
    forged.seal = String::from("0000000000000000");
    let mut index = ExoIndex::new();
    assert!(matches!(
        index
            .insert_sealed(forged, &sealer)
            .expect_err("must refuse"),
        ExoError::SealMismatch { .. }
    ));
    assert_eq!(index.len(), 0);
}

#[test]
fn an_artifact_with_the_right_seal_is_kept() {
    let sealer = DeterministicSealer;
    let mut honest = artifact();
    honest.seal = sealer.seal(&honest);
    let mut index = ExoIndex::new();
    index.insert_sealed(honest, &sealer).expect("indexed");
    assert_eq!(index.len(), 1);
}
