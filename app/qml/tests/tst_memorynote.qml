import QtQuick
import QtTest

// /LF123/: under the character's opening a small note says which keyword it remembers and
// from which talk; no note when the log carries none, and none under other lines. Run:
// tools/qml-tests.sh.
ConversationTest {
    id: t

    function note() {
        return t.find(i => typeof i.text === "string" && i.text.indexOf("erinnert sich") === 0 && i.visible)
    }

    function opening(memory) {
        const line = { who: "character", markup: "{田中|たなか}です。", corrections: [] }
        if (memory !== undefined) {
            line.memory = memory
        }
        return line
    }

    TestCase {
        name: "MemoryNote"
        when: windowShown

        function test_the_opening_names_the_keyword_and_its_talk() {
            t.conv.turns = JSON.stringify([t.opening({ keyword: "コーヒー", date: "18.12." })])
            wait(50)
            const note = t.note()
            verify(note !== null, "no note")
            compare(note.text, "erinnert sich: コーヒー (Gespräch vom 18.12.)")
        }

        function test_no_memory_no_note() {
            t.conv.turns = JSON.stringify([t.opening()])
            wait(50)
            compare(t.note(), null)
        }

        function test_only_the_opening_carries_it() {
            const later = { who: "character", markup: "そうですか。", corrections: [], memory: { keyword: "ビール", date: "1.1." } }
            t.conv.turns = JSON.stringify([t.opening(), later])
            wait(50)
            compare(t.note(), null)
        }
    }
}
