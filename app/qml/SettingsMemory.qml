import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import org.shrippen.kaiwa

// The tile "Was sich die Figuren merken" (/LF123/): per character the keywords it remembers
// from the learner's own talks, each deletable, and all at once. The content comes from the
// backend through `CharacterMemory`; the tile only shows it and passes the deletions on.
KanteSettingGroup {
    id: group
    // The settings page: its texts and `kaiwa`.
    required property var host
    // The list and the deletions; the list is read when the tile is made and when the
    // profile changes (another profile, an import, a sync).
    property alias store: store
    readonly property var m: store.view.length > 0 ? JSON.parse(store.view) : ({ total: 0, characters: [] })
    CharacterMemory {
        id: store
        Component.onCompleted: reload()
    }
    Connections {
        target: host.kaiwa
        function onProfileChanged() { store.reload() }
    }
    Layout.fillWidth: true
    countText: m.total === 0 ? "" : host.t(m.total + (m.total === 1 ? " Stichwort" : " Stichworte"), m.total + (m.total === 1 ? " keyword" : " keywords"))

    QQC2.Label {
        Layout.fillWidth: true
        Layout.topMargin: KanteStyle.unit(10)
        Layout.bottomMargin: KanteStyle.unit(2)
        text: host.t("Eine Figur merkt sich Wörter, die du selbst gesagt hast (höchstens 10 je Figur), und greift eins im nächsten Gespräch auf. Bei einem Cloud-Tutor gehen sie mit ans Modell; siehe „Was verlässt das Gerät?“.",
                     "A character remembers words you said yourself (at most 10 each) and picks one up in the next talk. With a cloud tutor they go to the model; see “What leaves the device?”.")
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        font: KanteStyle.smallFont
    }
    QQC2.Label {
        Layout.fillWidth: true
        visible: group.m.total === 0
        text: host.t("Noch nichts gemerkt.", "Nothing remembered yet.")
        wrapMode: Text.Wrap
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
    }
    QQC2.Label {
        Layout.fillWidth: true
        visible: store.error.length > 0
        text: store.error
        wrapMode: Text.Wrap
        font: KanteStyle.defaultFont
        color: KanteStyle.negativeTextColor
    }
    Repeater {
        model: group.m.characters
        delegate: ColumnLayout {
            id: who
            required property var modelData
            Layout.fillWidth: true
            spacing: 0
            KanteHeading {
                Layout.fillWidth: true
                Layout.topMargin: KanteStyle.unit(8)
                level: 4
                text: who.modelData.name
            }
            Repeater {
                model: who.modelData.keywords
                delegate: KanteListRow {
                    required property var modelData
                    Layout.fillWidth: true
                    text: modelData.keyword
                    subtitle: (modelData.reading.length > 0 ? modelData.reading + " · " : "") + modelData.date
                    trailing: KanteButton {
                        text: host.t("Löschen", "Delete")
                        size: KanteButton.Size.Small
                        emphasis: KanteButton.Emphasis.Quiet
                        Accessible.name: host.t("Löschen: ", "Delete: ") + modelData.keyword + " (" + who.modelData.name + ")"
                        onClicked: store.forget(who.modelData.character, modelData.keyword)
                    }
                }
            }
        }
    }
    KanteButton {
        visible: group.m.total > 0
        Layout.topMargin: KanteStyle.unit(12)
        Layout.bottomMargin: KanteStyle.unit(10)
        text: host.t("Alles löschen", "Delete everything")
        emphasis: KanteButton.Emphasis.Destructive
        onClicked: store.forgetAll()
    }
}
