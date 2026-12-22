import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as T
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// The character the learner talks with, large and always in view above the talk (/LF118/).
// Where the place of the talk is drawn (/LF119/), one wide pixel picture shows the character
// standing in it, name and role on a strip at its lower right; else the living face stands
// with name, role and the small picture of the place. It looks as the newest line was said,
// thoughtful while the tutor answers, and its mouth follows the voice. The picture is a button,
// for fun only: a click touches what is there, the keyboard one thing after the other (/LL200/).
// Enter always does; the space bar talks wherever the focus is (/LF100/, ConversationBar), so it
// touches only while the page does not take it.
Item {
    id: stage
    objectName: "characterStage"

    /** The app object of the talk (`Conversation`). */
    property var talk: null
    /** The talk's log: [{ who, mood }]. */
    property var turns: []
    /** False where the talk is over for the page (the placement's result). */
    property bool shown: true
    /** A low page gets a small stage, a narrow one no small place picture. */
    property real pageHeight: 0
    property real pageWidth: 0
    property string lang: "de"
    property bool windowActive: Window.active

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property var who: talk && talk.figure.length > 0 ? JSON.parse(talk.figure) : ({})
    readonly property string mood: {
        if (talk && talk.busy) {
            return "thinking"
        }
        const lines = turns.filter(entry => entry.who === "character")
        return lines.length > 0 ? lines[lines.length - 1].mood ?? "neutral" : "neutral"
    }
    readonly property bool low: pageHeight < KanteStyle.unit(640)
    readonly property int faceSize: KanteStyle.unit(low ? 64 : 120)
    readonly property bool speaking: (talk?.mouth ?? "") !== ""
    readonly property var sounding: speaking ? JSON.parse(talk.mouth) : living.silent
    /** The place is drawn: the picture takes the whole width. */
    readonly property bool wide: picture.known
    readonly property bool animating: visible && living.moves && windowActive

    // The stage of the engine in dots, and the rows of them the face needs.
    readonly property int dotsWide: 240
    readonly property int faceRows: 66
    // A third as high as wide, but never more than this share of the page.
    readonly property real pageShare: 0.36
    readonly property int pictureHeight: Math.floor(Math.min(width / 3, pageHeight * pageShare))

    visible: shown && (who.face ?? "") !== ""
    implicitHeight: wide ? pictureHeight : faceRow.implicitHeight

    // One reading for the whole stage: "name, role, mood".
    Accessible.role: Accessible.StaticText
    Accessible.name: [who.name, who.role, living.moodText].filter(s => !!s).join(", ")

    component Names: Column {
        id: names
        property var who: ({})
        property real limit: 0
        Text {
            width: Math.min(implicitWidth, names.limit)
            text: names.who.name ?? ""
            color: KanteStyle.strongTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
            Accessible.ignored: true
        }
        Text {
            width: Math.min(implicitWidth, names.limit)
            visible: text.length > 0
            text: names.who.role ?? ""
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
            wrapMode: Text.Wrap
            Accessible.ignored: true
        }
    }

    PixelStage {
        id: picture
        objectName: "stagePicture"
        visible: known
        place: stage.who.place ?? ""
        who: stage.who.face ?? ""
        mood: stage.mood
        mouth: stage.animating
            ? Qt.vector4d(stage.sounding.amp, stage.sounding.open, stage.sounding.wide, stage.sounding.round)
            : Qt.vector4d(0, 0, living.silent.wide, 0)
        moving: stage.animating
        // Where the full width would cut the face: narrower, in the middle.
        width: Math.min(stage.width, Math.floor(height * stage.dotsWide / stage.faceRows))
        height: stage.pictureHeight
        anchors.horizontalCenter: parent.horizontalCenter
        Accessible.ignored: true

        // Right of the figure, never over the face.
        Rectangle {
            objectName: "stageStrip"
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            implicitWidth: onStrip.implicitWidth + KanteStyle.unit(20)
            implicitHeight: onStrip.implicitHeight + KanteStyle.unit(8)
            color: KanteStyle.backgroundColor
            Names {
                id: onStrip
                anchors.centerIn: parent
                who: stage.who
                limit: picture.width / 2
            }
        }

        T.AbstractButton {
            id: touch
            objectName: "stageTouch"
            anchors.fill: parent
            Accessible.name: stage.t("Bild berühren", "Touch the picture")

            // Only a pointer presses: keys are taken below, a screen reader just clicks.
            property bool byPointer: false
            onPressed: byPointer = true
            onCanceled: byPointer = false
            onClicked: {
                if (byPointer) {
                    picture.poke(pressX, pressY)
                } else {
                    picture.pokeNext()
                }
                byPointer = false
            }

            // Taken here, before the button would press itself at its middle.
            function isKey(key) {
                return key === Qt.Key_Space || key === Qt.Key_Return || key === Qt.Key_Enter
            }
            Keys.onPressed: event => {
                event.accepted = isKey(event.key)
                if (event.accepted && !event.isAutoRepeat) {
                    picture.pokeNext()
                }
            }
            Keys.onReleased: event => event.accepted = isKey(event.key)

            // Kante's focus ring, inside the picture: the page would clip it outside.
            KantePolygon {
                objectName: "stageFocus"
                anchors.fill: parent
                visible: touch.visualFocus
                fillColor: "transparent"
                strokeColor: KanteStyle.focusColor
                strokeWidth: 2
                // The picture has square corners.
                cutTopRight: 0
            }
        }
    }

    RowLayout {
        id: faceRow
        visible: !stage.wide
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: KanteStyle.unit(14)

        Face {
            id: living
            objectName: "stageFace"
            live: true
            windowActive: stage.windowActive
            face: stage.who.face ?? ""
            mood: stage.mood
            speaking: stage.speaking
            mouth: stage.sounding
            lang: stage.lang
            Layout.preferredWidth: stage.faceSize
            Layout.preferredHeight: stage.faceSize
        }
        Item {
            Layout.fillWidth: true
            implicitHeight: beside.implicitHeight
            Names {
                id: beside
                who: stage.who
                limit: parent.width
            }
        }
        // Like on the path: a picture beside what is said in words, ignored by screen readers.
        Image {
            objectName: "stagePlace"
            visible: (stage.who.place ?? "") !== "" && stage.pageWidth >= KanteStyle.unit(560)
            source: stage.who.place ? "qrc:/kaiwa/places/" + stage.who.place + ".svg" : ""
            // The pictures are twice as wide as high.
            Layout.preferredWidth: stage.faceSize * 2
            Layout.preferredHeight: stage.faceSize
            sourceSize.height: stage.faceSize
            fillMode: Image.PreserveAspectFit
            Accessible.ignored: true
        }
    }

    // About 25 frames a second, only while the picture may move.
    Timer {
        objectName: "stageFrames"
        interval: 40
        repeat: true
        running: stage.animating && stage.wide
        onTriggered: picture.advance(interval)
    }
    // Only while the character speaks and may move.
    Timer {
        objectName: "mouthPoll"
        // About 25 times a second.
        interval: 40
        repeat: true
        running: stage.speaking && stage.animating
        onTriggered: stage.talk.pollMouth()
    }
}
