//! The frames were compared dot by dot with the JavaScript reference they are ported
//! from; the sums below hold them there. After an intended change of the picture, take the
//! new sums from the failure message.

use super::actor::Actor;
use super::canvas::{Canvas, on_sky, paint};
use super::cast::Person;
use super::director::{Director, Event, Voice};
use super::figure::{self, Spot};
use super::look::{Light, Mat};
use super::space::{Camera, DrawList};
use super::*;

const DT: f64 = 1.0 / 30.0;
const CLOCK: Clock = Clock {
    hour: 10,
    minute: 8,
    second: 36,
};
const PLACES: [PlaceId; 14] = [
    PlaceId::Bahnhof,
    PlaceId::Buero,
    PlaceId::Cafe,
    PlaceId::Klassenzimmer,
    PlaceId::Klinik,
    PlaceId::Konbini,
    PlaceId::Laden,
    PlaceId::Matsuri,
    PlaceId::Restaurant,
    PlaceId::Strasse,
    PlaceId::Unterkunft,
    PlaceId::Zuhause,
    PlaceId::Kleidung,
    PlaceId::Izakaya,
];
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
    assert_eq!(faces.len(), 39 * 96 * 96 * 4);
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

// The speaker never stands behind themselves; a stand-in of their sex does.
#[test]
fn the_speaker_is_not_in_the_background() {
    // Long enough for every large event, the train and the couple on the stairs.
    const VISIT: u32 = 3000;
    const MAN: &str = "tanaka-sensei";
    const WOMAN: &str = "nakamura-aki";
    // Sakura only rides the train at the station. The festival casts no Aoi, its host: there
    // nobody has to stand in.
    const DOUBLES: [(PlaceId, &str, Option<&str>); 10] = [
        (PlaceId::Cafe, "sakura", Some(WOMAN)),
        (PlaceId::Buero, "kimura", Some(MAN)),
        (PlaceId::Buero, "endo", Some(WOMAN)),
        (PlaceId::Buero, "nishida", Some(MAN)),
        (PlaceId::Zuhause, "yui", Some(WOMAN)),
        (PlaceId::Zuhause, "suzuki-father", Some(MAN)),
        (PlaceId::Bahnhof, "hayashi", Some(MAN)),
        (PlaceId::Bahnhof, "sakura", Some(WOMAN)),
        (PlaceId::Matsuri, "aoi", None),
        (PlaceId::Kleidung, "aoi", Some(WOMAN)),
    ];
    let (mut doubled, mut unfilled) = (Vec::new(), Vec::new());
    for (place, who, stand_in) in DOUBLES {
        let mut s = Stage::new(place, Some(who), TimeOfDay::Day).expect("a known id");
        run(&mut s, VISIT, Cue::default());
        frame(&mut s);

        let behind = s.background();
        if behind.contains(&who) {
            doubled.push((place, who));
        } else if stand_in.is_some_and(|s| !behind.contains(&s)) {
            unfilled.push((place, who));
        }
    }
    assert!(doubled.is_empty(), "doubled: {doubled:?}");
    assert!(unfilled.is_empty(), "no stand-in: {unfilled:?}");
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
        for second in 0..100 {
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
fn without_motion_nothing_changes() {
    let cue = Cue {
        mood: Mood::Thinking,
        mouth: Viseme::O.mouth(0.7),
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

// A surprise lasts a while; where time stands still it would stay for good.
#[test]
fn without_motion_no_surprise_stays() {
    let still = Cue {
        motion: Motion::Off,
        ..Cue::default()
    };
    for place in PLACES {
        let mut s = stage(place, TimeOfDay::Night);
        run(&mut s, 45, Cue::default());
        s.step(DT, still);
        let calm = frame(&mut s);
        for secret in s.secrets() {
            s.poke(secret.id);
            s.step(0.0, still);
            assert_eq!(frame(&mut s), calm, "{place:?}, {}", secret.id);
        }
    }
}

#[test]
fn places_go_by_the_names_of_the_scenarios() {
    let names = [
        "zuhause",
        "bahnhof",
        "klinik",
        "buero",
        "klassenzimmer",
        "strasse",
        "laden",
        "cafe",
        "unterkunft",
        "restaurant",
        "matsuri",
        "konbini",
        "kleidung",
        "izakaya",
    ];
    for name in names {
        assert!(PlaceId::from_name(name).is_some(), "{name}");
    }
    assert_eq!(PlaceId::from_name("mond"), None);
    assert_eq!(PlaceId::Klinik.time(), TimeOfDay::Morning);
    assert_eq!(PlaceId::Matsuri.time(), TimeOfDay::Night);
}

fn blank() -> Canvas {
    Canvas::new(STAGE_W, STAGE_H, Light::of(TimeOfDay::Day))
}

// The dot at `(x, y)`.
fn at(x: usize, y: usize) -> usize {
    y * STAGE_W as usize + x
}

#[test]
fn nearer_things_cover_farther_ones() {
    let mut c = blank();
    let mut list = DrawList::default();
    // Added nearest first: the order in the list must not matter.
    for (z, mat) in [(0.5, Mat::Red), (1.0, Mat::Green), (0.7, Mat::Blue)] {
        let x = z * 20.0;
        list.add(z, move |c| c.rect([x, 0.0, 30.0, 10.0], paint(mat, 0.5)));
    }
    list.paint(&mut c);

    assert!(c.is(at(15, 5), Mat::Red), "the nearest is on top");
    assert!(
        c.is(at(42, 5), Mat::Blue),
        "the middle one covers the far one"
    );
    assert!(c.is(at(46, 5), Mat::Green));
}

#[test]
fn a_turned_camera_sees_depth_across_the_room() {
    let head_on = Camera::new([120.0, 48.0], [40.0, 200.0], [8.0, 90.0]);
    assert_eq!(head_on.depth(30.0, 0.5), 0.5);
    assert_eq!(head_on.project([140.0, 90.0, 0.5]), (160.0, 132.0));

    let turned = head_on.turned(0.4);
    assert!(turned.depth(200.0, 0.5) > turned.depth(40.0, 0.5));
    assert!(turned.project([120.0, 48.0, 1.0]).0 < 120.0);

    // The vanishing point may sit off the middle.
    let aside = head_on.center([60.0, 30.0]);
    assert_eq!(aside.project([120.0, 48.0, 1.0]), (60.0, 30.0));
}

// Steps the director for `seconds` and returns the scene times events started at.
fn starts(d: &mut Director, t: &mut f64, seconds: f64, voice: Voice) -> Vec<f64> {
    const EVENTS: [Event; 2] = [Event::new("a", 5.0), Event::new("b", 3.0)];
    let mut found = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        *t += DT;
        d.step(&EVENTS, *t, DT, voice);
        let running: Vec<f64> = EVENTS.iter().map(|e| d.on(e.name, *t)).collect();
        assert!(running.iter().filter(|&&s| s >= 0.0).count() <= 1);
        if running.contains(&0.0) {
            found.push(*t);
        }
    }
    found
}

#[test]
fn large_events_are_seldom_and_wait_for_silence() {
    let (mut director, mut t) = (Director::default(), 0.0);
    assert!(starts(&mut director, &mut t, 60.0, Voice::Speaking).is_empty());

    let found = starts(&mut director, &mut t, 300.0, Voice::Quiet);
    assert!(found.len() > 4, "{found:?}");
    assert!(found[0] >= 64.9, "a hush after speaking: {found:?}");
    for pair in found.windows(2) {
        assert!(pair[1] - pair[0] > 26.0, "{found:?}");
    }
}

fn changed_dots(before: &[u8], after: &[u8]) -> usize {
    let dots = before.chunks(4).zip(after.chunks(4));
    dots.filter(|(a, b)| a != b).count()
}

// The steps at which an event begins or ends within the first minutes, with its name.
fn changes(place: PlaceId) -> Vec<(u32, &'static str)> {
    const STEPS: u32 = 150 * 30;
    let mut s = stage(place, TimeOfDay::Night);
    let mut found = Vec::new();
    let mut before = None;
    for step in 0..STEPS {
        run(&mut s, 1, Cue::default());
        let now = s.event();
        if now != before {
            found.extend(now.or(before).map(|name| (step, name)));
        }
        before = now;
    }
    found
}

// Nobody stands there from one frame to the next, or is gone: who comes, walks in.
#[test]
fn events_begin_and_end_softly() {
    const JUMP: usize = 350;
    let mut jumps = Vec::new();
    for place in PLACES {
        let (mut s, mut done) = (stage(place, TimeOfDay::Night), 0);
        for (step, name) in changes(place) {
            run(&mut s, step - done, Cue::default());
            let before = frame(&mut s);
            run(&mut s, 1, Cue::default());
            done = step + 1;
            let after = frame(&mut s);
            let changed = changed_dots(&before, &after);
            if changed > JUMP {
                jumps.push((place, name, step, changed));
            }
        }
    }
    assert!(jumps.is_empty(), "{jumps:?}");
}

// Windows and passengers keep their places when the train comes to a halt.
#[test]
fn the_train_stops_without_a_jump() {
    // The second event brings it in; it halts 6.8 s later.
    const HALT: u32 = 1888 + 204;
    const MOVING: usize = 1000;
    let mut s = stage(PlaceId::Bahnhof, TimeOfDay::Night);
    run(&mut s, HALT - 10, Cue::default());
    let mut before = frame(&mut s);
    for step in HALT - 10..HALT + 10 {
        run(&mut s, 1, Cue::default());
        let after = frame(&mut s);
        let changed = changed_dots(&before, &after);
        assert!(changed < MOVING, "step {step}: {changed} dots");
        before = after;
    }
}

#[test]
fn masks_and_bubbles_keep_their_place() {
    let mut c = blank();
    c.rect([0.0, 0.0, 240.0, 120.0], paint(Mat::Wall, 0.5));
    c.rect([0.0, 0.0, 120.0, 60.0], paint(Mat::Sky, 0.5));
    c.through(on_sky, |c| {
        c.rect([100.0, 40.0, 40.0, 40.0], paint(Mat::Red, 0.5));
    });
    assert!(c.is(at(110, 50), Mat::Red));
    assert!(!c.is(at(130, 50), Mat::Red), "only onto the sky");

    // Said in the middle of a placed thing, shown right of the person in front.
    c.placed([0.0, 0.0], [10.0, 0.0], 1.0, |c| c.say("にゃ！", 0.0, 20.0));
    assert!(!c.is(at(95, 24), Mat::White), "not before its turn");
    c.bubbles();
    assert!(c.is(at(89, 24), Mat::White));
}

const PLACE_SUMS: [u64; 56] = [
    0xd169_2350_402c_bc43,
    0x634b_3ce2_189a_bc35,
    0x1121_aa50_72c4_fefd,
    0x42cb_024d_1140_c23c,
    0x8ab8_b21e_d261_956a,
    0x5534_309a_f4e1_94d3,
    0xca5a_ae2d_a8dd_7661,
    0x3e07_1b08_0069_b7e5,
    0x6a42_723a_92ec_705b,
    0xf204_47a6_2f48_4105,
    0xf257_f887_e5a5_5092,
    0xe337_2552_8b54_b773,
    0xf006_9e43_f64d_d8dd,
    0xc5ee_2578_d81d_b68f,
    0xb033_c315_f5a1_d61e,
    0xdb4b_2fb1_451a_989b,
    0xe32d_6445_5183_864e,
    0x1adb_342b_5b40_5885,
    0x0031_3628_7b2e_20c5,
    0xed79_bc50_4a0e_a500,
    0x34a9_4cba_6ed4_2268,
    0x001f_ead2_c9f6_3042,
    0xb402_6f86_a7fa_5449,
    0xd956_baf1_a8d7_a472,
    0xbb3b_36c9_934f_f335,
    0xcc0a_17b4_d956_d0f4,
    0xb6c8_4868_8800_3902,
    0xc213_e80e_86b8_7871,
    0x268a_8c93_570a_fc92,
    0xb6ba_2bcd_b8a7_9a70,
    0xc578_49e3_25b0_fcd2,
    0xeba6_e374_80ab_dd0a,
    0x0477_e617_7ebc_697b,
    0x30d6_68c7_87d1_1151,
    0x2220_283c_f536_106e,
    0xab14_2e12_db01_b2ae,
    0x84a5_128e_a380_d4cd,
    0x8c67_39cc_1ddb_06b9,
    0xc5fa_debe_a37a_be08,
    0xf28c_7606_cc3d_ce37,
    0x9692_92d4_0edc_2edf,
    0x2e56_34ca_4d2c_a90f,
    0x8847_7d3e_f476_dc3e,
    0xecae_0efb_4a2f_4c63,
    0x335a_1361_098b_11ce,
    0x84f2_672d_e06f_4a7a,
    0xb5cf_4628_16ab_6351,
    0x8f89_6d48_13fb_7733,
    0x4a1b_7051_2f8b_7c9b,
    0xecbf_4bd0_cf70_7a09,
    0x3510_b8ae_dbbe_c610,
    0xebb2_d947_f149_c027,
    0x7ba2_dd44_16b1_ea75,
    0x2f1a_6801_79bc_d3e8,
    0x5e1e_09d5_0049_7cc5,
    0xfdca_2cf2_2684_2c86,
];
const POKE_SUMS: [u64; 14] = [
    0x07e5_d0c9_f510_da5f,
    0x02d4_582f_9401_608a,
    0xeb54_59fb_bfc9_4b6a,
    0xc6b4_6a98_bf47_71e3,
    0xfdf0_b23f_9e64_64b8,
    0xf868_a084_6396_3a7f,
    0x718d_c489_5ba1_51e9,
    0xec6e_467f_b022_2bb7,
    0x597b_20b2_4a76_b277,
    0xac27_7e52_be92_8ef5,
    0xd9f0_08ab_8ec6_45d3,
    0xaa49_565f_08bd_7b39,
    0xf58e_21d1_37ec_4c20,
    0x04b6_0215_424f_c7b5,
];
const FACES_SUM: u64 = 0xbac7_3391_c088_4069;
const CROWD_SUM: u64 = 0x7c67_b2e3_edfb_ab14;

// /LF119/: a house of the path shows its place without the person.
#[test]
fn a_vacated_place_leaves_out_its_person() {
    let place = PlaceId::Konbini;
    let mut full = stage(place, place.time());
    let mut empty = stage(place, place.time());
    empty.vacate();

    let with = frame(&mut full);
    let without = frame(&mut empty);
    assert_ne!(with, without);

    // Who it was does not matter once they are gone.
    let mut other = Stage::new(place, Some("aoi"), place.time()).expect("a known id");
    other.vacate();
    assert_eq!(frame(&mut other).len(), without.len());
}
