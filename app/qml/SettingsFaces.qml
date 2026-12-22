import QtQuick
import QtQuick.Layouts
import Kante
import "lang.js" as Lang

// How the characters are drawn (/LF118/): pixel portrait or neon line, each shown beside the
// choice as a still face.
SettingRow {
    id: row

    /** The settings page: its app object and profile. */
    required property var host

    function t(de, en) { return Lang.pick(host.kaiwa.lang, de, en) }

    readonly property var looks: ["pixel", "neon"]
    // Who stands for the cast in the preview.
    readonly property string sample: "yamada-yui"

    title: t("Gesichter", "Faces")

    RowLayout {
        spacing: KanteStyle.unit(8)
        Repeater {
            model: row.looks
            delegate: Face {
                required property string modelData
                face: row.sample
                look: modelData
                named: false
                Layout.preferredWidth: KanteStyle.unit(48)
                Layout.preferredHeight: KanteStyle.unit(48)
            }
        }
        Choice {
            objectName: "faceLook"
            model: ["Pixel", row.t("Leuchtlinie", "Neon line")]
            shown: Math.max(0, row.looks.indexOf(row.host.p.faceLook))
            onActivated: function (i) { row.host.kaiwa.setSetting("faceLook", row.looks[i]) }
        }
    }
}
