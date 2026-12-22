import QtQuick
import QtTest
import Kante

// A goal the backend names as new (/LF124/, F-3): that goal's step pulses once, whatever its
// place in the list, and the character answers with the word the backend sent. Without
// motion no pulse, but the word. Goals without the flag (a talk reopened, goals met before)
// are not celebrated. The tone is the backend's (a Rust test), not the page's.
// Run: tools/qml-tests.sh (needs Qt 6 with QtTest and Kirigami).
ConversationTest {
    id: t

    // `done` and `fresh` per goal: [name, origin].
    function goals(done, fresh) {
        const ids = ["name", "origin"]
        return JSON.stringify(ids.map((id, i) => ({
            id: id, text: i === 0 ? "Sag deinen Namen." : "Sag, woher du kommst.",
            done: done[i], new: fresh[i], cheer: "いいですね！"
        })))
    }
    function chips() {
        return t.find(i => i.celebrate !== undefined && i.goals !== undefined)
    }
    function word() {
        return t.find(i => i.text === "いいですね！" && i.visible)
    }
    Component { id: spyComponent; SignalSpy { signalName: "celebrated" } }

    TestCase {
        name: "GoalChips"
        when: windowShown

        // Kante motion runs in the Kante styles only (`KanteStyle.animate`).
        function init() {
            KanteStyle.kind = KanteStyle.Kind.Kante
            KanteStyle.motion = true
            t.conv.goals = t.goals([false, false], [false, false])
        }

        function cleanup() {
            KanteStyle.kind = KanteStyle.Kind.System
            KanteStyle.motion = true
        }

        function test_1_a_new_goal_pulses_once_and_the_character_answers() {
            const spy = createTemporaryObject(spyComponent, t, { target: chips() })
            compare(chips().cheer, "")
            t.conv.goals = t.goals([true, false], [true, false])
            compare(spy.count, 1)
            compare(spy.signalArguments[0][0], 0)
            compare(chips().cheer, "いいですね！")
            verify(word() !== null, "no bubble")
            // The same goals again, no longer new (every turn sends them): nothing.
            t.conv.goals = t.goals([true, false], [false, false])
            compare(spy.count, 1)
        }

        // The review's sequence: the second goal first, then the first.
        function test_2_goals_met_out_of_order_pulse_the_right_step() {
            const spy = createTemporaryObject(spyComponent, t, { target: chips() })
            t.conv.goals = t.goals([false, true], [false, true])
            compare(spy.count, 1)
            compare(spy.signalArguments[0][0], 1)
            t.conv.goals = t.goals([true, true], [true, false])
            compare(spy.count, 2)
            compare(spy.signalArguments[1][0], 0)
        }

        function test_3_without_motion_no_pulse_but_the_word() {
            KanteStyle.motion = false
            const spy = createTemporaryObject(spyComponent, t, { target: chips() })
            t.conv.goals = t.goals([true, false], [true, false])
            compare(spy.count, 0)
            verify(word() !== null, "the word stays")
            // Rust plays the tone only while things may move (/LF124/).
            compare(t.conv.moving, false, "the talk knows motion is reduced")
        }

        function test_4_goals_there_from_the_start_are_not_celebrated() {
            const resumed = createTemporaryObject(talk, t, { width: t.width, height: t.height })
            const c = resumed.find(i => i.celebrate !== undefined && i.goals !== undefined)
            const spy = createTemporaryObject(spyComponent, t, { target: c })
            resumed.conv.goals = t.goals([true, false], [false, false])
            compare(spy.count, 0)
            compare(c.cheer, "")
        }
    }
    Component { id: talk; ConversationTest { } }
}
