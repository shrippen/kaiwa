import QtQuick
import QtTest
import Kante
import ".."

// The face item (/LF118/): what it hands to the portrait, and that it moves only where it may.
// The drawing itself is tried in Rust (app/src/pixel). Run: tools/qml-tests.sh.
Item {
    id: root
    width: 200
    height: 200

    Component {
        id: faceItem
        Face { width: 200; height: 200 }
    }

    TestCase {
        name: "FaceDrawing"
        when: windowShown

        readonly property var open: ({ amp: 1, open: 1, wide: 0.5, round: 0 })

        function init() {
            KanteStyle.kind = KanteStyle.Kind.Kante
            KanteStyle.motion = true
        }
        function cleanupTestCase() {
            KanteStyle.kind = KanteStyle.Kind.System
        }

        function make(properties) {
            return createTemporaryObject(faceItem, root, properties)
        }

        function test_character_and_mood_reach_the_portrait() {
            const face = make({ face: "yui" })
            const portrait = findChild(face, "portrait")
            compare(portrait.who, "yui")
            compare(portrait.mood, "neutral")
            face.mood = "happy"
            compare(portrait.mood, "happy")
            verify(!face.visible || portrait.width === face.width)
        }

        function test_no_face_draws_nothing() {
            verify(!make({ face: "" }).visible)
        }

        function test_a_still_face_does_not_move() {
            const face = make({ face: "kenta" })
            face.windowActive = true
            face.mouth = open
            verify(!face.animating)
            const portrait = findChild(face, "portrait")
            verify(!portrait.moving)
            compare(portrait.mouth.y, 0)
        }

        // Kante's own animations stop in the System style; a living face does not.
        function test_a_live_face_moves_in_both_styles_data() {
            return [{ tag: "Kante", kind: KanteStyle.Kind.Kante }, { tag: "System", kind: KanteStyle.Kind.System }]
        }
        function test_a_live_face_moves_in_both_styles(data) {
            KanteStyle.kind = data.kind
            const face = make({ face: "kenta", live: true })
            face.windowActive = true
            face.mouth = open
            const portrait = findChild(face, "portrait")
            verify(portrait.moving)
            compare(portrait.mouth.y, 1)
            KanteStyle.motion = false
            verify(!portrait.moving)
        }

        function test_no_movement_where_nothing_may_move_data() {
            return [{ tag: "motion off" }, { tag: "inactive window" }, { tag: "hidden" }]
        }
        function test_no_movement_where_nothing_may_move(data) {
            const face = make({ face: "kenta", live: true })
            face.windowActive = true
            if (data.tag === "motion off") {
                KanteStyle.motion = false
            } else if (data.tag === "inactive window") {
                face.windowActive = false
            } else {
                face.visible = false
            }
            const portrait = findChild(face, "portrait")
            face.mouth = open
            face.mood = "thinking"
            verify(!portrait.moving)
            // The mouth rests, the mood is there at once.
            compare(portrait.mouth.y, 0)
            compare(portrait.mood, "thinking")
        }
    }
}
