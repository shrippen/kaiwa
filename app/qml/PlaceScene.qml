import QtQuick
import QtQuick.Window
import Kante
import org.shrippen.kaiwa

// A character in their place (/LF119/): the start page's and the review's picture. Where the
// place is not drawn, the face stands in the picture's spot. The picture is only looked at;
// whoever places it makes it twice as wide as high (`aspect`).
Item {
    id: scene

    // { name, role, face, place } of the backend; may be null or undefined.
    property var figure
    /** "neutral", "happy" or "thinking". */
    property string mood: "neutral"
    property string lang: "de"
    /** False once scrolled away: then nothing moves. */
    property bool inView: true
    property bool windowActive: Window.active
    property alias pictureName: picture.objectName
    property alias faceName: living.objectName

    readonly property bool drawn: picture.known
    // The drawn place is twice as wide as high, the face alone square.
    readonly property int aspect: drawn ? 2 : 1
    readonly property bool animating: visible && drawn && living.moves && windowActive && inView

    // One reading: "name, role".
    Accessible.role: Accessible.StaticText
    Accessible.name: figure ? [figure.name, figure.role].filter(s => !!s).join(", ") : ""

    PixelStage {
        id: picture
        anchors.fill: parent
        visible: known
        place: scene.figure?.place ?? ""
        who: scene.figure?.face ?? ""
        mood: scene.mood
        // The mouth rests.
        mouth: Qt.vector4d(0, 0, living.silent.wide, 0)
        moving: scene.animating
        Accessible.ignored: true
    }
    Face {
        id: living
        anchors.fill: parent
        visible: !picture.known
        live: scene.inView
        windowActive: scene.windowActive
        face: scene.figure?.face ?? ""
        mood: scene.mood
        lang: scene.lang
    }

    // About 25 frames a second, only while the picture may move.
    Timer {
        interval: 40
        repeat: true
        running: scene.animating
        onTriggered: picture.advance(interval)
    }
}
