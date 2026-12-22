import QtQuick
import Kante
import "lang.js" as Lang

// One character's face (/LF118/, D-5): the flat drawing `faces/<face>-<mood>.svg` from the
// qrc. `face` and `mood` come from the backend (the scenario's face, the mood of the line);
// without a face nothing is drawn. The image reads as "name, mood" unless `named` is off,
// where the name stands beside it already.
Item {
    id: root

    /** The drawing's id, e.g. "tanaka-sensei"; "" draws nothing. */
    property string face: ""
    /** "neutral", "happy" or "thinking". */
    property string mood: "neutral"
    /** The character's name, for the accessible name. */
    property string label: ""
    property string lang: "de"
    /** False where the name and mood are read beside the image. */
    property bool named: true
    /** Where the drawings are; the tests point it elsewhere. */
    property url base: "qrc:/kaiwa/faces/"

    function t(de, en) { return Lang.pick(lang, de, en) }
    readonly property string moodText: mood === "happy" ? t("freut sich", "happy")
        : mood === "thinking" ? t("denkt nach", "thinking") : "neutral"
    readonly property url source: face.length > 0 ? base + face + "-" + mood + ".svg" : ""

    implicitWidth: KanteStyle.unit(48)
    implicitHeight: implicitWidth
    visible: face.length > 0

    Accessible.role: Accessible.Graphic
    Accessible.name: label.length > 0 ? label + ", " + moodText : moodText
    Accessible.ignored: !named || face.length === 0

    Image {
        anchors.fill: parent
        source: root.source
        sourceSize: Qt.size(root.width * 2, root.height * 2)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
    }
}
