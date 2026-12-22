import QtQuick
import QtTest
import Kante
import ".."

// The drawn faces (/LF118/): both looks draw every character, two differ, mouth and mood
// change the picture, and no timer runs where nothing may move. Run: tools/qml-tests.sh.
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
        // The colours along the height of the eyes: a ground alone has one or two there.
        function eyeRowColours(face) {
            const image = grabImage(face)
            const seen = new Set()
            for (let x = 0; x < image.width; x += 2) {
                seen.add(String(image.pixel(x, image.height * 0.47)))
            }
            return seen.size
        }
        function mouthRegion(face) {
            const image = grabImage(face)
            const dots = []
            for (let y = image.height * 0.57; y < image.height * 0.72; y += 2) {
                for (let x = image.width * 0.38; x < image.width * 0.62; x += 2) {
                    dots.push(String(image.pixel(x, y)))
                }
            }
            return dots.join()
        }

        function test_every_character_draws_and_differs_from_the_one_before_data() {
            return [{ tag: "pixel" }, { tag: "neon" }]
        }
        function test_every_character_draws_and_differs_from_the_one_before(data) {
            const face = make({ look: data.tag })
            const ids = face.castIds()
            compare(ids.length, 38)
            let before = null
            for (const id of ids) {
                face.face = id
                tryVerify(() => eyeRowColours(face) >= 4 && (before === null || !grabImage(face).equals(before)), 5000, id)
                before = grabImage(face)
            }
        }

        function test_the_mouth_opens_with_the_voice_data() {
            return [{ tag: "pixel" }, { tag: "neon" }]
        }
        function test_the_mouth_opens_with_the_voice(data) {
            const face = make({ look: data.tag, face: "tanaka-sensei" })
            tryVerify(() => eyeRowColours(face) >= 4)
            const shut = mouthRegion(face)
            face.mouth = { amp: 0, open: 1, wide: 0.5, round: 0 }
            tryVerify(() => mouthRegion(face) !== shut)
        }

        // Hard dots in few colours: a portrait left smooth has hundreds of blended tones.
        function test_the_pixel_portrait_keeps_to_its_colours() {
            const face = make({ face: "okada" })
            tryVerify(() => eyeRowColours(face) >= 4)
            wait(100)
            const image = grabImage(face)
            const seen = new Set()
            for (let y = 1; y < image.height; y += 4) {
                for (let x = 1; x < image.width; x += 4) {
                    seen.add(String(image.pixel(x, y)))
                }
            }
            verify(seen.size <= 45, seen.size + " colours")
        }

        function test_the_mood_changes_the_picture() {
            const face = make({ face: "yui" })
            tryVerify(() => eyeRowColours(face) >= 4)
            const neutral = grabImage(face)
            face.mood = "happy"
            tryVerify(() => !grabImage(face).equals(neutral))
        }

        function test_the_slow_portrait_is_not_drawn_again_for_the_mouth() {
            const face = make({ face: "yui" })
            tryVerify(() => eyeRowColours(face) >= 4)
            const portrait = findChild(face, "portrait")
            const spy = createTemporaryQmlObject("import QtTest; SignalSpy { signalName: 'painted' }", root)
            spy.target = portrait
            const shut = mouthRegion(face)
            face.mouth = { amp: 0, open: 1, wide: 0.5, round: 0 }
            tryVerify(() => mouthRegion(face) !== shut)
            compare(spy.count, 0)
        }

        function test_a_still_face_runs_no_timer() {
            const face = make({ face: "kenta" })
            face.windowActive = true
            face.speaking = true
            face.mood = "happy"
            verify(!face.ticking)
            verify(!face.waiting)
        }

        function test_a_live_face_moves_for_a_second_then_waits_for_the_blink() {
            const face = make({ face: "kenta", live: true })
            face.windowActive = true
            verify(face.ticking)
            verify(face.waiting)
            tryVerify(() => !face.ticking, 3000)
            verify(face.waiting)
            face.speaking = true
            verify(face.ticking)
            wait(1500)
            verify(face.ticking, "frames while the voice speaks")
            face.speaking = false
            tryVerify(() => !face.ticking, 3000)
        }

        // Kante's own animations stop in the System style; a living face does not.
        function test_a_live_face_moves_in_both_styles_data() {
            return [{ tag: "Kante", kind: KanteStyle.Kind.Kante }, { tag: "System", kind: KanteStyle.Kind.System }]
        }
        function test_a_live_face_moves_in_both_styles(data) {
            KanteStyle.kind = data.kind
            const face = make({ face: "kenta", live: true })
            face.windowActive = true
            face.speaking = true
            verify(face.ticking)
            KanteStyle.motion = false
            verify(!face.ticking)
        }

        function test_no_timer_where_nothing_may_move_data() {
            return [{ tag: "motion off" }, { tag: "inactive window" }, { tag: "hidden" }]
        }
        function test_no_timer_where_nothing_may_move(data) {
            const face = make({ face: "kenta", live: true })
            face.windowActive = true
            if (data.tag === "motion off") {
                KanteStyle.motion = false
            } else if (data.tag === "inactive window") {
                face.windowActive = false
            } else {
                face.visible = false
            }
            verify(!face.ticking)
            verify(!face.waiting)
            face.speaking = true
            face.mouth = { amp: 1, open: 1, wide: 0.5, round: 0 }
            face.mood = "thinking"
            verify(!face.ticking)
            verify(!face.waiting)
            // The mouth rests, the mood is there at once.
            compare(face.rig.open, 0)
            compare(face.rig.knit, 1)
        }
    }
}
