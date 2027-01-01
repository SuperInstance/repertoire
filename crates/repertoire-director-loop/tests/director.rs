//! The casting arithmetic and the fan-out plan.

use repertoire_director_loop::{
    plan, AutoRouter, BoltzmannCaster, DirectorError, FakeRuntime, FixedRouter, InferenceRuntime,
    RoleOutput, SceneSpec,
};

fn qualities() -> Vec<(String, f64)> {
    vec![
        (String::from("rust-surgeon"), 0.9),
        (String::from("doc-writer"), 0.4),
        (String::from("librarian"), 0.1),
    ]
}

#[test]
fn the_weights_add_up_to_one() {
    let caster = BoltzmannCaster::new(0.5).expect("a usable temperature");
    let weights = caster.cast(&qualities()).expect("cast");
    let total: f64 = weights.iter().map(|w| w.probability).sum();
    assert!(
        (total - 1.0).abs() < 1e-12,
        "the weights added up to {total}"
    );
}

#[test]
fn the_better_role_is_always_more_likely() {
    let caster = BoltzmannCaster::new(0.5).expect("a usable temperature");
    let weights = caster.cast(&qualities()).expect("cast");
    assert!(weights[0].probability > weights[1].probability);
    assert!(weights[1].probability > weights[2].probability);
}

#[test]
fn a_cold_temperature_gives_the_scene_to_the_best_role() {
    let caster = BoltzmannCaster::new(1e-9).expect("a usable temperature");
    let weights = caster.cast(&qualities()).expect("cast");
    assert!(
        (weights[0].probability - 1.0).abs() < 1e-9,
        "{:?}",
        weights[0]
    );
    assert!(weights[1].probability < 1e-9);
}

#[test]
fn a_hot_temperature_spreads_the_scene() {
    let caster = BoltzmannCaster::new(1e6).expect("a usable temperature");
    let weights = caster.cast(&qualities()).expect("cast");
    for weight in &weights {
        assert!(
            (weight.probability - 1.0 / 3.0).abs() < 1e-3,
            "{:?}",
            weight
        );
    }
}

#[test]
fn the_arithmetic_survives_a_huge_quality() {
    // Without taking the best quality out first, exp(1000) overflows and
    // every weight becomes NaN.
    let caster = BoltzmannCaster::new(1.0).expect("a usable temperature");
    let weights = caster
        .cast(&[(String::from("great"), 1000.0), (String::from("poor"), 0.0)])
        .expect("cast");
    assert_eq!(weights[0].probability, 1.0);
    assert!(weights[0].probability.is_finite());
}

#[test]
fn a_temperature_of_zero_is_refused_rather_than_divided_by() {
    assert!(matches!(
        BoltzmannCaster::new(0.0).expect_err("must refuse"),
        DirectorError::InvalidTemperature { .. }
    ));
    assert!(matches!(
        BoltzmannCaster::new(f64::NAN).expect_err("must refuse"),
        DirectorError::InvalidTemperature { .. }
    ));
}

#[test]
fn a_quality_that_is_not_a_number_is_refused() {
    let caster = BoltzmannCaster::new(0.5).expect("a usable temperature");
    let err = caster
        .cast(&[(String::from("broken"), f64::INFINITY)])
        .expect_err("must refuse");
    assert!(
        matches!(err, DirectorError::NonFiniteQuality { .. }),
        "{err:?}"
    );
}

#[test]
fn the_shared_prefix_is_computed_once() {
    let scene = SceneSpec {
        setup: String::from("port the parser"),
        context_refs: vec![String::from("ctx: the failing test")],
    };
    let batch = plan(
        &scene,
        &[
            (String::from("rust-surgeon"), String::from("patch only")),
            (String::from("doc-writer"), String::from("explain only")),
        ],
    )
    .expect("planned");

    // The setup is in the prefix, once. It is not copied into the requests.
    assert!(batch.prefix.contains("port the parser"));
    for request in &batch.requests {
        assert!(!request.suffix.contains("port the parser"));
    }
    let prompt = batch.prompt_for("rust-surgeon").expect("the role is there");
    assert!(prompt.contains("port the parser"));
    assert!(prompt.contains("patch only"));
}

#[test]
fn an_empty_cast_is_refused() {
    let scene = SceneSpec {
        setup: String::from("something"),
        context_refs: vec![],
    };
    assert!(matches!(
        plan(&scene, &[]).expect_err("must refuse"),
        DirectorError::EmptyCast
    ));
}

#[test]
fn a_scene_without_a_setup_is_refused() {
    let scene = SceneSpec {
        setup: String::from("   "),
        context_refs: vec![],
    };
    assert!(matches!(
        plan(&scene, &[(String::from("a"), String::from("b"))]).expect_err("must refuse"),
        DirectorError::EmptySetup
    ));
}

#[test]
fn the_auto_route_may_name_one_or_two_roles_and_no_more() {
    let router = FixedRouter {
        roles: vec![String::from("rust-surgeon")],
    };
    assert_eq!(router.route("anything").expect("routed").len(), 1);

    let router = FixedRouter {
        roles: vec![String::from("a"), String::from("b")],
    };
    assert_eq!(router.route("anything").expect("routed").len(), 2);

    let router = FixedRouter {
        roles: vec![String::from("a"), String::from("b"), String::from("c")],
    };
    assert!(matches!(
        router.route("anything").expect_err("must refuse"),
        DirectorError::RouteTooLong { count: 3 }
    ));

    let router = FixedRouter { roles: vec![] };
    assert!(matches!(
        router.route("anything").expect_err("must refuse"),
        DirectorError::RouteEmpty
    ));
}

#[test]
fn the_fake_runtime_answers_once_per_request_in_order() {
    let mut runtime =
        FakeRuntime::with_responses(vec![String::from("first"), String::from("second")]);
    let scene = SceneSpec {
        setup: String::from("something"),
        context_refs: vec![],
    };
    let batch = plan(
        &scene,
        &[
            (String::from("a"), String::from("x")),
            (String::from("b"), String::from("y")),
        ],
    )
    .expect("planned");
    let answers: Vec<RoleOutput> = runtime.dispatch(&batch).expect("answered");
    assert_eq!(answers.len(), 2);
    assert_eq!(answers[0].role, "a");
    assert_eq!(answers[0].text, "first");
    assert_eq!(answers[1].role, "b");
    assert_eq!(answers[1].text, "second");
    assert_eq!(runtime.seen.len(), 1);
}
