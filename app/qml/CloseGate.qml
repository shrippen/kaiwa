import QtQuick
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// Closing the window while a turn runs would lose the turn. The gate refuses that close,
// says why, and closes the window itself when the turn has ended (saved or failed). A
// second close while it waits goes through at once.
QQC2.Label {
    id: gate

    // The page's `Conversation` object.
    required property var conv
    // The profile's UI language, "de" or "en".
    property string lang: "de"
    property bool waiting: false
    function t(de, en) { return Lang.pick(lang, de, en) }
    // Sent just before the window closes; the tests watch it.
    signal closeNow()

    // True while a close request must be refused.
    function holdClose() {
        if (!conv.busy || waiting)
            return false
        waiting = true
        return true
    }

    function finish() {
        if (conv.busy)
            return
        closeNow()
        Window.window.close()
    }

    Connections {
        target: gate.Window.window
        function onClosing(close) {
            if (gate.holdClose())
                close.accepted = false
        }
    }
    Connections {
        target: gate.conv
        function onBusyChanged() {
            if (!gate.waiting || gate.conv.busy)
                return
            // A spoken turn ends its busy when the text is recognized and sets it again at
            // once to send it: close only if it is still idle after that.
            Qt.callLater(gate.finish)
        }
    }

    visible: waiting
    text: t("Die Antwort wird noch gespeichert …", "The answer is still being saved …")
    wrapMode: Text.Wrap
    font: KanteStyle.defaultFont
    color: KanteStyle.textColor
}
