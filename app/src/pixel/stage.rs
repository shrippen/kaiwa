//! A place with its person, ready to be stepped and drawn.

use super::actor::Actor;
use super::canvas::{Canvas, FIGURE, Layers, paint};
use super::cast::Person;
use super::crowd::Crowd;
use super::director::Voice;
use super::figure::{self, Spot};
use super::look::{Light, Mat};
use super::places::Place;
use super::scene::Scene;
use super::{Clock, Cue, Motion, PlaceId, Reveal, STAGE_H, STAGE_W, Secret, TimeOfDay};

const SEED: u64 = 7;
// The person of the place, in the foreground.
const FRONT_SPOT: Spot = Spot {
    x: 0.0,
    y: 0.0,
    scale: 1.0,
    owner: FIGURE,
};
// Corner marks of revealed secrets: their length and owner.
const MARK: f64 = 5.0;
const MARK_OWNER: u8 = 40;

pub(crate) struct Stage {
    place: &'static Place,
    canvas: Canvas,
    // The still part of the place, painted once.
    still: Layers,
    actor: Actor,
    crowd: Crowd,
    scene: Scene,
    reveal: Reveal,
    rgba: Vec<u8>,
}

impl Stage {
    /// `who` overrides the person who works at the place; `None` for an unknown id or a
    /// place that is not drawn yet.
    pub(crate) fn new(place: PlaceId, who: Option<&str>, time: TimeOfDay) -> Option<Self> {
        let place = place.get()?;
        let person = Person::find(who.unwrap_or(place.host))?;
        let mut canvas = Canvas::new(STAGE_W, STAGE_H, Light::of(time));
        let mut scene = Scene::default();
        scene.sheets = (place.still)(&mut canvas);
        let still = canvas.save();
        let mut crowd = Crowd::new(&place.camera);
        crowd.gather((place.people)(&scene), scene.t, scene.wind);
        Some(Self {
            place,
            canvas,
            still,
            actor: Actor::new(person, SEED),
            crowd,
            scene,
            reveal: Reveal::Off,
            rgba: vec![0; (STAGE_W * STAGE_H * 4) as usize],
        })
    }

    /// Lets `dt` seconds pass. Without motion only mood, mouth and gaze take effect.
    pub(crate) fn step(&mut self, dt: f64, cue: Cue) {
        // Where on the stage the face and the shop's cat are, for turning towards a pointer.
        const FACE: (f64, f64) = (60.0, 46.0);
        const CAT_X: f64 = 147.0;
        let head = cue.gaze.map(|(x, y)| {
            (
                ((x - FACE.0) / 70.0).clamp(-1.0, 1.0),
                ((y - FACE.1) / 50.0).clamp(-1.0, 1.0),
            )
        });
        self.scene.gaze_x = cue
            .gaze
            .map_or(0.0, |(x, _)| ((x - CAT_X) / 60.0).clamp(-1.0, 1.0));

        let moving = cue.motion == Motion::On;
        if moving {
            self.scene.t += dt;
        }
        self.scene.wind = if moving {
            (self.place.wind)(&self.scene)
        } else {
            0.0
        };
        let pose = (cue.mood, cue.mouth, cue.motion);
        self.actor.step(dt, self.scene.wind, pose, head);
        self.scene.hop = self.actor.hop.x;
        if moving {
            let voice = if cue.mouth.amp > 0.0 {
                Voice::Speaking
            } else {
                Voice::Quiet
            };
            let t = self.scene.t;
            self.scene.director.step(self.place.events, t, dt, voice);
            self.scene.swing(dt);
            (self.place.tick)(&mut self.scene, dt);
        }
        let people = (self.place.people)(&self.scene);
        self.crowd.gather(people, self.scene.t, self.scene.wind);
    }

    /// The picture at this moment, RGBA, [`STAGE_W`] x [`STAGE_H`]. `clock` is what the
    /// place's clocks show.
    pub(crate) fn draw(&mut self, clock: Clock) -> &[u8] {
        self.scene.clock = clock;
        let c = &mut self.canvas;
        c.restore(&self.still);
        (self.place.live)(c, &self.scene, &self.crowd);
        figure::draw(c, &self.actor, FRONT_SPOT, self.actor.rig.t);
        if let Some(over) = self.place.over {
            over(c, &self.scene);
        }
        c.bubbles();
        if self.reveal == Reveal::On {
            marks(c, self.place.secrets, self.scene.t);
        }
        c.finish(&mut self.rgba);
        &self.rgba
    }

    pub(crate) fn secrets(&self) -> &'static [Secret] {
        self.place.secrets
    }

    /// Sets off what is hidden under an id of [`Stage::secrets`].
    pub(crate) fn poke(&mut self, id: &str) {
        let Some(secret) = self.place.secrets.iter().find(|s| s.id == id) else {
            return;
        };
        self.scene.poke(secret.id);
        if secret.id == "who" {
            self.actor.poke();
        }
    }

    /// The secret at a position in stage dots. Things win over the person behind them.
    pub(crate) fn hit(&self, x: f64, y: f64) -> Option<&'static str> {
        let under = |s: &&Secret| {
            let [left, top, w, h] = s.area;
            x >= left && y >= top && x <= left + w && y <= top + h
        };
        let secrets = self.place.secrets;
        secrets
            .iter()
            .filter(|s| s.id != "who")
            .find(under)
            .or_else(|| secrets.iter().filter(|s| s.id == "who").find(under))
            .map(|s| s.id)
    }

    pub(crate) fn set_reveal(&mut self, reveal: Reveal) {
        self.reveal = reveal;
    }
}

// Blinking corners around every secret.
fn marks(c: &mut Canvas, secrets: &[Secret], t: f64) {
    let lit = (t * 3.0).floor() % 2.0 != 0.0;
    let mat = if lit { Mat::Paper } else { Mat::Ink };
    for secret in secrets {
        let [x, y, w, h] = secret.area;
        let (right, bottom) = (x + w - 1.0, y + h - 1.0);
        for bar in [
            [x, y, MARK, 1.0],
            [x, y, 1.0, MARK],
            [x + w - MARK, y, MARK, 1.0],
            [right, y, 1.0, MARK],
            [x, bottom, MARK, 1.0],
            [x, y + h - MARK, 1.0, MARK],
            [x + w - MARK, bottom, MARK, 1.0],
            [right, y + h - MARK, 1.0, MARK],
        ] {
            c.rect(bar, paint(mat, 1.0).on(MARK_OWNER));
        }
    }
}
