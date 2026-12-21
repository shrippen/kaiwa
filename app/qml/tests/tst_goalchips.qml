import QtQuick
import QtTest
import Kante

// A goal reached in the talk (/LF124/, F-3): it turns green and pulses once, the character
// answers with the word the backend sent, and a short tone is asked for. Without motion no
// pulse and no tone. Goals there from the start are not celebrated.
// Run: tools/qml-tests.sh (needs Qt 6 with QtTest and Kirigami).
ConversationTest {
    id: t

    function goals(done) {
        return JSON.stringify([
            { id: "name", text: "Sag deinen Namen.", done: done >= 1, cheer: "いいですね！" },
            { id: "origin", text: "Sag, woher du kommst.", done: done >= 2, cheer: "いいですね！" }
        ])
    }
    function chips() {
        return t.find(i => i.pulses !== undefined && i.goals !== undefined)
    }

    TestCase {
        name: "GoalChips"
        when: windowShown

        function test_1_a_goal_reached_pulses_once_and_the_character_answers() {
            KanteStyle.motion = true
            t.conv.goals = t.goals(0)
            compare(chips().pulses, 0, "nothing at the start")
            compare(chips().cheer, "")
            t.conv.goals = t.goals(1)
            compare(chips().pulses, 1)
            compare(t.conv.count("chime"), 1)
            compare(chips().cheer, "いいですね！")
            verify(t.find(i => i.text === "いいですね！" && i.visible) !== null, "no bubble")
            // The same goals again (every turn sends them) change nothing.
            t.conv.goals = t.goals(1)
            compare(chips().pulses, 1)
            compare(t.conv.count("chime"), 1)
        }

        function test_2_without_motion_no_pulse_and_no_tone_but_the_word() {
            KanteStyle.motion = false
            t.conv.goals = t.goals(1)
            t.conv.goals = t.goals(2)
            compare(chips().pulses, 1, "no new pulse")
            compare(t.conv.count("chime"), 1, "no new tone")
            verify(t.find(i => i.text === "いいですね！" && i.visible) !== null, "the word stays")
            KanteStyle.motion = true
        }

        function test_3_goals_there_from_the_start_are_not_celebrated() {
            const resumed = createTemporaryObject(talk, t, { width: t.width, height: t.height })
            resumed.conv.goals = t.goals(1)
            compare(resumed.find(i => i.pulses !== undefined && i.goals !== undefined).pulses, 0)
            compare(resumed.conv.count("chime"), 0)
        }
    }
    Component { id: talk; ConversationTest { } }
}
