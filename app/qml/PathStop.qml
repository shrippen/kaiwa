import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// One unit on the way (/LF600/, /LF119/): done = one line with a check mark; any other shown
// unit = a card with its place image, due-review badge and its talks as buttons. What the
// buttons start is the host's (PathLevel).
RowLayout {
    id: row
    required property var unit
    required property var host
    readonly property bool done: unit.state === "done"
    spacing: KanteStyle.unit(8)

    function emphasis(name) {
        return name === "primary" ? KanteButton.Emphasis.Primary
            : name === "quiet" ? KanteButton.Emphasis.Quiet : KanteButton.Emphasis.Normal
    }

    PathMarker { kind: row.unit.state }

    // Done: one line, the check mark first; a click reviews or replays (the view says which).
    KanteListRow {
        Layout.fillWidth: true
        visible: row.done
        overflow: KanteListRow.Overflow.Wrap
        text: "✓ " + row.unit.number + " · " + row.unit.title
        subtitle: row.unit.badge.length > 0 ? row.unit.badge : ""
        Accessible.name: row.unit.title + ", " + row.host.t("erledigt", "done")
                         + (row.unit.badge.length > 0 ? ", " + row.unit.badge : "")
        onClicked: row.host.activate(row.unit)
    }

    KanteCard {
        id: card
        Layout.fillWidth: true
        visible: !row.done
        implicitHeight: body.implicitHeight + KanteStyle.unit(24)
        barColor: row.unit.state === "current" ? KanteStyle.accentColor : "transparent"

        ColumnLayout {
            id: body
            anchors.fill: parent
            anchors.margins: KanteStyle.unit(12)
            spacing: KanteStyle.unit(8)

            RowLayout {
                Layout.fillWidth: true
                spacing: KanteStyle.unit(12)

                // Decorative: the unit's title names the place (/LF119/).
                Image {
                    visible: row.unit.place !== null && row.unit.place !== undefined
                    source: row.host.place(row.unit.place)
                    sourceSize.width: KanteStyle.unit(96)
                    Layout.preferredWidth: KanteStyle.unit(96)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    fillMode: Image.PreserveAspectFit
                    Accessible.ignored: true
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(4)

                    KanteHeading {
                        Layout.fillWidth: true
                        text: row.unit.number + " · " + row.unit.title
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: text.length > 0
                        wrapMode: Text.Wrap
                        color: KanteStyle.mutedTextColor
                        text: row.unit.note
                    }
                    KantePill {
                        visible: row.unit.badge.length > 0
                        status: KantePill.State.Review
                        text: row.unit.badge
                    }
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                visible: row.unit.showCanDo
                wrapMode: Text.Wrap
                color: KanteStyle.textColor
                text: row.unit.canDo
            }
            Repeater {
                model: row.unit.showScenarios ? row.unit.scenarios : []
                delegate: RowLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: KanteStyle.unit(8)

                    Image {
                        visible: modelData.place !== null && modelData.place !== undefined
                        source: row.host.place(modelData.place)
                        sourceSize.width: KanteStyle.unit(48)
                        Layout.preferredWidth: KanteStyle.unit(48)
                        Layout.preferredHeight: KanteStyle.unit(24)
                        fillMode: Image.PreserveAspectFit
                        Accessible.ignored: true
                    }
                    KanteButton {
                        Layout.fillWidth: true
                        text: modelData.label
                        emphasis: row.emphasis(modelData.emphasis)
                        onClicked: row.host.talk(modelData.id)
                    }
                }
            }
            // The unit's due words: a review of its own, named with the unit.
            KanteButton {
                Layout.fillWidth: true
                visible: !!row.unit.review
                emphasis: KanteButton.Emphasis.Quiet
                text: row.unit.review ? row.unit.review.label : ""
                Accessible.name: text
                onClicked: row.host.review(row.unit.id)
            }
        }
    }
}
