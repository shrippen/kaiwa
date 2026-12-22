import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Window
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// The top of the start page: the place of the next talk with who waits there (/LF607/,
// /LF119/), their opening line and the way in. Where the place is not drawn, the face stands in
// the picture's spot. The picture is only looked at.
//
//   wide                                   compact
//   +-------------+ Next · unit            +---------------------+
//   |             | Title, can-do          |       picture       |
//   |   picture   | < name, opening line   +---------------------+
//   |             | [Listen] [Go in]       | the same text       |
//   +-------------+
Item {
    id: hero
    objectName: "startHero"

    required property var kaiwa
    // `today.next` and `today.cards.waiting` of the backend; either may be undefined.
    property var next
    property var waiting
    // The app's one `Hearing` (Main.qml).
    required property var hearing
    property bool compact: false
    // The page's height and how far it is scrolled.
    property real pageHeight: 0
    property real scrolled: 0
    property bool windowActive: Window.active
    // "Listen" was pressed here, so its note belongs here.
    property bool asked: false

    signal go()

    function t(de, en) { return Lang.pick(kaiwa ? kaiwa.lang : "", de, en) }

    // Shares of the page: the picture's height and width, a compact page's face.
    readonly property real heightShare: 0.44
    readonly property real widthShare: 0.62
    readonly property real faceShare: 0.3
    readonly property real pad: KanteStyle.unit(18)
    readonly property real gap: KanteStyle.unit(14)

    // The drawn place is twice as wide as high, the face alone square.
    readonly property int aspect: picture.known ? 2 : 1
    readonly property int boxHeight: {
        if (!waiting) {
            return 0
        }
        if (!compact) {
            return Math.floor(Math.min(pageHeight * heightShare, width * widthShare / aspect))
        }
        return Math.floor(picture.known ? width / aspect : Math.min(width, pageHeight * faceShare))
    }
    readonly property int boxWidth: boxHeight * aspect

    // Scrolled far enough away, nothing moves.
    readonly property bool inView: y + boxHeight > scrolled && y < scrolled + pageHeight
    readonly property bool animating: visible && picture.known && living.moves && windowActive && inView

    visible: !!next
    implicitHeight: compact ? boxHeight + (boxHeight > 0 ? gap : 0) + words.implicitHeight
        : Math.max(boxHeight, words.implicitHeight)

    Item {
        objectName: "heroStage"
        x: hero.compact ? Math.floor((hero.width - width) / 2) : 0
        width: hero.boxWidth
        height: hero.boxHeight

        // One reading: "name, role".
        Accessible.role: Accessible.StaticText
        Accessible.name: hero.waiting ? [hero.waiting.name, hero.waiting.role].filter(s => !!s).join(", ") : ""

        PixelStage {
            id: picture
            objectName: "heroPicture"
            anchors.fill: parent
            visible: known
            place: hero.waiting?.place ?? ""
            who: hero.waiting?.face ?? ""
            mood: "neutral"
            // The mouth rests.
            mouth: Qt.vector4d(0, 0, living.silent.wide, 0)
            moving: hero.animating
            Accessible.ignored: true
        }
        Face {
            id: living
            objectName: "heroFace"
            anchors.fill: parent
            visible: !picture.known
            live: hero.inView
            windowActive: hero.windowActive
            face: hero.waiting?.face ?? ""
            lang: hero.kaiwa ? hero.kaiwa.lang : ""
        }
    }

    // About 25 frames a second, only while the picture may move.
    Timer {
        interval: 40
        repeat: true
        running: hero.animating
        onTriggered: picture.advance(interval)
    }

    ColumnLayout {
        id: words
        x: (hero.compact ? 0 : hero.boxWidth) + hero.pad
        y: hero.compact ? hero.implicitHeight - implicitHeight : Math.floor((hero.implicitHeight - implicitHeight) / 2)
        width: hero.width - x - hero.pad
        spacing: KanteStyle.unit(8)

        KanteSectionLabel {
            objectName: "heroLabel"
            Layout.fillWidth: true
            // A unit with one talk often has its title.
            readonly property bool named: !!hero.next && hero.next.unit !== hero.next.title
            text: hero.t("Als Nächstes", "Next") + (named ? " · " + hero.next.unit : "")
        }
        KanteHeading {
            Layout.fillWidth: true
            text: hero.next ? hero.next.title : ""
            wrapMode: Text.Wrap
        }
        QQC2.Label {
            Layout.fillWidth: true
            text: hero.next ? hero.next.canDo : ""
            wrapMode: Text.Wrap
            font: KanteStyle.defaultFont
            color: KanteStyle.textColor
        }

        // Who waits, and what they will say first: a bubble with its tail towards the picture.
        QQC2.Label {
            visible: !!hero.waiting
            Layout.fillWidth: true
            Layout.leftMargin: hero.compact ? 0 : bubble.tail
            text: hero.waiting ? hero.waiting.name : ""
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }
        Item {
            id: bubble
            readonly property int tail: KanteStyle.unit(8)
            readonly property int inner: KanteStyle.unit(12)

            visible: !!hero.waiting
            Layout.fillWidth: true
            Layout.topMargin: hero.compact ? tail : 0
            implicitHeight: line.height + 2 * inner

            Rectangle {
                id: paper
                x: hero.compact ? 0 : bubble.tail
                width: line.childrenRect.width + 2 * bubble.inner
                height: bubble.height
                color: KanteStyle.cardColor
            }
            // Two steps, pixel by pixel.
            Repeater {
                model: 2
                delegate: Rectangle {
                    required property int index
                    readonly property int step: bubble.tail / 2
                    readonly property int across: step * (index + 1) * 2

                    x: hero.compact ? bubble.inner + step * (1 - index) : step * index
                    y: hero.compact ? -step * (2 - index) : bubble.inner + step * (1 - index)
                    width: hero.compact ? across : step
                    height: hero.compact ? step : across
                    color: paper.color
                }
            }
            KanteRubyText {
                id: line
                objectName: "heroLine"
                x: paper.x + bubble.inner
                y: bubble.inner
                width: bubble.width - paper.x - 2 * bubble.inner
                markup: hero.waiting ? hero.waiting.markup : ""
                density: KanteRubyText.Density.All
                font: KanteStyle.studyFont()
            }
        }

        Flow {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(4)
            spacing: KanteStyle.unit(8)

            KanteButton {
                objectName: "heroListen"
                visible: !!hero.waiting
                text: hero.t("Anhören", "Listen")
                emphasis: KanteButton.Emphasis.Quiet
                onClicked: {
                    hero.asked = true
                    hero.hearing.say(hero.waiting.markup, hero.waiting.voice)
                }
            }
            KanteButton {
                objectName: "heroGo"
                text: hero.t("Hineingehen", "Go in")
                emphasis: KanteButton.Emphasis.Primary
                onClicked: hero.go()
            }
        }
        // Why nothing is heard, e.g. the voice is not loaded.
        QQC2.Label {
            objectName: "heroNote"
            visible: hero.asked && text.length > 0
            Layout.fillWidth: true
            text: hero.hearing.note
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }
    }
}
