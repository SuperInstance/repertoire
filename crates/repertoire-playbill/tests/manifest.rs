//! The playbill reads the guide's manifest and refuses the ones that lie.

use repertoire_playbill::{glob_match, rules_conflict, PlaybillError, RoleManifest};

/// The manifest the architecture guide prints, unchanged.
const GUIDE_MANIFEST: &str = r#"name: rust-surgeon
face:
  lora: /models/loras/rust-surgeon
  style_prompt: "Emit unified diffs only."
  temperature: 0.2
  output_schema: schemas/patch.schema.json
props:
  harness: equipment/rust_refactor.flux
  sandbox: { allow_write: ["src/**"], deny: ["Cargo.lock"] }
  verification: ["cargo check", "cargo clippy -- -D warnings", "cargo test"]
  fuel: { mind_seconds: 30, gpu_ms: 5000 }
stage:
  whisper_w1: "never explain; patch only; if uncertain, abstain"
  quorum: { min_votes: 3, doubt_threshold: 0.15 }
  deadband: { metric: patch_applies_clean, band: 0.05, yaw_ms: 300_000 }
governance:
  params_surface: VARIANT
  invariants: ["no unwrap() in library code", "no unsafe w/o SAFETY:"]
  autonomy: 2
"#;

fn edited(from: &str, to: &str) -> String {
    GUIDE_MANIFEST.replace(from, to)
}

#[test]
fn reads_the_guides_manifest() {
    let manifest = RoleManifest::parse(GUIDE_MANIFEST).expect("the guide's manifest holds");
    assert_eq!(manifest.name, "rust-surgeon");
    assert_eq!(manifest.face.lora, "/models/loras/rust-surgeon");
    assert_eq!(manifest.face.style_prompt, "Emit unified diffs only.");
    assert_eq!(manifest.face.temperature, 0.2);
    assert_eq!(manifest.props.harness, "equipment/rust_refactor.flux");
    assert_eq!(manifest.props.verification.len(), 3);
    assert_eq!(manifest.props.fuel.mind_seconds, 30);
    assert_eq!(manifest.props.fuel.gpu_ms, 5000);
    assert_eq!(manifest.stage.quorum.min_votes, 3);
    assert_eq!(manifest.stage.quorum.doubt_threshold, 0.15);
    assert_eq!(manifest.stage.deadband.band, 0.05);
    assert_eq!(manifest.stage.deadband.yaw_ms, 300_000);
    assert_eq!(manifest.governance.autonomy, 2);
    assert_eq!(manifest.governance.invariants.len(), 2);
}

#[test]
fn refuses_autonomy_outside_one_to_five() {
    for bad in ["0", "6", "255"] {
        let text = edited("autonomy: 2", &format!("autonomy: {bad}"));
        let err = RoleManifest::parse(&text).expect_err("must refuse");
        assert!(
            matches!(err, PlaybillError::OutOfRange { ref path, .. } if path == "governance.autonomy"),
            "{bad} gave {err:?}"
        );
    }
}

#[test]
fn refuses_a_quoted_number() {
    let text = edited("temperature: 0.2", "temperature: \"0.2\"");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::TypeMismatch { ref path, .. } if path == "face.temperature"),
        "{err:?}"
    );
}

#[test]
fn refuses_an_unknown_field() {
    let text = edited(
        "  output_schema: schemas/patch.schema.json",
        "  output_schema: schemas/patch.schema.json\n  scratch_pad: /tmp/x",
    );
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::UnknownField { ref path } if path == "face.scratch_pad"),
        "{err:?}"
    );
}

#[test]
fn refuses_a_missing_field() {
    let text = edited("  output_schema: schemas/patch.schema.json\n", "");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::MissingField { ref path } if path == "face.output_schema"),
        "{err:?}"
    );
}

#[test]
fn refuses_a_duplicate_key() {
    let text = edited(
        "  temperature: 0.2",
        "  temperature: 0.2\n  temperature: 0.3",
    );
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(matches!(err, PlaybillError::Syntax { .. }), "{err:?}");
}

#[test]
fn refuses_a_zero_min_votes() {
    let text = edited("min_votes: 3", "min_votes: 0");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::OutOfRange { ref path, .. } if path == "stage.quorum.min_votes"),
        "{err:?}"
    );
}

#[test]
fn refuses_a_band_above_one() {
    let text = edited("band: 0.05", "band: 1.5");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::OutOfRange { ref path, .. } if path == "stage.deadband.band"),
        "{err:?}"
    );
}

#[test]
fn refuses_a_sandbox_where_allow_and_deny_overlap() {
    let text = edited("deny: [\"Cargo.lock\"]", "deny: [\"src/**\"]");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::SandboxConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn the_guides_sandbox_allows_src_and_never_the_lock_file() {
    let manifest = RoleManifest::parse(GUIDE_MANIFEST).expect("the guide's manifest holds");
    let sandbox = &manifest.props.sandbox;
    assert!(sandbox.allows("src/main.rs"));
    assert!(!sandbox.allows("Cargo.lock"));
    assert!(!sandbox.allows("README.md"));
}

#[test]
fn refuses_tabs_for_indentation() {
    let text = GUIDE_MANIFEST.replace("face:\n  lora:", "face:\n\tlora:");
    let err = RoleManifest::parse(&text).expect_err("must refuse");
    assert!(
        matches!(err, PlaybillError::Syntax { ref message, .. } if message.contains("tabs")),
        "{err:?}"
    );
}

#[test]
fn reads_a_block_sequence_of_invariants() {
    let text = r#"name: quiet
face:
  lora: l
  style_prompt: s
  temperature: 0.1
  output_schema: o
props:
  harness: h
  sandbox:
    allow_write:
      - src/**
    deny:
      - Cargo.lock
  verification:
    - cargo test
  fuel: { mind_seconds: 1, gpu_ms: 2 }
stage:
  whisper_w1: w
  quorum: { min_votes: 1, doubt_threshold: 0.0 }
  deadband: { metric: m, band: 0.0, yaw_ms: 1 }
governance:
  params_surface: VARIANT
  invariants:
    - one
    - two
  autonomy: 1
"#;
    let manifest = RoleManifest::parse(text).expect("the block manifest holds");
    assert_eq!(manifest.governance.invariants, vec!["one", "two"]);
    assert_eq!(manifest.props.sandbox.allow_write, vec!["src/**"]);
    assert_eq!(manifest.props.sandbox.deny, vec!["Cargo.lock"]);
}

#[test]
fn the_glob_matcher_knows_its_star_and_its_double_star() {
    assert!(glob_match("src/**", "src/a/b/c.rs"));
    assert!(glob_match("src/**", "src/a.rs"));
    assert!(glob_match("src/*", "src/a.rs"));
    assert!(!glob_match("src/*", "src/a/b.rs"));
    assert!(!glob_match("src/*", "srcx/a.rs"));
    assert!(glob_match("Cargo.lock", "Cargo.lock"));
    assert!(!glob_match("Cargo.lock", "Cargo.lock.bak"));
}

#[test]
fn two_rules_conflict_only_when_they_can_cover_the_same_path() {
    assert!(rules_conflict("src/**", "src/**"));
    assert!(rules_conflict("src/**", "src/main.rs"));
    assert!(rules_conflict("src/*", "src/main.rs"));
    assert!(!rules_conflict("src/**", "Cargo.lock"));
    assert!(!rules_conflict("src/**", "docs/**"));
}
