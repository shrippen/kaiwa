//! The frames were compared dot by dot with the JavaScript reference they are ported
//! from; the sums below hold them there. After an intended change of the picture, take the
//! new sums from the failure message.

use super::actor::Actor;
use super::canvas::{Canvas, paint};
use super::cast::Person;
use super::figure::{self, Spot};
use super::look::{Light, Mat};
use super::*;

const DT: f64 = 1.0 / 30.0;
const CLOCK: Clock = Clock {
    hour: 10,
    minute: 8,
    second: 36,
};
const PLACES: [PlaceId; 1] = [PlaceId::Konbini];
const TIMES: [TimeOfDay; 4] = [
    TimeOfDay::Morning,
    TimeOfDay::Day,
    TimeOfDay::Evening,
    TimeOfDay::Night,
];

// FNV-1a.
fn sum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn stage(place: PlaceId, time: TimeOfDay) -> Stage {
    Stage::new(place, None, time).expect("the host exists")
}

fn run(stage: &mut Stage, steps: u32, cue: Cue) {
    for _ in 0..steps {
        stage.step(DT, cue);
    }
}

fn frame(stage: &mut Stage) -> Vec<u8> {
    stage.draw(CLOCK).to_vec()
}

#[test]
fn places_look_like_the_reference() {
    let mut sums = Vec::new();
    for place in PLACES {
        for time in TIMES {
            let mut s = stage(place, time);
            run(&mut s, 30, Cue::default());
            sums.push(sum(&frame(&mut s)));
        }
    }
    assert_eq!(sums, PLACE_SUMS, "{sums:#x?}");
}

#[test]
fn poked_secrets_look_like_the_reference() {
    let mut sums = Vec::new();
    for place in PLACES {
        let mut s = stage(place, TimeOfDay::Night);
        run(&mut s, 60, Cue::default());
        for secret in s.secrets() {
            s.poke(secret.id);
        }
        let mut pictures = Vec::new();
        // While they run, and a moment later.
        for steps in [6, 30] {
            run(&mut s, steps, Cue::default());
            pictures.extend(frame(&mut s));
        }
        sums.push(sum(&pictures));
    }
    assert_eq!(sums, POKE_SUMS, "{sums:#x?}");
}

#[test]
fn everybody_looks_like_the_reference() {
    let cue = Cue {
        mouth: Viseme::A.mouth(0.8),
        ..Cue::default()
    };
    let faces: Vec<u8> = Person::ids()
        .flat_map(|who| portrait(who, TimeOfDay::Evening, cue).expect("a known id"))
        .collect();
    assert_eq!(faces.len(), 38 * 96 * 96 * 4);
    assert_eq!(sum(&faces), FACES_SUM, "{:#x}", sum(&faces));
}

// People at the back: small, overlapping, some without rim light.
// id, mood, x, y, scale, first owner.
const CROWD: [(&str, Mood, f64, f64, f64, u8); 6] = [
    ("kasse", Mood::Neutral, -6.0, 60.0, 0.2, 1),
    ("okada", Mood::Happy, 20.0, 40.0, 0.3, 1),
    ("ogawa", Mood::Thinking, 60.0, 20.0, 0.45, 11),
    ("aoi", Mood::Neutral, 100.0, 10.0, 0.6, 20),
    ("verkaeufer", Mood::Neutral, 130.0, 30.0, 0.35, 11),
    ("hayashi", Mood::Happy, 150.0, 5.0, 0.55, 30),
];

#[test]
fn small_figures_look_like_the_reference() {
    let mut c = Canvas::new(STAGE_W, STAGE_H, Light::of(TimeOfDay::Day));
    let whole = [0.0, 0.0, f64::from(STAGE_W), f64::from(STAGE_H)];
    c.rect(whole, paint(Mat::Sky, |_, y| y / f64::from(STAGE_H)));
    for (who, mood, x, y, scale, owner) in CROWD {
        let mut actor = Actor::new(Person::find(who).expect("a known id"), 7);
        for _ in 0..40 {
            actor.step(1.0 / 60.0, 0.0, (mood, Mouth::default(), Motion::On), None);
        }
        actor.rig.lid = 1.0;
        let spot = Spot { x, y, scale, owner };
        figure::draw(&mut c, &actor, spot, 2.0);
    }
    let mut rgba = vec![0; (STAGE_W * STAGE_H * 4) as usize];
    c.finish(&mut rgba);
    assert_eq!(sum(&rgba), CROWD_SUM, "{:#x}", sum(&rgba));
}

#[test]
fn unknown_people_are_refused() {
    assert!(Stage::new(PlaceId::Konbini, Some("nobody"), TimeOfDay::Day).is_none());
    assert!(portrait("nobody", TimeOfDay::Day, Cue::default()).is_none());
}

#[test]
fn every_secret_can_be_hit() {
    for place in PLACES {
        let s = stage(place, TimeOfDay::Day);
        for secret in s.secrets() {
            let [x, y, w, h] = secret.area;
            assert_eq!(s.hit(x + w / 2.0, y + h / 2.0), Some(secret.id));
        }
        assert_eq!(s.hit(239.0, 0.0), None);
    }
}

#[test]
fn poking_changes_the_picture() {
    for place in PLACES {
        for secret in stage(place, TimeOfDay::Day).secrets() {
            let (mut calm, mut poked) =
                (stage(place, TimeOfDay::Day), stage(place, TimeOfDay::Day));
            run(&mut calm, 30, Cue::default());
            run(&mut poked, 30, Cue::default());
            poked.poke(secret.id);
            run(&mut calm, 12, Cue::default());
            run(&mut poked, 12, Cue::default());
            assert_ne!(frame(&mut calm), frame(&mut poked), "{}", secret.id);
        }
    }
}

// Also runs every text a place writes past the glyph table, which asserts in tests.
#[test]
fn a_long_visit_has_all_its_letters() {
    for place in PLACES {
        let mut s = stage(place, TimeOfDay::Night);
        for second in 0..40 {
            if second % 7 == 0 {
                for secret in s.secrets() {
                    s.poke(secret.id);
                }
            }
            run(&mut s, 30, Cue::default());
            frame(&mut s);
        }
    }
}

#[test]
fn revealing_marks_the_secrets() {
    let mut s = stage(PlaceId::Konbini, TimeOfDay::Day);
    let hidden = frame(&mut s);
    s.set_reveal(Reveal::On);
    assert_ne!(frame(&mut s), hidden);
    s.set_reveal(Reveal::Off);
    assert_eq!(frame(&mut s), hidden);
}

#[test]
fn without_motion_nothing_changes() {
    let cue = Cue {
        mood: Mood::Thinking,
        mouth: Viseme::O.mouth(0.7),
        gaze: Some((200.0, 30.0)),
        motion: Motion::Off,
    };
    for place in PLACES {
        let mut s = stage(place, TimeOfDay::Night);
        run(&mut s, 45, Cue::default());
        s.step(DT, cue);
        let first = frame(&mut s);
        // Past blinks, trains and doors, with uneven frames.
        for i in 0..300 {
            s.step(if i % 2 == 0 { DT } else { 0.2 }, cue);
            assert_eq!(frame(&mut s), first, "{place:?}, step {i}");
        }
    }
}

const PLACE_SUMS: [u64; 4] = [
    0x22c8_79dd_1985_3659,
    0x4d09_7d83_e6ed_3531,
    0x7e78_8b69_f256_e0a9,
    0xb59d_d9a9_4794_3e54,
];
const POKE_SUMS: [u64; 1] = [0x906e_6d00_66dd_b974];
const FACES_SUM: u64 = 0x5fdd_4676_7e79_748b;
const CROWD_SUM: u64 = 0xe0a3_fa6a_827a_d092;
