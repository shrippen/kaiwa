import QtQuick
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// One unit as a house of the way (/LF600/, /LF119/): the picture of its place, the title and
// „N5-04 · state“. State is a word (and a tick), never only the frame's colour. The picture is
// drawn once, only after the house came near (/LL020/); the current one shows its character and
// moves.
KantePictureTile {
    id: house

    // A unit as the view delivers it (kaiwa-backend `path`).
    required property var unit
    required property string lang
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

    tone: done ? KanteStyle.positiveTextColor : current ? KanteStyle.accentColor : KanteStyle.frameColor
    title: unit.title
    meta: unit.number + " · " + (done ? "✓ " : "") + stateWord
    metaColor: done ? KanteStyle.positiveTextColor
        : current ? KanteStyle.accentTextColor : KanteStyle.mutedTextColor
    badge: unit.badge || ""
    badgeState: KantePill.State.Review
    // Closed: the lights are off.
    dimmed: locked
    // "N5-04, An der Konbini, du bist hier, 2 fällig".
    reading: [unit.number, unit.title, stateWord.toLowerCase(), unit.badge].filter(s => !!s).join(", ")

    // Only a laid out house: before, all rows lie collapsed at the top and look near.
    function latch() {
        if (near && height > width / 2) {
            seen = true
        }
    }
    onNearChanged: Qt.callLater(latch)
    onHeightChanged: Qt.callLater(latch)

    objectName: "house-" + unit.id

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

    // About 25 frames a second, only while the picture may move.
    Timer {
        interval: 40
        repeat: true
        running: house.moving && !!picture.item && picture.item.known
        onTriggered: picture.item.advance(interval)
    }
}
