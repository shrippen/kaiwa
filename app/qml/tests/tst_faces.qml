import QtQuick
import QtTest

// A character with a face (/LF118/, D-5): the head of its line shows the face, name and role,
// the face follows the mood the backend put on the line, the learner's line has no head, and
// the goal cheer shows the face too. Run: tools/qml-tests.sh.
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
        t.find(i => { if (i.face !== undefined && i.mood !== undefined && i.moodText !== undefined && i.visible) { out.push(i) } return false })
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
            verify(face.source.toString().endsWith("faces/tanaka-sensei-neutral.svg"), face.source)
        }

        function test_2_the_face_follows_the_mood_of_the_line() {
            t.conv.figure = t.figure
            t.conv.turns = t.turns("happy")
            wait(50)
            compare(t.faces()[0].mood, "happy")
            verify(t.faces()[0].source.toString().endsWith("tanaka-sensei-happy.svg"))
            t.conv.turns = t.turns("thinking")
            wait(50)
            compare(t.faces()[0].mood, "thinking")
            compare(t.heads()[0].Accessible.name, "田中 · Tanaka, Lehrer, denkt nach")
        }

        function test_3_the_face_has_a_name_or_is_ignored() {
            const face = Qt.createQmlObject('import QtQuick; import ".."; Face { face: "kenta"; label: "Kenta"; lang: "en"; mood: "happy" }', t)
            compare(face.Accessible.name, "Kenta, happy")
            verify(!face.Accessible.ignored)
            face.named = false
            verify(face.Accessible.ignored)
            face.destroy()
        }

        function test_4_no_face_draws_nothing() {
            t.conv.figure = JSON.stringify({ name: "Figur", role: "", face: "" })
            t.conv.turns = t.turns("neutral")
            wait(50)
            compare(t.faces().length, 0)
            verify(t.find(i => i.text === "Figur" && i.visible) !== null, "the name stays")
        }

        function test_5_the_cheer_has_the_face_too() {
            t.conv.figure = t.figure
            t.conv.goals = JSON.stringify([{ id: "a", text: "A", done: false, cheer: "いいですね！" }])
            t.conv.goals = JSON.stringify([{ id: "a", text: "A", done: true, cheer: "いいですね！" }])
            wait(50)
            // The line's own face is neutral here, so a happy face is the cheer's.
            const happy = t.faces().filter(f => f.mood === "happy")
            compare(happy.length, 1)
            compare(happy[0].face, "tanaka-sensei")
            const cheerFace = happy[0]
            verify(cheerFace !== null, "no face in the cheer")
        }
    }
}
