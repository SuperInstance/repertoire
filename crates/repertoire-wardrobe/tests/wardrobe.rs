//! The wardrobe's eviction rule, and its failure path.

use repertoire_wardrobe::{
    DressOutcome, FakeRuntime, LoraRuntime, Residency, Wardrobe, WardrobeError,
};

#[test]
fn a_dressed_role_is_warm() {
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    let outcome = wardrobe
        .dress("rust-surgeon", "/loras/rust", &mut runtime)
        .expect("dressed");
    assert_eq!(outcome, DressOutcome::Dressed { evicted: None });
    assert_eq!(wardrobe.residency("rust-surgeon"), Some(Residency::Warm));
    assert_eq!(runtime.loaded(), vec![String::from("/loras/rust")]);
}

#[test]
fn dressing_a_role_that_is_already_here_does_not_load_it_again() {
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    wardrobe
        .dress("rust-surgeon", "/loras/rust", &mut runtime)
        .expect("dressed");
    let outcome = wardrobe
        .dress("rust-surgeon", "/loras/rust", &mut runtime)
        .expect("already there");
    assert_eq!(outcome, DressOutcome::AlreadyResident);
    assert_eq!(runtime.calls(), ["load /loras/rust"]);
}

#[test]
fn the_cold_costume_goes_out_before_the_older_warm_one() {
    // This is the discriminating test: a wardrobe that evicts by age alone
    // would push the rust surgeon out here, and the wrong costume is
    // exactly the bug the guide's rule exists to prevent.
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    wardrobe
        .dress("rust-surgeon", "/loras/rust", &mut runtime)
        .expect("dressed");
    wardrobe
        .dress("doc-writer", "/loras/doc", &mut runtime)
        .expect("dressed");

    // The rust surgeon was dressed first, so it is the OLDER of the two.
    // A wardrobe that evicts by age alone would push it out here.
    assert!(wardrobe.entries()[0].last_used < wardrobe.entries()[1].last_used);
    assert_eq!(wardrobe.entries()[0].role, "rust-surgeon");

    // The doc writer cools. Now the two have different residencies, and the
    // colder one is also the newer one: heat has to beat age.
    wardrobe.cool("doc-writer").expect("cooled");
    wardrobe.cold("doc-writer").expect("cold");

    let outcome = wardrobe
        .dress("librarian", "/loras/lib", &mut runtime)
        .expect("dressed");
    assert_eq!(
        outcome,
        DressOutcome::Dressed {
            evicted: Some(String::from("doc-writer"))
        }
    );
    assert_eq!(
        runtime.loaded(),
        vec![String::from("/loras/rust"), String::from("/loras/lib")]
    );
}

#[test]
fn within_one_residency_the_oldest_goes_out_first() {
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    wardrobe
        .dress("first", "/loras/first", &mut runtime)
        .expect("dressed");
    wardrobe
        .dress("second", "/loras/second", &mut runtime)
        .expect("dressed");
    wardrobe.touch("second").expect("worn");
    let outcome = wardrobe
        .dress("third", "/loras/third", &mut runtime)
        .expect("dressed");
    assert_eq!(
        outcome,
        DressOutcome::Dressed {
            evicted: Some(String::from("first"))
        }
    );
}

#[test]
fn a_warm_costume_is_evicted_last() {
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    wardrobe
        .dress("warm", "/loras/warm", &mut runtime)
        .expect("dressed");
    wardrobe
        .dress("cooling", "/loras/cooling", &mut runtime)
        .expect("dressed");
    wardrobe.cool("cooling").expect("cooled");
    let outcome = wardrobe
        .dress("third", "/loras/third", &mut runtime)
        .expect("dressed");
    assert_eq!(
        outcome,
        DressOutcome::Dressed {
            evicted: Some(String::from("cooling"))
        }
    );
}

#[test]
fn a_refused_load_leaves_the_wardrobe_as_it_was() {
    let mut runtime = FakeRuntime::new();
    runtime.fail_to_load = Some(String::from("/loras/new"));
    let mut wardrobe = Wardrobe::new(1).expect("one costume fits");
    wardrobe
        .dress("old", "/loras/old", &mut runtime)
        .expect("dressed");

    let err = wardrobe
        .dress("new", "/loras/new", &mut runtime)
        .expect_err("the load was refused");
    assert!(matches!(err, WardrobeError::Runtime { .. }), "{err:?}");

    // The costume that was pushed out is back, and nothing new arrived.
    assert_eq!(wardrobe.len(), 1);
    assert_eq!(wardrobe.entries()[0].role, "old");
    assert_eq!(wardrobe.residency("new"), None);
    assert_eq!(runtime.loaded(), vec![String::from("/loras/old")]);
}

#[test]
fn a_new_wardrobe_is_empty() {
    let wardrobe = Wardrobe::new(2).expect("two costumes fit");
    assert!(wardrobe.is_empty());
    assert_eq!(wardrobe.len(), 0);
    assert_eq!(wardrobe.capacity(), 2);
}

#[test]
fn a_wardrobe_with_no_room_is_refused() {
    assert!(matches!(
        Wardrobe::new(0).expect_err("must refuse"),
        WardrobeError::NoCapacity
    ));
}

#[test]
fn an_unknown_role_is_refused() {
    let mut wardrobe = Wardrobe::new(2).expect("two costumes fit");
    assert!(matches!(
        wardrobe.touch("nobody").expect_err("must refuse"),
        WardrobeError::UnknownRole { .. }
    ));
}

#[test]
fn the_fake_runtime_records_the_calls_in_order() {
    let mut runtime = FakeRuntime::new();
    let mut wardrobe = Wardrobe::new(1).expect("one costume fits");
    wardrobe
        .dress("a", "/loras/a", &mut runtime)
        .expect("dressed");
    wardrobe
        .dress("b", "/loras/b", &mut runtime)
        .expect("dressed");
    assert_eq!(
        runtime.calls(),
        [
            String::from("load /loras/a"),
            String::from("unload /loras/a"),
            String::from("load /loras/b")
        ]
    );
}
