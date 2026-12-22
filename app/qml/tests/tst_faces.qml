import QtQuick
import QtTest

// A character with a face (/LF118/, D-5): the still head of its line shows the face, name and role,
// the face follows the mood the backend put on the line, and the learner's line has no head.
// Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    readonly property string figure: JSON.stringify({ name: "田中 · Tanaka", role: "Lehrer", face: "tanaka-sensei" })

    function turns(mood) {
        return JSON.stringify([
            { who: "character", markup: "はじめまして。", mood: mood },
            { who: "learner", text: "はい。", typed: true, corrections: [] }
        ])
    }
    function heads() {
        const out = []
        t.find(i => { if (i.figure !== undefined && i.entry !== undefined && i.visible) { out.push(i) } return false })
        return out
    }
    function faces() {
        const out = []
        t.find(i => { if (i.face !== undefined && i.mood !== undefined && i.moodText !== undefined && i.live === false && i.visible) { out.push(i) } return false })
        return out
    }

    TestCase {
        name: "Faces"
        when: windowShown

        function test_1_the_line_head_shows_face_name_and_role() {
            t.conv.figure = t.figure
            t.conv.turns = t.turns("neutral")
            wait(50)
            compare(t.heads().length, 1, "one head, for the character's line only")
            const head = t.heads()[0]
            compare(head.who.name, "田中 · Tanaka")
            verify(t.find(i => i.text === "田中 · Tanaka" && i.visible) !== null, "no name")
            verify(t.find(i => i.text === "Lehrer" && i.visible) !== null, "no role")
            const face = t.faces()[0]
            compare(face.face, "tanaka-sensei")
            const portrait = findChild(face, "portrait")
            compare(portrait.who, "tanaka-sensei")
            verify(!portrait.moving, "a line's head is still")
        }

        function test_2_the_face_follows_the_mood_of_the_line() {
            t.conv.figure = t.figure
            t.conv.turns = t.turns("happy")
            wait(50)
            compare(t.faces()[0].mood, "happy")
            compare(findChild(t.faces()[0], "portrait").mood, "happy")
            t.conv.turns = t.turns("thinking")
            wait(50)
            compare(t.faces()[0].mood, "thinking")
            compare(t.heads()[0].Accessible.name, "田中 · Tanaka, Lehrer, denkt nach")
        }

        function test_3_screen_readers_skip_the_image() {
            t.conv.figure = t.figure
            t.conv.turns = t.turns("neutral")
            wait(50)
            verify(t.faces()[0].Accessible.ignored)
        }

        function test_4_no_face_draws_nothing() {
            t.conv.figure = JSON.stringify({ name: "Figur", role: "", face: "" })
            t.conv.turns = t.turns("neutral")
            wait(50)
            compare(t.faces().length, 0)
            verify(t.find(i => i.text === "Figur" && i.visible) !== null, "the name stays")
        }
    }
}
