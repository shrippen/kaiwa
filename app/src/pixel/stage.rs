//! A place with its person, ready to be stepped and drawn.

use super::actor::Actor;
use super::canvas::{Canvas, FIGURE, Layers};
use super::cast::Person;
use super::crowd::Crowd;
use super::director::Voice;
use super::figure::{self, Spot};
use super::look::Light;
use super::places::Place;
use super::scene::Scene;
use super::{Clock, Cue, Motion, PlaceId, STAGE_H, STAGE_W, Secret, TimeOfDay};

const SEED: u64 = 7;
// The person of the place, in the foreground.
const FRONT_SPOT: Spot = Spot {
    x: 0.0,
    y: 0.0,
    scale: 1.0,
    owner: FIGURE,
};

pub(crate) struct Stage {
    place: &'static Place,
    canvas: Canvas,
    // The still part of the place, painted once.
    still: Layers,
    actor: Actor,
    // Set by [`Stage::vacate`]: the place without its person.
    vacant: bool,
    crowd: Crowd,
    scene: Scene,
    rgba: Vec<u8>,
}

impl Stage {
    /// `who` overrides the person who works at the place; `None` for an unknown id.
    pub(crate) fn new(place: PlaceId, who: Option<&str>, time: TimeOfDay) -> Option<Self> {
        let place = place.get();
        let person = Person::find(who.unwrap_or(place.host))?;
        let mut canvas = Canvas::new(STAGE_W, STAGE_H, Light::of(time));
        let mut scene = Scene::default();
        scene.sheets = (place.still)(&mut canvas);
        let still = canvas.save();
        let mut crowd = Crowd::new(&place.camera, &person);
        crowd.gather((place.people)(&scene), scene.t, scene.wind);
        Some(Self {
            place,
            canvas,
            still,
            actor: Actor::new(person, SEED),
            vacant: false,
            crowd,
            scene,
            rgba: vec![0; (STAGE_W * STAGE_H * 4) as usize],
        })
    }

    /// Lets `dt` seconds pass. Without motion only mood and mouth take effect,
    /// and a surprise ends at once: it could not run its course.
    pub(crate) fn step(&mut self, dt: f64, cue: Cue) {
        let moving = cue.motion == Motion::On;
        if moving {
            self.scene.t += dt;
        } else {
            self.scene.calm();
            self.actor.calm();
        }
        self.scene.wind = if moving {
            (self.place.wind)(&self.scene)
        } else {
            0.0
        };
        let pose = (cue.mood, cue.mouth, cue.motion);
        self.actor.step(dt, self.scene.wind, pose, None);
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
        if !self.vacant {
            figure::draw(c, &self.actor, FRONT_SPOT, self.actor.rig.t);
        }
        if let Some(over) = self.place.over {
            over(c, &self.scene);
        }
        c.bubbles();
        c.finish(&mut self.rgba);
        &self.rgba
    }

    /// Leaves the person out of the picture, for a house of the path (/LF119/).
    pub(crate) fn vacate(&mut self) {
        self.vacant = true;
    }

    // Who has been behind the person so far.
    #[cfg(test)]
    pub(super) fn background(&self) -> Vec<&'static str> {
        self.crowd.cast()
    }

    // The large event running now.
    #[cfg(test)]
    pub(super) fn event(&self) -> Option<&'static str> {
        let running = |e: &&super::director::Event| self.scene.event(e.name) >= 0.0;
        self.place.events.iter().find(running).map(|e| e.name)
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
}
