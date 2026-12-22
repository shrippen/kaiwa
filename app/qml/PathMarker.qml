import QtQuick
import QtQuick.Layouts
import Kante

// The dot of one stop on the way (/LF600/): done filled, current larger and filled, open
// hollow, locked a hollow triangle. The shape differs as well as the colour.
Item {
    id: mark
    property string kind: "open"
    implicitWidth: KanteStyle.unit(24)
    implicitHeight: KanteStyle.unit(24)
    Layout.alignment: Qt.AlignTop
    Accessible.ignored: true

    Rectangle {
        anchors.centerIn: parent
        visible: mark.kind !== "locked"
        width: mark.kind === "current" ? KanteStyle.unit(16) : KanteStyle.unit(12)
        height: width
        color: mark.kind === "done" ? KanteStyle.positiveTextColor
             : mark.kind === "current" ? KanteStyle.accentColor : KanteStyle.backgroundColor
        border.width: 2
        border.color: mark.kind === "done" ? KanteStyle.positiveTextColor : KanteStyle.accentColor
    }
    Text {
        anchors.centerIn: parent
        visible: mark.kind === "locked"
        text: "▵"
        color: KanteStyle.mutedTextColor
        font.pixelSize: KanteStyle.unit(16)
    }
}
