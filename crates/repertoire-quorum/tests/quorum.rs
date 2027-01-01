//! The quorum's law.

use repertoire_quorum::{tally, Ask, Cell, QuorumError, QuorumRule, Timbre};

fn cell(weight: i16) -> Cell {
    Cell::signed(weight).expect("the weight fits in a cell")
}

#[test]
fn an_abstention_is_doubt_and_not_a_zero() {
    let weights = [cell(40), cell(-25), cell(10)];
    let vote = tally(
        &weights,
        &[Timbre::Attract, Timbre::Attract, Timbre::Abstain],
    );
    assert_eq!(vote.net, 15);
    assert_eq!(vote.doubt, 10);
    assert_eq!(vote.verdict(), Timbre::Attract);
}

#[test]
fn a_vote_that_could_go_either_way_is_not_settled() {
    // The fleet's own worked example: the first voice says nothing, the
    // second is missing, and the third is against. Ten against twenty five
    // cannot settle, because the missing voice could be for.
    let weights = [cell(40), cell(-25), cell(10)];
    let vote = tally(&weights, &[Timbre::Ground, Timbre::Abstain, Timbre::Repel]);
    assert_eq!(vote.net, -10);
    assert_eq!(vote.doubt, 25);
    assert_eq!(vote.verdict(), Timbre::Abstain);
}

#[test]
fn a_weight_that_does_not_fit_is_refused_and_not_truncated() {
    assert!(matches!(
        Cell::signed(64),
        Err(QuorumError::AmplitudeTooLarge { weight: 64 })
    ));
    assert!(Cell::new(Timbre::Attract, 200).is_none());
}

#[test]
fn the_ask_asks_the_heaviest_first() {
    let weights = [cell(5), cell(40), cell(-20)];
    let mut voices = [Timbre::Abstain; 3];
    let mut ask = Ask::new(&weights, &mut voices).expect("the ask is set up");
    assert_eq!(ask.next(), Some(1));
    ask.hear(1, Timbre::Attract).expect("heard");
    assert_eq!(ask.next(), None);
    assert_eq!(ask.vote().verdict(), Timbre::Attract);
}

#[test]
fn the_ask_refuses_a_voice_that_is_not_there() {
    let weights = [cell(5)];
    let mut voices = [Timbre::Abstain; 1];
    let mut ask = Ask::new(&weights, &mut voices).expect("the ask is set up");
    assert!(matches!(
        ask.hear(7, Timbre::Attract).expect_err("must refuse"),
        QuorumError::UnknownVoice { index: 7 }
    ));
}

#[test]
fn an_ask_over_mismatched_lengths_is_refused() {
    let weights = [cell(5), cell(6)];
    let mut voices = [Timbre::Abstain; 1];
    assert!(matches!(
        Ask::new(&weights, &mut voices),
        Err(QuorumError::LengthMismatch { .. })
    ));
}

#[test]
fn an_abstention_could_be_any_of_the_three_known_answers() {
    assert!(Timbre::Abstain.could_be(Timbre::Attract));
    assert!(Timbre::Abstain.could_be(Timbre::Repel));
    assert!(Timbre::Abstain.could_be(Timbre::Ground));
    assert!(Timbre::Attract.could_be(Timbre::Attract));
    assert!(!Timbre::Attract.could_be(Timbre::Repel));
    assert!(Timbre::Ground.could_be(Timbre::Ground));
}

#[test]
fn the_quorum_needs_its_minimum_number_of_voices() {
    // The discriminating test: a rule that only looks at the balance calls
    // this settled, and the rule is wrong. One voice is not a quorum of
    // three.
    let rule = QuorumRule::new(3, 0.0).expect("a usable rule");
    let vote = tally(&[cell(40)], &[Timbre::Attract]);
    assert_eq!(vote.net, 40);
    assert!(vote.verdict() == Timbre::Attract);
    let outcome = rule.outcome(&vote, 1);
    assert!(!outcome.settled, "one voice is not three voices");
    assert_eq!(outcome.min_votes, 3);
}

#[test]
fn the_doubt_threshold_makes_the_bar_harder() {
    // A balance of 11 against a doubt of 10 clears the doubt by one.
    let vote = tally(&[cell(11), cell(10)], &[Timbre::Attract, Timbre::Abstain]);
    assert_eq!((vote.net, vote.doubt), (11, 10));

    // With no threshold the balance clears the doubt.
    let plain = QuorumRule::new(1, 0.0).expect("a usable rule");
    assert!(plain.settled(&vote, 1));

    // With half the doubt added to the bar it does not.
    let strict = QuorumRule::new(1, 0.5).expect("a usable rule");
    assert!(!strict.settled(&vote, 1));

    // A balance that clears the raised bar settles.
    let vote = tally(&[cell(16), cell(10)], &[Timbre::Attract, Timbre::Abstain]);
    assert!(strict.settled(&vote, 1));
}

#[test]
fn a_threshold_outside_zero_and_one_is_refused() {
    assert!(matches!(
        QuorumRule::new(3, 1.5).expect_err("must refuse"),
        QuorumError::InvalidThreshold { .. }
    ));
}
