import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Templates as T
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// One unit as a house of the way (/LF600/, /LF119/): the picture of its place in a frame, the
// title and „N5-04 · state“. State is a word (and a tick), never only the frame's colour. The
// picture is drawn once, only after the house came near (/LL020/); the current one shows its
// character and moves.
//
//   +----------------+
//   | picture 2 : 1  |
//   +----------------+
//   Title
//   N5-04 · You are here
T.AbstractButton {
    id: house

    // A unit as the view delivers it (kaiwa-backend `path`).
    required property var unit
    required property string lang
    property bool selected: false
    property bool near: false
    property bool moving: false
    // Latched: a picture once drawn stays.
    property bool seen: false

    signal chosen()
    signal entered()
    // Enter on the selected house.
    signal confirmed()

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property bool done: unit.state === "done"
    readonly property bool current: unit.state === "current"
    readonly property bool locked: unit.state === "locked"
    readonly property string stateWord: done ? t("Erledigt", "Done") : current ? t("Du bist hier", "You are here")
        : locked ? t("Geschlossen", "Closed") : t("Offen", "Open")
    readonly property color tone: done ? KanteStyle.positiveTextColor
        : current ? KanteStyle.accentColor : KanteStyle.frameColor
    readonly property int border: KanteStyle.unit(4)
    readonly property int inset: KanteStyle.unit(8)

    // Only a laid out house: before, all rows lie collapsed at the top and look near.
    function latch() {
        if (near && height > width / 2) {
            seen = true
        }
    }
    onNearChanged: Qt.callLater(latch)
    onHeightChanged: Qt.callLater(latch)

    objectName: "house-" + unit.id
    implicitHeight: body.implicitHeight
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true

    // One reading: "N5-04, An der Konbini, du bist hier, 2 fällig".
    Accessible.role: Accessible.Button
    Accessible.name: [unit.number, unit.title, stateWord.toLowerCase(), unit.badge].filter(s => !!s).join(", ")
    Accessible.selectable: true
    Accessible.selected: selected
    Accessible.onPressAction: house.clicked()
    // Return and Enter press like Space; on the selected house they go on to the bar.
    function enter(event) {
        if (!selected) {
            KanteStyle.pressByKey(house, event)
            return
        }
        event.accepted = true
        confirmed()
    }
    Keys.onReturnPressed: event => enter(event)
    Keys.onEnterPressed: event => enter(event)
    onClicked: house.chosen()
    onDoubleClicked: house.entered()

    HoverHandler { cursorShape: Qt.PointingHandCursor }

    // The outline of the selection and the focus.
    background: Item {
        Rectangle {
            anchors.fill: parent
            anchors.margins: -house.inset
            color: "transparent"
            border.width: KanteStyle.unit(2)
            border.color: house.activeFocus ? KanteStyle.focusColor
                : house.selected ? KanteStyle.mutedTextColor : "transparent"
        }
    }

    // The control stretches this to the row's height; the words stay at the top.
    contentItem: Column {
        id: body
        spacing: KanteStyle.unit(4)

        Rectangle {
            id: frame
            width: parent.width
            height: Math.floor((width - 2 * house.border) / 2) + 2 * house.border
            color: house.tone

            Item {
                anchors.fill: parent
                anchors.margins: house.border

                Loader {
                    id: picture
                    anchors.fill: parent
                    active: house.seen
                    sourceComponent: PixelStage {
                        objectName: "housePicture"
                        place: house.unit.place || ""
                        who: house.current ? house.unit.face || "" : ""
                        vacant: !house.current
                        // The mouth rests.
                        mouth: Qt.vector4d(0, 0, 0.5, 0)
                        moving: house.moving
                        Accessible.ignored: true
                    }
                }
                // Where the place has no pixel picture: its flat image.
                Image {
                    objectName: "houseImage"
                    anchors.fill: parent
                    visible: !!picture.item && !picture.item.known
                    source: visible && house.unit.place ? "qrc:/kaiwa/places/" + house.unit.place + ".svg" : ""
                    sourceSize.width: width
                    fillMode: Image.PreserveAspectFit
                    Accessible.ignored: true
                }
                // Closed: the lights are off.
                Rectangle {
                    anchors.fill: parent
                    visible: house.locked
                    color: KanteStyle.scrimColor
                }
            }
            // Stair corners.
            Repeater {
                model: 4
                delegate: Rectangle {
                    required property int index
                    x: index % 2 ? frame.width - width : 0
                    y: index < 2 ? 0 : frame.height - height
                    width: house.border
                    height: house.border
                    color: KanteStyle.backgroundColor
                }
            }
            Rectangle {
                visible: !!house.unit.badge
                anchors.top: parent.top
                anchors.right: parent.right
                anchors.margins: house.inset
                width: due.width
                height: due.height
                color: KanteStyle.backgroundColor
                KantePill {
                    id: due
                    status: KantePill.State.Review
                    text: house.unit.badge || ""
                    Accessible.ignored: true
                }
            }
        }
        KanteHeading {
            width: parent.width
            level: 3
            text: house.unit.title
            wrapMode: Text.Wrap
            color: house.locked ? KanteStyle.mutedTextColor : KanteStyle.strongTextColor
            Accessible.ignored: true
        }
        QQC2.Label {
            width: parent.width
            text: KanteStyle.caps(house.unit.number + " · " + (house.done ? "✓ " : "") + house.stateWord, font)
            wrapMode: Text.Wrap
            font: KanteStyle.labelFont()
            color: house.done ? KanteStyle.positiveTextColor
                : house.current ? KanteStyle.accentTextColor : KanteStyle.mutedTextColor
            Accessible.ignored: true
        }
    }

    // About 25 frames a second, only while the picture may move.
    Timer {
        interval: 40
        repeat: true
        running: house.moving && !!picture.item && picture.item.known
        onTriggered: picture.item.advance(interval)
    }
}
