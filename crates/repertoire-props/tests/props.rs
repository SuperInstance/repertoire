//! The verification checks, and the one that matters most.

use repertoire_playbill::{Fuel, SandboxPolicy};
use repertoire_props::{verify, CommandOutcome, Failure, FakeSandbox, Harness, PropsError};

fn harness() -> Harness {
    Harness {
        name: String::from("rust_refactor"),
        source: String::from("equipment/rust_refactor.flux"),
        verification: vec![
            String::from("cargo check"),
            String::from("cargo clippy -- -D warnings"),
            String::from("cargo test"),
        ],
        fuel: Fuel {
            mind_seconds: 30,
            gpu_ms: 5000,
        },
        sandbox: SandboxPolicy {
            allow_write: vec![String::from("src/**")],
            deny: vec![String::from("Cargo.lock")],
        },
    }
}

#[test]
fn a_clean_run_passes() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![
        CommandOutcome::clean(),
        CommandOutcome::clean(),
        CommandOutcome::clean(),
    ]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert!(report.passed());
    assert_eq!(report.commands.len(), 3);
}

#[test]
fn a_command_that_writes_a_denied_path_fails_even_when_it_exits_zero() {
    // The discriminating test: a verification that only reads the exit
    // code would pass this scene, and the scene broke the sandbox.
    let mut sandbox = FakeSandbox::with_outcomes(vec![CommandOutcome {
        exit_code: 0,
        wrote: vec![String::from("Cargo.lock")],
        gpu_ms: 12,
        mind_ms: 30,
    }]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert!(!report.passed());
    assert_eq!(
        report.failure,
        Some(Failure::SandboxViolation {
            command: String::from("cargo check"),
            path: String::from("Cargo.lock"),
        })
    );
    // The run stopped at the first failure.
    assert_eq!(report.commands.len(), 1);
}

#[test]
fn a_command_that_writes_an_allowed_path_passes_the_sandbox_check() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![
        CommandOutcome {
            exit_code: 0,
            wrote: vec![String::from("src/main.rs")],
            gpu_ms: 12,
            mind_ms: 30,
        },
        CommandOutcome::clean(),
        CommandOutcome::clean(),
    ]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert!(report.passed(), "{:?}", report.failure);
}

#[test]
fn a_failing_command_fails_the_scene() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![CommandOutcome {
        exit_code: 101,
        wrote: vec![],
        gpu_ms: 0,
        mind_ms: 0,
    }]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert_eq!(
        report.failure,
        Some(Failure::ExitCode {
            command: String::from("cargo check"),
            code: 101,
        })
    );
}

#[test]
fn a_command_that_burns_more_fuel_than_the_budget_fails() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![CommandOutcome {
        exit_code: 0,
        wrote: vec![],
        gpu_ms: 5001,
        mind_ms: 10,
    }]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert_eq!(
        report.failure,
        Some(Failure::FuelExceeded {
            command: String::from("cargo check"),
            gpu_ms: 5001,
        })
    );
}

#[test]
fn a_command_that_takes_too_long_fails() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![CommandOutcome {
        exit_code: 0,
        wrote: vec![],
        gpu_ms: 10,
        mind_ms: 30_001,
    }]);
    let report = verify(&harness(), &mut sandbox).expect("ran");
    assert_eq!(
        report.failure,
        Some(Failure::MindExceeded {
            command: String::from("cargo check"),
            mind_ms: 30_001,
        })
    );
}

#[test]
fn a_harness_without_verification_is_refused() {
    let mut bare = harness();
    bare.verification.clear();
    let mut sandbox = FakeSandbox::default();
    assert!(matches!(
        verify(&bare, &mut sandbox).expect_err("must refuse"),
        PropsError::NoVerification
    ));
}

#[test]
fn the_sandbox_is_given_the_budget_and_the_policy_and_not_just_the_command() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![
        CommandOutcome::clean(),
        CommandOutcome::clean(),
        CommandOutcome::clean(),
    ]);
    verify(&harness(), &mut sandbox).expect("ran");
    let call = &sandbox.calls()[0];
    assert_eq!(call.command, "cargo check");
    assert_eq!(call.fuel_gpu_ms, 5000);
    assert_eq!(call.fuel_mind_seconds, 30);
    assert_eq!(call.allow_write, vec![String::from("src/**")]);
    assert_eq!(call.deny, vec![String::from("Cargo.lock")]);
}

#[test]
fn the_sandbox_is_given_every_command_in_order() {
    let mut sandbox = FakeSandbox::with_outcomes(vec![
        CommandOutcome::clean(),
        CommandOutcome::clean(),
        CommandOutcome::clean(),
    ]);
    verify(&harness(), &mut sandbox).expect("ran");
    assert_eq!(
        sandbox.seen(),
        vec![
            String::from("cargo check"),
            String::from("cargo clippy -- -D warnings"),
            String::from("cargo test")
        ]
    );
}
