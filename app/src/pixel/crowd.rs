//! The people of a place besides the one in front: whole bodies, standing, walking or
//! sitting, of the same [`Person`]s as the avatars.
//!
//! A place says each step who is where and how ([`Folk`]); the crowd keeps an actor per
//! `id`, steps it with the scene and draws it when the place asks.

use std::borrow::Cow;

use super::actor::Actor;
use super::canvas::{Canvas, flat, paint};
use super::cast::Person;
use super::figure::{self, Spot};
use super::look::Mat;
use super::space::Camera;
use super::{Mood, Motion, Mouth, Viseme};

// Head units: the eyes and the soles of a standing figure below its canvas' top, at 1.
const EYE_LINE: f64 = 192.0 * 0.3;
const FOOT_LINE: f64 = 752.0 * 0.3;
const MIDDLE: f64 = 60.0;
// Below the figures that get the rim light.
const OWNER: u8 = 2;
/// A seat this low or lower is the floor, with a cushion of legs.
const FLOOR_SEAT: f64 = 60.0;
const STEP_S: f64 = 1.0 / 60.0;
// The longest a figure catches up after not being there.
const LONGEST_GAP: f64 = 0.1;
// The wind reaches people at the back less.
const WIND_SHARE: f64 = 0.6;
// Since when a delighted face has been delighted.
const DELIGHT_AGE: f64 = 1.0;
// Who takes the speaker's part in the background.
const STAND_IN_MAN: &str = "tanaka-sensei";
const STAND_IN_WOMAN: &str = "nakamura-aki";

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Stance {
    #[default]
    Standing,
    /// The seat's height: 26 a chair, 6 behind a high desk, 60 or more the floor.
    Sitting(f64),
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Facing {
    #[default]
    Front,
    /// Seen from behind.
    Away,
}

/// What covers the legs of somebody standing.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Skirt {
    /// Trousers.
    #[default]
    None,
    /// A skirt in the shirt's colour.
    Shirt,
    Of(Mat),
}

/// Where an arm is, in front of the body or behind it.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Layer {
    #[default]
    Behind,
    Front,
}

/// An arm as `[elbow x, elbow y, hand x, hand y]` in head units around x = 0 and the
/// shoulders at y = 346; `None` hangs down.
#[derive(Clone, Copy, Default)]
pub(super) struct Arm {
    pub(super) pose: Option<[f64; 4]>,
    pub(super) layer: Layer,
}

impl Arm {
    pub(super) fn front(pose: [f64; 4]) -> Self {
        Self {
            pose: Some(pose),
            layer: Layer::Front,
        }
    }

    pub(super) fn behind(pose: [f64; 4]) -> Self {
        Self {
            pose: Some(pose),
            layer: Layer::Behind,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Talk {
    #[default]
    Silent,
    /// Murmurs with pauses.
    Chatting,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Joy {
    #[default]
    Calm,
    Delighted,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Lids {
    #[default]
    Blinking,
    Shut,
}

/// One person of the background at this moment. Start with [`Folk::new`]:
/// `Folk { stance: Stance::Sitting(26.0), ..Folk::new("reader", "endo", [124.0, 0.8]) }`.
pub(super) struct Folk {
    /// Tells the people of a place apart; one actor lives per id.
    pub(super) id: Cow<'static, str>,
    /// An id of the cast.
    pub(super) who: &'static str,
    /// `[x, z]` of the feet on the floor.
    pub(super) at: [f64; 2],
    /// Size against a grown-up.
    pub(super) tall: f64,
    /// An eye height of its own instead of the camera's, on the back wall.
    pub(super) eyes: Option<f64>,
    /// How far above the floor, on the back wall.
    pub(super) up: f64,
    /// `[x, y, scale]` on the stage instead of a place on the floor.
    pub(super) screen: Option<[f64; 3]>,
    pub(super) stance: Stance,
    pub(super) facing: Facing,
    /// How far apart the feet are in a step, -1..1.
    pub(super) stride: f64,
    pub(super) skirt: Skirt,
    /// Navy if `None`.
    pub(super) trousers: Option<Mat>,
    /// The shirt's colour if `None`.
    pub(super) sleeve: Option<Mat>,
    /// Left, right as seen.
    pub(super) arms: [Arm; 2],
    pub(super) mood: Mood,
    pub(super) talk: Talk,
    /// Where the eyes go, -1..1 to the right and down.
    pub(super) look: [f64; 2],
    /// Holds the head turned or tilted.
    pub(super) yaw: Option<f64>,
    pub(super) roll: Option<f64>,
    pub(super) joy: Joy,
    pub(super) lids: Lids,
}

impl Folk {
    pub(super) fn new(id: impl Into<Cow<'static, str>>, who: &'static str, at: [f64; 2]) -> Self {
        Self {
            id: id.into(),
            who,
            at,
            tall: 1.0,
            eyes: None,
            up: 0.0,
            screen: None,
            stance: Stance::Standing,
            facing: Facing::Front,
            stride: 0.0,
            skirt: Skirt::None,
            trousers: None,
            sleeve: None,
            arms: [Arm::default(); 2],
            mood: Mood::Neutral,
            talk: Talk::Silent,
            look: [0.0, 0.0],
            yaw: None,
            roll: None,
            joy: Joy::Calm,
            lids: Lids::Blinking,
        }
    }

    // Murmured syllables, out of step with the others.
    fn mouth(&self, t: f64) -> Mouth {
        if self.talk == Talk::Silent {
            return Mouth::default();
        }
        Viseme::murmur(t + self.id.len() as f64)
    }

    fn seed(&self) -> u64 {
        let first = self.id.bytes().next().unwrap_or(0);
        3 + self.id.len() as u64 * 7 + u64::from(first)
    }
}

/// Where somebody was drawn: the feet on the stage and the figure's scale.
#[derive(Clone, Copy)]
pub(super) struct Placed {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) k: f64,
}

struct Member {
    id: Cow<'static, str>,
    actor: Actor,
    // The scene time it was last stepped to.
    at: f64,
}

pub(super) struct Crowd {
    camera: &'static Camera,
    members: Vec<Member>,
    now: Vec<Folk>,
    t: f64,
    // The person in front, and who stands behind them in their place.
    speaker: &'static str,
    stand_in: &'static str,
}

impl Crowd {
    pub(super) fn new(camera: &'static Camera, speaker: &Person) -> Self {
        Self {
            camera,
            members: Vec::new(),
            now: Vec::new(),
            t: 0.0,
            speaker: speaker.id,
            stand_in: if speaker.face.man {
                STAND_IN_MAN
            } else {
                STAND_IN_WOMAN
            },
        }
    }

    // Everybody who has had a part.
    #[cfg(test)]
    pub(super) fn cast(&self) -> Vec<&'static str> {
        self.members.iter().map(|m| m.actor.person.id).collect()
    }

    /// Takes who is there at scene time `t` and lets them live up to it.
    pub(super) fn gather(&mut self, mut people: Vec<Folk>, t: f64, wind: f64) {
        // Nobody is there twice: a place may have cast the person in front.
        for folk in people.iter_mut().filter(|f| f.who == self.speaker) {
            folk.who = self.stand_in;
        }

        for folk in &people {
            let Some(member) = self.member(folk, t) else {
                continue;
            };
            live(&mut member.actor, folk, t - member.at, t, wind);
            member.at = t;
        }
        self.now = people;
        self.t = t;
    }

    // The actor of an id, new on the first visit.
    fn member(&mut self, folk: &Folk, t: f64) -> Option<&mut Member> {
        if let Some(i) = self.members.iter().position(|m| m.id == folk.id) {
            return Some(&mut self.members[i]);
        }

        let person = Person::find(folk.who);
        debug_assert!(person.is_some(), "nobody called {}", folk.who);
        self.members.push(Member {
            id: folk.id.clone(),
            actor: Actor::new(person?, folk.seed()),
            at: t,
        });
        self.members.last_mut()
    }

    /// Draws the person `id` if the place has it there now.
    pub(super) fn draw(&self, c: &mut Canvas, id: &str) -> Option<Placed> {
        let folk = self.now.iter().find(|f| f.id == id)?;
        self.paint(c, folk)
    }

    /// Draws one of them.
    pub(super) fn paint(&self, c: &mut Canvas, folk: &Folk) -> Option<Placed> {
        let member = self.members.iter().find(|m| m.id == folk.id)?;
        let placed = self.place(folk);
        let Placed { x, y, k } = placed;
        let seat = match folk.stance {
            Stance::Standing => 0.0,
            Stance::Sitting(low) => low * 0.92 * k,
        };
        let spot = Spot {
            x: x - MIDDLE * k,
            y: y - FOOT_LINE * k + seat,
            scale: k,
            owner: OWNER,
        };
        figure::draw_whole(c, &member.actor, spot, self.t, folk);
        if matches!(folk.stance, Stance::Sitting(low) if low >= FLOOR_SEAT) {
            cushion(c, &member.actor, folk, placed);
        }
        Some(placed)
    }

    fn place(&self, folk: &Folk) -> Placed {
        if let Some([x, y, k]) = folk.screen {
            return Placed {
                x,
                y: y - folk.up,
                k,
            };
        }

        let [across, z] = folk.at;
        let camera = self.camera;
        let depth = camera.depth(across, z);
        let (x, y) = camera.project([across, camera.floor(), z]);
        let eyes = folk.eyes.unwrap_or(camera.eye_height());
        Placed {
            x,
            y: y - folk.up / depth,
            k: eyes / depth / (FOOT_LINE - EYE_LINE) * folk.tall,
        }
    }
}

// Steps an actor `gap` seconds and holds what the place asks of it.
fn live(actor: &mut Actor, folk: &Folk, gap: f64, t: f64, wind: f64) {
    let mut left = gap.clamp(0.0, LONGEST_GAP);
    let cue = (folk.mood, folk.mouth(t), Motion::On);
    let [x, y] = folk.look;
    while left > 0.0 {
        actor.step(left.min(STEP_S), wind * WIND_SHARE, cue, Some((x, y)));
        left -= STEP_S;
    }

    if let Some(yaw) = folk.yaw {
        actor.rig.yaw = yaw;
    }
    if let Some(roll) = folk.roll {
        actor.rig.roll = roll;
    }
    if folk.lids == Lids::Shut {
        actor.rig.lid = 0.0;
    }
    actor.delight((folk.joy == Joy::Delighted).then_some(t - DELIGHT_AGE));
}

// The crossed legs of somebody on the floor.
fn cushion(c: &mut Canvas, actor: &Actor, folk: &Folk, Placed { x, y, k }: Placed) {
    let q = 0.3 * k;
    let cloth = folk.trousers.unwrap_or(Mat::Own(actor.person.shirt));
    let light = |u: f64, v: f64| {
        0.56 - (v - y + 20.0 * q) / (34.0 * q) * 0.1 - (u - x).abs() / (112.0 * q) * 0.08
    };
    let round = [x, y - 20.0 * q, 112.0 * q, 34.0 * q];
    c.oval(round, paint(cloth, light).on(5), &flat);
    let crease = [x - 6.0 * q, y - 40.0 * q, x, y - 4.0 * q];
    c.stroke(&crease, 0.5, paint(cloth, 0.34).on(5), &flat);
}
