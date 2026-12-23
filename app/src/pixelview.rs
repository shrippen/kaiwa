//! The pixel pictures as QML items (/LF118/, /LF119/): `PixelStage`, a place with its person,
//! and `PixelHead`, a person alone. No timer here: QML drives the frames.
//!
//! ```text
//!   QML properties -> Cue -> engine (pixel/) -> RGBA -> PixelItem (pixelitem.h) paints
//! ```

use core::pin::Pin;

use chrono::Timelike;
use cxx_qt::{CxxQtType, Initialize};
use cxx_qt_lib::{QByteArray, QRectF, QString, QVector4D};

use crate::pixel::{
    Clock, Cue, Mood, Motion, Mouth, PORTRAIT, PlaceId, STAGE_H, STAGE_W, Stage, TimeOfDay,
    portrait,
};

const MS_PER_S: f64 = 1000.0;
// Heads have no place to take the light from.
const HEAD_TIME: TimeOfDay = TimeOfDay::Day;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;
        include!("cxx-qt-lib/qvector4d.h");
        type QVector4D = cxx_qt_lib::QVector4D;
        include!("kaiwa-app/src/pixelitem.h");
        type PixelItem;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = PixelItem]
        #[qml_element]
        /// A scenario's place, e.g. "konbini".
        #[qproperty(QString, place)]
        /// The person's id in the cast; "" is whoever works at the place.
        #[qproperty(QString, who)]
        /// "neutral", "happy" or "thinking".
        #[qproperty(QString, mood)]
        /// The mouth of the voice now, each 0..1: (amp, open, wide, round).
        #[qproperty(QVector4D, mouth)]
        #[qproperty(bool, moving)]
        /// Whether there is a picture of this place and person.
        #[qproperty(bool, known)]
        /// The place without a person in front.
        #[qproperty(bool, vacant)]
        type PixelStage = super::PixelStageRust;

        /// Lets `ms` pass and draws the next frame; nothing without `moving`.
        #[qinvokable]
        fn advance(self: Pin<&mut PixelStage>, ms: f64);

        /// Touches what is at (x, y) of the item: its id, or "".
        #[qinvokable]
        fn poke(self: Pin<&mut PixelStage>, x: f64, y: f64) -> QString;

        /// Touches the place's next surprise, for the keyboard: its id, or "".
        #[qinvokable]
        #[cxx_name = "pokeNext"]
        fn poke_next(self: Pin<&mut PixelStage>) -> QString;

        #[qobject]
        #[base = PixelItem]
        #[qml_element]
        #[qproperty(QString, who)]
        #[qproperty(QString, mood)]
        #[qproperty(QVector4D, mouth)]
        #[qproperty(bool, moving)]
        type PixelHead = super::PixelHeadRust;

        #[inherit]
        fn width(self: &PixelStage) -> f64;

        #[inherit]
        #[cxx_name = "setPicture"]
        fn set_picture(self: Pin<&mut PixelStage>, rgba: &QByteArray, width: i32, height: i32);

        #[cxx_override]
        #[cxx_name = "sourceRect"]
        fn source_rect(self: &PixelStage, width: f64, height: f64) -> QRectF;

        #[inherit]
        #[cxx_name = "setPicture"]
        fn set_picture(self: Pin<&mut PixelHead>, rgba: &QByteArray, width: i32, height: i32);

        #[cxx_override]
        #[cxx_name = "sourceRect"]
        fn source_rect(self: &PixelHead, width: f64, height: f64) -> QRectF;
    }

    impl cxx_qt::Initialize for PixelStage {}
    impl cxx_qt::Initialize for PixelHead {}
}

#[derive(Default)]
pub struct PixelStageRust {
    place: QString,
    who: QString,
    mood: QString,
    mouth: QVector4D,
    moving: bool,
    known: bool,
    vacant: bool,
    stage: Option<Stage>,
    // Which surprise the keyboard touches next.
    turn: usize,
}

#[derive(Default)]
pub struct PixelHeadRust {
    who: QString,
    mood: QString,
    mouth: QVector4D,
    moving: bool,
}

fn mood_of(name: &QString) -> Mood {
    match name.to_string().as_str() {
        "happy" => Mood::Happy,
        "thinking" => Mood::Thinking,
        _ => Mood::Neutral,
    }
}

fn cue(mood: &QString, mouth: &QVector4D, moving: bool) -> Cue {
    Cue {
        mood: mood_of(mood),
        mouth: Mouth {
            amp: f64::from(mouth.x()),
            open: f64::from(mouth.y()),
            wide: f64::from(mouth.z()),
            round: f64::from(mouth.w()),
        },
        motion: if moving { Motion::On } else { Motion::Off },
    }
}

/// The time the clocks of a place show.
fn now() -> Clock {
    let time = chrono::Local::now();
    Clock {
        hour: time.hour() as u8,
        minute: time.minute() as u8,
        second: time.second() as u8,
    }
}

/// Touches the next surprise in the order of the place's list, then over again.
fn poke_in_turn(stage: &mut Stage, turn: &mut usize) -> Option<&'static str> {
    let secrets = stage.secrets();
    let id = secrets.iter().cycle().nth(*turn)?.id;
    *turn = (*turn + 1) % secrets.len();
    stage.poke(id);
    Some(id)
}

/// A position in the item as one in stage dots; the item is 2:1 like the stage.
fn dot_at(x: f64, y: f64, width: f64) -> (f64, f64) {
    let scale = width / f64::from(STAGE_W);
    (x / scale, y / scale)
}

impl Initialize for qobject::PixelStage {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().on_place_changed(|s| s.rebuild()).release();
        self.as_mut().on_who_changed(|s| s.rebuild()).release();
        self.as_mut().on_vacant_changed(|s| s.rebuild()).release();
        // While moving, the next frame shows the mood and the mouth.
        self.as_mut().on_mood_changed(|s| s.settle()).release();
        self.on_moving_changed(|s| s.render(0.0)).release();
    }
}

impl qobject::PixelStage {
    fn rebuild(mut self: Pin<&mut Self>) {
        let who = self.who().to_string();
        let stage = PlaceId::from_name(&self.place().to_string()).and_then(|place| {
            let who = Some(who.as_str()).filter(|w| !w.is_empty());
            let mut stage = Stage::new(place, who, place.time())?;
            if *self.vacant() {
                stage.vacate();
            }
            Some(stage)
        });
        let known = stage.is_some();
        self.as_mut().rust_mut().stage = stage;
        self.as_mut().rust_mut().turn = 0;
        self.as_mut().set_known(known);
        self.render(0.0);
    }

    // A still picture follows a change at once.
    fn settle(self: Pin<&mut Self>) {
        if *self.moving() {
            return;
        }
        self.render(0.0);
    }

    fn render(mut self: Pin<&mut Self>, dt: f64) {
        let cue = cue(self.mood(), self.mouth(), *self.moving());
        let mut rust = self.as_mut().rust_mut();
        let Some(stage) = rust.stage.as_mut() else {
            return;
        };
        stage.step(dt, cue);
        let rgba = QByteArray::from(stage.draw(now()));
        self.set_picture(&rgba, STAGE_W, STAGE_H);
    }

    fn advance(self: Pin<&mut Self>, ms: f64) {
        if !*self.moving() {
            return;
        }
        self.render(ms / MS_PER_S);
    }

    fn poke(mut self: Pin<&mut Self>, x: f64, y: f64) -> QString {
        let (x, y) = dot_at(x, y, self.width());
        let mut rust = self.as_mut().rust_mut();
        let Some(stage) = rust.stage.as_mut() else {
            return QString::default();
        };
        let Some(id) = stage.hit(x, y) else {
            return QString::default();
        };
        stage.poke(id);
        self.settle();
        QString::from(id)
    }

    fn poke_next(mut self: Pin<&mut Self>) -> QString {
        let mut rust = self.as_mut().rust_mut();
        let PixelStageRust { stage, turn, .. } = &mut *rust;
        let Some(id) = stage.as_mut().and_then(|s| poke_in_turn(s, turn)) else {
            return QString::default();
        };
        self.settle();
        QString::from(id)
    }

    fn source_rect(&self, _width: f64, _height: f64) -> QRectF {
        QRectF::new(0.0, 0.0, f64::from(STAGE_W), f64::from(STAGE_H))
    }
}

impl Initialize for qobject::PixelHead {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().on_who_changed(|h| h.render()).release();
        self.as_mut().on_mood_changed(|h| h.render()).release();
        self.as_mut().on_moving_changed(|h| h.render()).release();
        // A still head keeps its mouth.
        self.on_mouth_changed(|h| {
            if *h.moving() {
                h.render();
            }
        })
        .release();
    }
}

impl qobject::PixelHead {
    fn render(self: Pin<&mut Self>) {
        let cue = cue(self.mood(), self.mouth(), *self.moving());
        let Some(rgba) = portrait(&self.who().to_string(), HEAD_TIME, cue) else {
            self.set_picture(&QByteArray::default(), 0, 0);
            return;
        };
        self.set_picture(&QByteArray::from(rgba.as_slice()), PORTRAIT, PORTRAIT);
    }

    fn source_rect(&self, _width: f64, _height: f64) -> QRectF {
        let side = f64::from(PORTRAIT);
        QRectF::new(0.0, 0.0, side, side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_becomes_dots() {
        assert_eq!(dot_at(0.0, 0.0, 480.0), (0.0, 0.0));
        assert_eq!(dot_at(100.0, 40.0, 480.0), (50.0, 20.0));
    }

    // /LL200/: the keyboard reaches every surprise.
    #[test]
    fn pokes_go_through_all_secrets_in_turn() {
        let place = PlaceId::Konbini;
        let mut stage = Stage::new(place, None, place.time()).expect("the host");
        let all: Vec<_> = stage.secrets().iter().map(|s| s.id).collect();
        let mut turn = 0;
        let poked: Vec<_> = (0..=all.len())
            .filter_map(|_| poke_in_turn(&mut stage, &mut turn))
            .collect();
        assert_eq!(poked[..all.len()], all[..]);
        assert_eq!(poked[all.len()], all[0]);
    }

    // Every scenario of the content, with its file's path.
    fn scenarios() -> Vec<(std::path::PathBuf, serde_json::Value)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/scenarios");
        let all: Vec<_> = std::fs::read_dir(dir)
            .expect("the scenarios")
            .map(|entry| entry.expect("an entry").path())
            .filter(|path| path.extension().is_some_and(|e| e == "json"))
            .map(|path| {
                let text = std::fs::read_to_string(&path).expect("a scenario");
                let scenario = serde_json::from_str(&text).expect("JSON");
                (path, scenario)
            })
            .collect();
        assert!(!all.is_empty());
        all
    }

    // /LF118/: every scenario's face has a picture.
    #[test]
    fn every_scenario_face_is_drawn() {
        for (path, scenario) in scenarios() {
            let face = scenario["face"].as_str().unwrap_or_default();
            let drawn = portrait(face, HEAD_TIME, Cue::default());
            assert!(drawn.is_some(), "{}: no character {face}", path.display());
        }
    }

    // /LF119/: every scenario names a place that is drawn.
    #[test]
    fn every_scenario_place_is_drawn() {
        for (path, scenario) in scenarios() {
            let place = scenario["place"].as_str().unwrap_or_default();
            let drawn = PlaceId::from_name(place);
            assert!(drawn.is_some(), "{}: no place {place}", path.display());
        }
    }
}
