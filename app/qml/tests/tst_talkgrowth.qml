import QtQuick
import QtTest

// A talk with many turns must not get slower with each turn (polish P-1): a new turn, or a
// change to the last one, builds no earlier line again. A line whose item is rebuilt on each
// change costs time and memory that grow with the length of the talk.
// Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    function turn(i) {
        return {
            who: i % 2 === 0 ? "character" : "learner",
            text: "コーヒーが好きです。",
            markup: "コーヒーが好きです。",
            corrections: [],
            typed: true
        }
    }

    function talk(n) {
        const turns = []
        for (let i = 0; i < n; ++i) {
            turns.push(turn(i))
        }
        return turns
    }

    function lines() {
        const out = []
        t.find(i => { if (i.rubyLine !== undefined) { out.push(i) } return false })
        return out
    }

    TestCase {
        name: "TalkGrowth"
        when: windowShown

        function test_a_new_turn_keeps_the_earlier_lines() {
            const turns = t.talk(6)
            t.conv.turns = JSON.stringify(turns)
            wait(50)
            const before = t.lines()
            compare(before.length, 6)

            // The way a turn goes: it is added, its answer is pending, then it is filled.
            turns.push(t.turn(6))
            t.conv.turns = JSON.stringify(turns)
            turns[6].pending = true
            t.conv.turns = JSON.stringify(turns)
            delete turns[6].pending
            t.conv.turns = JSON.stringify(turns)
            wait(50)

            const after = t.lines()
            compare(after.length, 7)
            for (let i = 0; i < before.length; ++i) {
                verify(before[i] === after[i], "line " + i + " was built again")
            }
        }

        // A placement stage starts the log again: the surplus rows must not read turns
        // that are gone.
        function test_a_shorter_talk_reads_no_missing_turn() {
            const turns = t.talk(2)
            t.conv.turns = JSON.stringify(turns)
            wait(50)
            failOnWarning(/TypeError|Cannot read/)
            t.conv.turns = JSON.stringify(turns.slice(0, 1))
            wait(50)
            compare(t.lines().length, 1)
        }
    }
}
