import QtQuick
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import "faces"
import "faces/cast.js" as Cast
import "faces/rig.js" as Rig
import "lang.js" as Lang

// One character's face (/LF118/, D-5), drawn in one of two looks (faces/). `face` and `mood`
// come from the backend (the scenario's face, the mood of the line); without a face nothing
// is drawn. The image reads as "name, mood" unless `named` is off, where the name stands
// beside it already.
//
// A still face is drawn once. A `live` one moves: it blinks every few seconds and follows mood
// and voice; between those no timer runs but the one for the next blink. Hidden, in an
// inactive window or with motion off it does not move, only mouth and mood change at once.
Item {
    id: root

    /** The character's id in faces/cast.js, e.g. "tanaka-sensei"; "" draws nothing. */
    property string face: ""
    /** "neutral", "happy" or "thinking". */
    property string mood: "neutral"
    /** "pixel" or "neon". */
    property string look: "pixel"
    property bool speaking: false
    /** The mouth of the voice now, each 0..1: { amp, open, wide, round }. */
    property var mouth: silent
    property bool live: false
    /** The character's name, for the accessible name. */
    property string label: ""
    property string lang: "de"
    /** False where the name and mood are read beside the image. */
    property bool named: true
    property bool windowActive: Window.active

    function t(de, en) { return Lang.pick(lang, de, en) }
    readonly property string moodText: mood === "happy" ? t("freut sich", "happy")
        : mood === "thinking" ? t("denkt nach", "thinking") : "neutral"

    readonly property var silent: ({ amp: 0, open: 0, wide: 0.5, round: 0 })
    readonly property var character: Cast.character(face)
    /** The voice moves the mouth, or is about to. */
    readonly property bool voiced: speaking || mouth.amp > 0 || mouth.open > 0
    // Not `KanteStyle.animate`: a living face moves in the System style too.
    readonly property bool moves: KanteStyle.motion && Kirigami.Units.longDuration > 0
    readonly property bool animating: live && visible && moves && windowActive && character !== null
    /** Frames are drawn (`ticking`), or the next blink is awaited (`waiting`). */
    readonly property alias ticking: frames.running
    readonly property alias waiting: nextBlink.running

    // How long a change keeps the frames running (ms), and the pause between blinks.
    readonly property int settleTime: 1000
    readonly property int blinkPauseMin: 2000
    readonly property int blinkPauseMax: 7000

    property var rig: null
    property bool awake: false
    property double awakeUntil: 0
    property double lastFrame: 0

    /** Every id the cast has. */
    function castIds() { return Cast.ids() }
    // Asked from change handlers, so it reads `mouth` itself, not `voiced`, which may lag.
    function voice() { return mouth.amp > 0 || mouth.open > 0 ? mouth : silent }
    function repaint() {
        if (looks.item) {
            looks.item.refresh()
        }
    }
    // Something changed: move there, or be there at once where nothing may move.
    function show() {
        if (!rig) {
            return
        }
        if (animating) {
            wake(settleTime)
            return
        }
        awake = false
        rig.pose(voice(), mood)
        repaint()
    }
    function wake(time) {
        awakeUntil = Math.max(awakeUntil, Date.now() + time)
        if (!awake) {
            lastFrame = Date.now()
            awake = true
        }
    }
    function frame() {
        const now = Date.now()
        rig.step((now - lastFrame) / 1000, voice(), mood)
        lastFrame = now
        repaint()
        awake = voiced || rig.blinking || now < awakeUntil
    }
    function reset() {
        rig = character ? Rig.create(character.index) : null
        show()
    }
    function blinkPause() { return blinkPauseMin + Math.random() * (blinkPauseMax - blinkPauseMin) }

    onCharacterChanged: reset()
    onMoodChanged: show()
    onMouthChanged: show()
    onSpeakingChanged: show()
    onAnimatingChanged: show()
    Component.onCompleted: reset()

    implicitWidth: KanteStyle.unit(48)
    implicitHeight: implicitWidth
    visible: face.length > 0

    Accessible.role: Accessible.Graphic
    Accessible.name: label.length > 0 ? label + ", " + moodText : moodText
    Accessible.ignored: !named || face.length === 0

    Loader {
        id: looks
        anchors.fill: parent
        sourceComponent: root.look === "neon" ? neonLook : pixelLook
        onLoaded: root.repaint()
    }
    Component {
        id: neonLook
        NeonCanvas { rig: root.rig; character: root.character }
    }
    Component {
        id: pixelLook
        PixelCanvas { rig: root.rig; character: root.character }
    }

    Timer {
        id: frames
        // About 25 frames a second.
        interval: 40
        repeat: true
        running: root.animating && root.awake
        onTriggered: root.frame()
    }
    Timer {
        id: nextBlink
        interval: root.blinkPause()
        repeat: true
        running: root.animating
        onTriggered: {
            interval = root.blinkPause()
            root.rig.blink()
            root.wake(0)
        }
    }
}
