//! The differential oracle: this crate's arithmetic against the published
//! `qthe` 2.0.0 crate.
//!
//! `qthe` is a **dev-dependency and an oracle only**. It is never a
//! runtime dependency of the L1 core.

use qthe::{tally as qthe_tally, Ask as QtheAsk, Cell as QtheCell, Timbre as QtheTimbre};
use repertoire_quorum::{tally, Ask, Cell, Timbre};

/// A small deterministic generator, so the vectors are the same every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

fn timbre_of(t: QtheTimbre) -> Timbre {
    match t {
        QtheTimbre::Ground => Timbre::Ground,
        QtheTimbre::Attract => Timbre::Attract,
        QtheTimbre::Repel => Timbre::Repel,
        QtheTimbre::Abstain => Timbre::Abstain,
    }
}

fn qthe_timbre_of(t: Timbre) -> QtheTimbre {
    match t {
        Timbre::Ground => QtheTimbre::Ground,
        Timbre::Attract => QtheTimbre::Attract,
        Timbre::Repel => QtheTimbre::Repel,
        Timbre::Abstain => QtheTimbre::Abstain,
    }
}

#[test]
fn the_tally_agrees_with_the_published_qthe_crate() {
    let mut rng = Lcg(0x5eed);
    for round in 0..1000 {
        let count = (rng.next() % 6 + 1) as usize;
        let mut weights: Vec<Cell> = Vec::new();
        let mut qthe_weights: Vec<QtheCell> = Vec::new();
        let mut voices: Vec<Timbre> = Vec::new();
        let mut qthe_voices: Vec<QtheTimbre> = Vec::new();
        for _ in 0..count {
            let raw = (rng.next() % 127) as i16 - 63;
            weights.push(Cell::signed(raw).expect("the weight fits"));
            qthe_weights.push(QtheCell::signed(raw as i8));
            let voice = match rng.next() % 4 {
                0 => QtheTimbre::Ground,
                1 => QtheTimbre::Attract,
                2 => QtheTimbre::Repel,
                _ => QtheTimbre::Abstain,
            };
            voices.push(timbre_of(voice));
            qthe_voices.push(voice);
        }
        let mine = tally(&weights, &voices);
        let theirs = qthe_tally(&qthe_weights, &qthe_voices);
        assert_eq!(mine.net, theirs.net, "round {round}");
        assert_eq!(mine.doubt, theirs.doubt, "round {round}");
        assert_eq!(mine.verdict(), timbre_of(theirs.verdict()), "round {round}");
    }
}

#[test]
fn the_ask_asks_the_same_people_in_the_same_order() {
    let mut rng = Lcg(0xc0ffee);
    for round in 0..500 {
        let count = (rng.next() % 6 + 1) as usize;
        let mut weights: Vec<Cell> = Vec::new();
        let mut qthe_weights: Vec<QtheCell> = Vec::new();
        for _ in 0..count {
            let raw = (rng.next() % 127) as i16 - 63;
            weights.push(Cell::signed(raw).expect("the weight fits"));
            qthe_weights.push(QtheCell::signed(raw as i8));
        }
        let mut voices: Vec<Timbre> = vec![Timbre::Abstain; count];
        let mut qthe_voices: Vec<QtheTimbre> = vec![QtheTimbre::Abstain; count];

        let mut mine = Ask::new(&weights, &mut voices).expect("the ask is set up");
        let mut theirs = QtheAsk::new(&qthe_weights, &mut qthe_voices);

        let mut steps = 0;
        loop {
            let my_next = mine.next();
            let their_next = theirs.next();
            assert_eq!(my_next, their_next, "round {round} step {steps}");
            match my_next {
                None => break,
                Some(who) => {
                    let voice = match rng.next() % 4 {
                        0 => Timbre::Ground,
                        1 => Timbre::Attract,
                        2 => Timbre::Repel,
                        _ => Timbre::Abstain,
                    };
                    mine.hear(who, voice).expect("heard");
                    theirs.hear(who, qthe_timbre_of(voice));
                    steps += 1;
                    if steps > 12 {
                        break;
                    }
                }
            }
        }
        assert_eq!(mine.vote().net, theirs.vote().net, "round {round}");
        assert_eq!(mine.vote().doubt, theirs.vote().doubt, "round {round}");
    }
}
