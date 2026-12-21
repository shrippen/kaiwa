import QtQuick
import QtTest
import Kante

// The bottom bar of a talk (/LF100/, /LF120/, D-3) and the demo line over it (D-4): a large
// field, "Senden" yellow once there is text, the round talk button only with the recognition
// model, every state of it in words, the space bar, and the way to the tutor settings.
// Run: tools/qml-tests.sh (needs Qt 6 with QtTest and Kirigami).
ConversationTest {
    id: t

    SignalSpy { id: settings; target: t.page; signalName: "showSettings" }

    TestCase {
        name: "ConversationBar"
        when: windowShown

        function test_send_is_muted_while_the_field_is_empty_and_yellow_with_text() {
            const send = t.button("Senden")
            verify(send !== null)
            t.answerField().text = ""
            compare(send.emphasis, KanteButton.Emphasis.Normal)
            verify(!send.enabled)
            t.answerField().text = "はい"
            compare(send.emphasis, KanteButton.Emphasis.Primary)
            verify(send.enabled)
            t.answerField().text = ""
            compare(send.emphasis, KanteButton.Emphasis.Normal)
        }

        function test_the_field_is_large_and_wide() {
            const field = t.answerField()
            verify(field.height >= KanteStyle.heightLarge, "height " + field.height)
            verify(field.width > t.width / 2, "width " + field.width)
        }

        function test_the_talk_button_only_with_the_model() {
            t.conv.speechMissing = false
            verify(t.talkButton().visible)
            t.conv.speechMissing = true
            verify(!t.talkButton().visible)
            verify(t.find(i => typeof i.text === "string" && i.text.indexOf("Bis dahin tippst du.") >= 0 && i.visible) !== null)
            verify(t.button("Modelle laden") !== null)
            t.conv.speechMissing = false
            verify(t.talkButton().visible)
        }

        function test_the_talk_button_says_how_to_talk_and_is_round_and_large() {
            const talk = t.talkButton()
            verify(t.find(i => i.text === "Halten zum Sprechen · Leertaste" && i.visible) !== null)
            verify(talk.height >= KanteStyle.unit(84))
            t.conv.handsFree = true
            verify(t.find(i => i.text === "Klicken zum Sprechen · Leertaste" && i.visible) !== null)
            t.conv.handsFree = false
        }

        // Each state says what it is in words, never only in colour.
        function test_every_state_has_its_own_words() {
            const seen = {}
            for (let state = 0; state < 5; state++) {
                t.conv.talkState = state
                const line = t.talkButton().line
                verify(line.length > 0, "no words in state " + state)
                verify(!(line in seen), "same words twice: " + line)
                seen[line] = true
            }
            t.conv.talkState = 0
        }

        function test_space_talks_when_the_field_has_no_focus() {
            t.conv.calls = []
            t.page.forceActiveFocus()
            keyPress(Qt.Key_Space)
            compare(t.conv.count("startTalk"), 1)
            keyRelease(Qt.Key_Space)
            compare(t.conv.count("stopTalk"), 1)
        }
    }

    TestCase {
        name: "DemoLine"
        when: windowShown

        function link() {
            return t.find(i => i.text === "Tutor wählen →" && i.clicked !== undefined && i.visible)
        }

        function test_no_demo_no_line() {
            t.conv.demo = false
            verify(link() === null)
        }

        function test_the_line_leads_to_the_tutor_settings() {
            t.conv.demo = true
            verify(link() !== null, "no link")
            verify(t.find(i => i.text === "aufgezeichnete Antworten ·" && i.visible) !== null)
            // One slim line, no warning stripes.
            verify(t.find(i => i.stripe !== undefined && i.visible) === null)
            const demo = t.find(i => i.tutorRequested !== undefined)
            verify(demo.height < KanteStyle.unit(80), "height " + demo.height)
            mouseClick(link())
            wait(50)
            compare(settings.count, 1)
            compare(t.conv.count("interrupt"), 1)
            t.conv.demo = false
        }
    }
}
