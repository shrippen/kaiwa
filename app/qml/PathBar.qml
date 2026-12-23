import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The selected house, always in view below the way (/LF600/): title, can-do sentence, its talks
// and review as buttons, or for a closed unit its condition. In a low window the sentence goes.
//
//   Title                [Review] [Go in]
//   can-do sentence
Item {
    id: bar

    // A unit as the view delivers it (kaiwa-backend `path`).
    required property var unit
    required property string lang
    property bool low: false

    signal talk(string scenario)
    signal review(string unit)

    function t(de, en) { return Lang.pick(lang, de, en) }
    // The keyboard goes to the first button, if there is one.
    function focusFirst() {
        const first = Array.from(buttons.children).find(c => c.hasOwnProperty("emphasis") && c.visible)
        if (first) {
            first.forceActiveFocus(Qt.TabFocusReason)
        }
    }
    // A single talk is the way in, also where it is done: a button, never bare words.
    function emphasisOf(talk) {
        if (talk.emphasis === "primary") {
            return KanteButton.Emphasis.Primary
        }
        return talk.emphasis === "quiet" && talks.length > 1 ? KanteButton.Emphasis.Quiet : KanteButton.Emphasis.Normal
    }

    readonly property var talks: unit.showScenarios ? unit.scenarios : []
    readonly property int pad: KanteStyle.unit(low ? 8 : 14)
    // The buttons beside the text where they leave it room, else below.
    readonly property real buttonShare: 0.55
    readonly property bool stacked: buttons.natural > (width - 2 * pad) * buttonShare

    objectName: "pathBar"
    implicitHeight: content.implicitHeight + 2 * pad

    KanteCard {
        anchors.fill: parent
    }

    GridLayout {
        id: content
        x: bar.pad
        y: bar.pad
        width: bar.width - 2 * bar.pad
        columns: bar.stacked ? 1 : 2
        columnSpacing: KanteStyle.unit(16)
        rowSpacing: KanteStyle.unit(8)

        ColumnLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(2)

            KanteHeading {
                Layout.fillWidth: true
                level: 3
                text: bar.unit.title
                wrapMode: Text.Wrap
            }
            QQC2.Label {
                Layout.fillWidth: true
                visible: bar.unit.showCanDo && !bar.low
                text: bar.unit.canDo
                wrapMode: Text.Wrap
                font: KanteStyle.defaultFont
                color: KanteStyle.textColor
            }
            QQC2.Label {
                Layout.fillWidth: true
                visible: !!bar.unit.note
                text: (bar.unit.state === "locked" ? bar.t("Geschlossen: ", "Closed: ") : "") + (bar.unit.note || "")
                wrapMode: Text.Wrap
                font: KanteStyle.defaultFont
                color: KanteStyle.mutedTextColor
            }
        }

        Flow {
            id: buttons
            // The width of all buttons in one line.
            readonly property real natural: Array.from(children)
                .filter(c => c.hasOwnProperty("emphasis") && c.visible)
                .reduce((sum, c) => sum + c.implicitWidth + spacing, -spacing)

            Layout.fillWidth: bar.stacked
            Layout.preferredWidth: bar.stacked ? -1 : Math.ceil(natural)
            spacing: KanteStyle.unit(8)

            KanteButton {
                visible: !!bar.unit.review
                width: Math.min(implicitWidth, buttons.width)
                text: bar.unit.review ? bar.unit.review.label : ""
                onClicked: bar.review(bar.unit.id)
            }
            Repeater {
                model: bar.talks
                delegate: KanteButton {
                    required property var modelData
                    width: Math.min(implicitWidth, buttons.width)
                    // One talk needs no name: the title says where.
                    text: bar.talks.length === 1 ? bar.t("Hineingehen", "Go in") : modelData.label
                    emphasis: bar.emphasisOf(modelData)
                    onClicked: bar.talk(modelData.id)
                }
            }
        }
    }
}
