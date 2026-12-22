import QtQuick
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// One character's face (/LF118/, D-5), a pixel portrait drawn in Rust (PixelHead). `face` and
// `mood` come from the backend (the scenario's face, the mood of the line); without a face
// nothing is drawn. Screen readers skip the image: its users read name and `moodText` beside it.
//
// A `live` face follows the voice with its mouth. Hidden, in an inactive window or with motion
// off it does not move: the mouth rests, a mood changes at once.
Item {
    id: root

    /** The character's id in the cast, e.g. "tanaka-sensei"; "" draws nothing. */
    property string face: ""
    /** "neutral", "happy" or "thinking". */
    property string mood: "neutral"
    property bool speaking: false
    /** The mouth of the voice now, each 0..1: { amp, open, wide, round }. */
    property var mouth: silent
    property bool live: false
    property string lang: "de"
    property bool windowActive: Window.active

    function t(de, en) { return Lang.pick(lang, de, en) }
    readonly property string moodText: mood === "happy" ? t("freut sich", "happy")
        : mood === "thinking" ? t("denkt nach", "thinking") : "neutral"

    readonly property var silent: ({ amp: 0, open: 0, wide: 0.5, round: 0 })
    // Not `KanteStyle.animate`: a living face moves in the System style too.
    readonly property bool moves: KanteStyle.motion && Kirigami.Units.longDuration > 0
    readonly property bool animating: live && visible && moves && windowActive && face.length > 0
    readonly property var sounding: animating ? mouth : silent

    implicitWidth: KanteStyle.unit(48)
    implicitHeight: implicitWidth
    visible: face.length > 0

    Accessible.ignored: true

    PixelHead {
        objectName: "portrait"
        anchors.fill: parent
        who: root.face
        mood: root.mood
        mouth: Qt.vector4d(root.sounding.amp, root.sounding.open, root.sounding.wide, root.sounding.round)
        moving: root.animating
    }
}
