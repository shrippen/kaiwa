import QtQuick
import QtTest

// Closing the window while a turn runs must not lose it: the gate on the page refuses the close, says
// why, and closes the window itself once the turn has ended; a second close quits at once.
// Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    function gate() {
        return t.find(i => i.holdClose !== undefined)
    }
    SignalSpy { id: closed; signalName: "closeNow" }

    TestCase {
        name: "CloseDuringATurn"
        when: windowShown

        function line() {
            return t.find(i => i.text === "Die Antwort wird noch gespeichert …" && i.visible)
        }

        function init() {
            closed.target = t.gate()
            t.conv.busy = false
            t.gate().waiting = false
            closed.clear()
        }

        function test_an_idle_page_lets_the_window_close() {
            compare(t.gate().holdClose(), false)
            compare(line(), null)
        }

        function test_a_running_turn_refuses_the_close_and_closes_after() {
            t.conv.busy = true
            compare(t.gate().holdClose(), true)
            verify(line() !== null, "the page says it waits")
            compare(closed.count, 0)
            t.conv.busy = false
            compare(closed.count, 1)
        }

        function test_a_second_close_quits_at_once() {
            t.conv.busy = true
            compare(t.gate().holdClose(), true)
            compare(t.gate().holdClose(), false)
        }
    }
}
