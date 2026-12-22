import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// The bottom bar of a talk (/LF100/, /LF120/): with the recognition model a big round talk
// button over the answer field, held with the mouse or the space bar; without it one calm line
// with the way to the models. The field is large and wide; "Senden" turns yellow once there is
// text to send.
QQC2.ToolBar {
    id: bar

    /** The conversation object (`conv` of the page). */
    property var session: null
    property string lang: "de"
    /** Something above the page (a dialog, the lookup) has the keys: space must not talk. */
    property bool keysTaken: false

    /** The learner wants the models: the page leaves for the settings. */
    signal modelsRequested()
    /** Why speaking does not work: the page shows the help. */
    signal speechHelpRequested()
    function t(de, en) { return Lang.pick(lang, de, en) }
    function send() {
        session.say(input.text, true)
        input.text = ""
    }

    padding: KanteStyle.unit(12)
    background: Rectangle { color: KanteStyle.backgroundColor; Rectangle { width: parent.width; height: 1; color: KanteStyle.ruleColor } }

    contentItem: ColumnLayout {
        spacing: KanteStyle.unit(10)

        // Without the recognition model there is nothing to step through: one calm line.
        SpeechMissingLine {
            visible: session.speechMissing
            Layout.fillWidth: true
            lang: bar.lang
            // Leaves like Back: a placement asks first, a running turn is not cut off.
            enabled: session.placing || !session.busy
            onModelsRequested: bar.modelsRequested()
        }
        KanteTalkRound {
            id: talk
            visible: !session.speechMissing
            Layout.alignment: Qt.AlignHCenter
            talkState: session.busy && session.talkState === KanteTalkButton.State.Ready ? KanteTalkButton.State.Thinking : session.talkState
            level: session.level
            titles: [bar.t("Sprechen", "Speak"), bar.t("Hört zu", "Listening"), bar.t("Denkt nach", "Thinking"), bar.t("Spricht", "Speaking"), bar.t("Kein Sprechen", "No speech")]
            // Hands-free (/LF100/): a click starts and ends, the pause ends the turn too.
            mode: session.handsFree ? KanteTalkButton.Mode.Toggle : KanteTalkButton.Mode.Hold
            readyText: session.handsFree ? bar.t("Klicken zum Sprechen · Leertaste", "Click to speak · space") : bar.t("Halten zum Sprechen · Leertaste", "Hold to speak · space")
            hints: session.handsFree
                ? ["", bar.t("Eine Pause beendet den Satz", "A pause ends the sentence"), "", bar.t("Klicken zum Unterbrechen", "Click to interrupt"), bar.t("Warum? Klicken", "Why? Click")]
                : ["", bar.t("Loslassen zum Senden", "Release to send"), "", bar.t("Tippen zum Unterbrechen", "Tap to interrupt"), bar.t("Warum? Klicken", "Why? Click")]
            enabled: !session.finished && !session.speechMissing
            onTalkStarted: session.startTalk()
            onTalkEnded: session.stopTalk()
            onInterruptRequested: session.bargeIn()
            // Why speaking does not work; and the button works again, so a microphone
            // that is back is tried with the next press.
            onErrorActionRequested: { bar.speechHelpRequested(); session.retryTalk() }
            Timer {
                interval: 80
                repeat: true
                running: session.talkState === KanteTalkButton.State.Listening
                onTriggered: session.pollLevel()
            }
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)
            KanteTextField {
                id: input
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.heightLarge
                enabled: !session.busy && !session.finished
                font: KanteStyle.defaultFont
                placeholderText: bar.t("Auf Japanisch antworten …", "Answer in Japanese …")
                Accessible.name: bar.t("Deine Antwort", "Your answer")
                onAccepted: bar.send()
            }
            KanteButton {
                size: KanteButton.Size.Large
                text: bar.t("Hilfe", "Help")
                enabled: !session.finished && !session.busy
                onClicked: session.help()
            }
            KanteButton {
                size: KanteButton.Size.Large
                text: bar.t("Senden", "Send")
                // Yellow as soon as there is text; muted while the field is empty.
                emphasis: input.text.length > 0 ? KanteButton.Emphasis.Primary : KanteButton.Emphasis.Normal
                busy: session.busy
                enabled: !session.busy && !session.finished && input.text.length > 0
                onClicked: bar.send()
            }
        }
    }

    // /LF100/: the space bar talks wherever the focus is, not only on the talk button. On a
    // new page nothing has the focus, and a button clicked before keeps it: space did nothing
    // or pressed that button again. The answer field keeps its space, also while it is locked
    // during the tutor's answer, so whoever types goes on typing: the key is the field's as
    // long as the field is the bar's focus and the bar the page's (the bar is a focus scope of
    // its own, so `input.focus` alone stays true after a click on "Nochmal"). While the tutor
    // thinks the button does nothing, so the key does nothing. The focus goes to the talk
    // button, so releasing the key ends a held turn there. With the focus on a button or chip
    // the key talks too; Enter presses those.
    // app/qml/tests/tst_space.qml tries this block as it stands (mara_ptt runs it).
    Shortcut {
        sequence: "Space"
        autoRepeat: false
        enabled: talk.enabled && !(input.focus && bar.focus) && talk.talkState !== KanteTalkButton.State.Thinking
            && !bar.keysTaken
        onActivated: { talk.forceActiveFocus(Qt.ShortcutFocusReason); talk.press() }
    }
}
