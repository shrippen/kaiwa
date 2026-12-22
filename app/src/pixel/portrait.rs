//! A person alone against the sky, for the small heads next to messages.

use super::actor::Actor;
use super::canvas::{Canvas, FIGURE, paint};
use super::cast::Person;
use super::figure::{self, Spot};
use super::look::{Light, Mat};
use super::{Cue, PORTRAIT, STAGE_H, TimeOfDay};

const SEED: u64 = 7;
// Long enough for a face to settle into its mood.
const SETTLE_STEPS: u32 = 40;
const STEP_S: f64 = 1.0 / 60.0;
// The head, larger than on a stage.
const SPOT: Spot = Spot {
    x: -32.0,
    y: -14.0,
    scale: 1.3,
    owner: FIGURE,
};
// The time the glasses' reflection is taken at.
const GLINT_T: f64 = 2.0;

/// RGBA, [`PORTRAIT`] x [`PORTRAIT`]; `None` for an unknown id. The gaze of `cue` is
/// not used.
pub(crate) fn portrait(who: &str, time: TimeOfDay, cue: Cue) -> Option<Vec<u8>> {
    let mut actor = Actor::new(Person::find(who)?, SEED);
    for _ in 0..SETTLE_STEPS {
        actor.step(STEP_S, 0.0, (cue.mood, cue.mouth, cue.motion), None);
    }
    // Never caught mid-blink.
    actor.rig.lid = 1.0;

    // The picture is the top of a canvas as high as the stage.
    let mut c = Canvas::new(PORTRAIT, STAGE_H, Light::of(time));
    let height = f64::from(STAGE_H);
    let sky = [0.0, 0.0, f64::from(PORTRAIT), height];
    c.rect(sky, paint(Mat::Sky, |_, y| y / height));
    figure::draw(&mut c, &actor, SPOT, GLINT_T);

    let mut rgba = vec![0; (PORTRAIT * STAGE_H * 4) as usize];
    c.finish(&mut rgba);
    rgba.truncate((PORTRAIT * PORTRAIT * 4) as usize);
    Some(rgba)
}
