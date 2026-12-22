import QtQuick
import QtTest
import Kante
import "tree.js" as Tree

// The head of the talk (/LF118/): the picture whole on the left, title, name and goals beside
// it (/LF119/); it follows mood and voice.
// Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    function stageFace() {
        return t.find(i => i.objectName === "stageFace")
    }
    function stage() {
        return t.find(i => i.objectName === "characterStage")
    }
    function picture() {
        return t.find(i => i.objectName === "stagePicture")
    }
    function head() {
        return t.find(i => i.objectName === "talkHead")
    }
    function chips() {
        return t.find(i => i.celebrate !== undefined && i.goals !== undefined)
    }
    function titles() {
        return Tree.findAll(t.page, i => i.pageTitle === true && i.visible && i.text === t.conv.title)
    }
    function name() {
        return t.find(i => i.objectName === "headName")
    }
    function goals(text) {
        return JSON.stringify([1, 2, 3, 4].map(n => ({ id: "g" + n, text: text, done: false, new: false, cheer: "" })))
    }
    // Longer than any goal of the scenarios.
    readonly property string longGoal: "Sag, dass Herr Kimura anscheinend umzieht (auf seinem Schreibtisch stehen Umzugskartons)."
    function touch() {
        return t.find(i => i.objectName === "stageTouch")
    }
    function talkAt(place) {
        t.conv.figure = JSON.stringify({ name: "Yamada", role: "Kasse", face: "kasse", place: place })
    }
    function lines(mood) {
        return JSON.stringify([{ who: "character", markup: "はじめまして。", mood: mood }])
    }

    TestCase {
        name: "FaceStage"
        when: windowShown

        // Tab through the page until the picture has the focus, at most once around.
        function tabToPicture() {
            const button = touch()
            // From the answer field, whatever a test before left the focus on.
            t.answerField().forceActiveFocus()
            for (let i = 0; i < 40 && !button.activeFocus; i++) {
                keyClick(Qt.Key_Tab)
            }
            return button.activeFocus
        }

        function init() {
            t.conv.figure = JSON.stringify({ name: "田中 · Tanaka", role: "Lehrer", face: "tanaka-sensei" })
            t.conv.turns = t.lines("neutral")
            t.conv.busy = false
            t.conv.talkState = KanteTalkButton.State.Ready
            t.conv.mouth = ""
            t.conv.placementAsk = false
            t.stage().windowActive = true
            t.page.width = t.width
            t.page.height = t.height
            t.conv.title = "An der Konbini"
            t.conv.goals = ""
            KanteStyle.motion = true
            t.conv.speechMissing = false
            t.conv.calls = []
        }

        function test_it_shows_the_live_face_with_name_and_role() {
            const face = t.stageFace()
            tryVerify(() => face.visible)
            verify(face.live)
            compare(face.face, "tanaka-sensei")
            compare(face.width, face.height)
            verify(t.find(i => i.text === "Lehrer" && i.visible) !== null, "no role")
        }

        function test_it_follows_the_newest_line_and_thinks_while_the_tutor_answers() {
            t.conv.turns = t.lines("happy")
            compare(t.stageFace().mood, "happy")
            t.conv.busy = true
            compare(t.stageFace().mood, "thinking")
        }

        function test_no_polling_where_the_face_may_not_move() {
            const stage = t.stage()
            stage.windowActive = false
            t.conv.calls = []
            t.conv.mouth = JSON.stringify({ amp: 0.6, open: 0.8, wide: 0.4, round: 0.1 })
            wait(100)
            compare(t.conv.count("pollMouth"), 0)
            stage.windowActive = true
            tryVerify(() => t.conv.count("pollMouth") > 1)
        }

        function test_its_mouth_follows_the_voice() {
            const face = t.stageFace()
            compare(face.speaking, false)
            compare(face.mouth.open, 0)
            t.conv.calls = []
            wait(100)
            compare(t.conv.count("pollMouth"), 0, "no polling while silent")
            t.conv.mouth = JSON.stringify({ amp: 0.6, open: 0.8, wide: 0.4, round: 0.1 })
            compare(face.speaking, true)
            compare(face.mouth.open, 0.8)
            tryVerify(() => t.conv.count("pollMouth") > 1)
            t.conv.mouth = ""
            compare(face.speaking, false)
            compare(face.mouth.open, 0)
        }

        // The picture's spot and the column beside it, in the head's coordinates.
        function rect(item) {
            const at = item.mapToItem(t.head(), 0, 0)
            return Qt.rect(at.x, at.y, item.width, item.height)
        }
        function sized(width, height) {
            t.page.width = width
            t.page.height = height
            tryCompare(t.head(), "width", width)
            wait(50)
        }

        function test_a_place_not_drawn_leaves_the_face_in_the_pictures_spot() {
            t.talkAt("cafe")
            sized(1000, 700)
            const face = t.stageFace()
            tryVerify(() => face.visible && face.width > KanteStyle.unit(150))
            compare(face.width, face.height)
            compare(rect(face).x, 0)
            compare(rect(face).y, 0)
            verify(!t.picture().visible)
            verify(t.find(i => i.objectName === "stagePlace") === null, "no flat picture")
            verify(rect(t.titles()[0]).x >= face.width)
            verify(t.head().height <= t.page.height / 2)
        }

        function test_the_picture_is_whole_data() {
            return [{ tag: "wide", width: 1000, height: 700, beside: true },
                    { tag: "low", width: 700, height: 520, beside: true },
                    { tag: "narrowest", width: 533, height: 700, beside: false },
                    { tag: "1000x700 at 160 %", width: 625, height: 437, beside: false }]
        }
        function test_the_picture_is_whole(data) {
            t.talkAt("konbini")
            t.conv.goals = t.goals("Sag, dass du keine Tüte brauchst.")
            sized(data.width, data.height)
            const picture = t.picture()
            tryVerify(() => picture.visible && picture.height > 0)
            compare(picture.width, 2 * picture.height)
            verify(picture.height <= data.height * 0.44, "too high: " + picture.height)
            const at = rect(picture)
            verify(at.x >= 0 && at.x + at.width <= data.width, "beyond the head: " + at.x)
            verify(at.y >= 0 && at.y + at.height <= t.head().height)
            verify(t.head().height <= data.height / 2, "head " + t.head().height)
            const title = rect(t.titles()[0])
            if (data.beside) {
                compare(at.x, 0)
                compare(at.y, 0)
                verify(picture.width <= data.width * 0.62)
                verify(title.x >= at.width, "title on the picture")
                verify(data.width - title.x >= KanteStyle.unit(200))
                // Name and role under the title, the buttons at the bottom of the column.
                verify(rect(t.name()).y >= title.y + title.height)
                const later = rect(t.button("Später weiter"))
                verify(later.x >= at.width && later.y + later.height <= t.head().height)
            } else {
                // The page's width, or less where that would be too high; then in the middle.
                compare(picture.height, Math.floor(Math.min(data.width / 2, data.height * 0.44)))
                fuzzyCompare(at.x + at.width / 2, data.width / 2, 1)
                compare(t.head().height, picture.height)
                verify(!inHead(t.titles()[0]), "title in the head")
            }
        }

        function inHead(item) {
            for (let i = item.parent; i; i = i.parent) {
                if (i === t.head()) return true
            }
            return false
        }

        function test_narrow_only_the_picture_stays_and_the_rest_starts_the_page() {
            t.talkAt("konbini")
            t.conv.goals = t.goals("Frag, was es kostet.")
            sized(533, 700)
            const picture = t.picture()
            tryVerify(() => picture.height === 266)
            compare(picture.width, 532)
            compare(t.head().height, 266)
            const parts = [t.titles()[0], t.name(), t.button("Später weiter"), t.chips()]
            compare(t.titles().length, 1)
            let below = t.head().height
            for (const part of parts) {
                verify(!inHead(part), "in the head: " + part)
                verify(part.visible)
                tryVerify(() => rect(part).y >= below, 1000, "order: " + part)
                below = rect(part).y + part.height
            }
            // From the picture the Tab key goes on to the buttons under it.
            t.touch().forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(t.button("Grammatik") === null || t.button("Grammatik").activeFocus)
            verify(t.button("Grammatik") !== null || t.button("Später weiter").activeFocus)
        }

        function test_narrow_the_face_stands_left_with_title_and_name() {
            t.talkAt("cafe")
            sized(533, 700)
            const face = t.stageFace()
            tryVerify(() => face.height === 210)
            compare(face.width, 210)
            compare(rect(face).x, 0)
            compare(rect(face).y, 0)
            verify(inHead(t.titles()[0]))
            verify(rect(t.titles()[0]).x >= face.width)
            verify(rect(t.name()).x >= face.width)
            verify(!inHead(t.button("Später weiter")))
            verify(t.head().height <= t.page.height / 2)
        }

        function test_name_and_role_stand_beside_a_drawn_place() {
            t.talkAt("konbini")
            sized(1000, 700)
            const stage = t.stage()
            compare(t.picture().who, "kasse")
            verify(!t.stageFace().visible)
            verify(t.find(i => i.objectName === "stageStrip") === null)
            tryVerify(() => t.find(i => i.text === "Kasse" && i.visible) !== null)
            t.conv.turns = t.lines("happy")
            compare(t.picture().mood, "happy")
            compare(stage.Accessible.name, "Yamada, Kasse, freut sich")
            verify(t.picture().Accessible.ignored)
        }

        function test_the_title_shows_once_also_when_the_placement_is_over() {
            t.talkAt("konbini")
            t.conv.goals = t.goals("Frag, was es kostet.")
            sized(1000, 700)
            compare(t.titles().length, 1)
            t.conv.placementAsk = true
            tryVerify(() => !t.picture().visible)
            compare(t.titles().length, 1)
            verify(!t.name().visible)
            verify(!t.chips().visible)
            verify(t.button("Später weiter") === null)
        }

        function test_goals_are_never_cut_off_data() {
            return [{ tag: "wide", width: 1000, height: 700 }, { tag: "very tall", width: 1000, height: 1400 },
                    { tag: "low", width: 700, height: 520 }, { tag: "narrowest", width: 533, height: 700 },
                    { tag: "1000x700 at 160 %", width: 625, height: 437 }]
        }
        function test_goals_are_never_cut_off(data) {
            t.talkAt("konbini")
            t.conv.goals = t.goals(t.longGoal)
            sized(data.width, data.height)
            const chips = t.chips()
            tryVerify(() => chips.visible && chips.width > 0 && chips.height > 0)
            const steps = () => Tree.findAll(chips, i => i.named !== undefined && i.signSize !== undefined)
            const labelOf = step => Tree.find(step, i => i.text !== undefined && i.text.toUpperCase().indexOf("KIMURA") >= 0)
            tryVerify(() => steps().length === 4 && steps().every(s => s.width > 0))
            // Every goal in words, one below the other; one too long for its line breaks. Which one
            // that is depends on the font, and the CI has another one.
            const broken = label => label.lineCount > 1
            const tooLong = label => label.implicitWidth > label.width
            tryVerify(() => steps().every(s => labelOf(s).visible && broken(labelOf(s)) === tooLong(labelOf(s))), 1000, "a goal without its text")
            let below = 0
            for (const step of steps()) {
                const label = labelOf(step)
                const at = step.mapToItem(chips, 0, 0)
                compare(at.x, 0)
                verify(at.y >= below, "steps overlap")
                below = at.y + step.height
                compare(step.width, chips.width)
                verify(!label.truncated && label.x + label.width <= step.width, "label cut")
                verify(label.y + label.height <= step.height, "label too high")
            }
            tryVerify(() => chips.height >= below)
            // Inside their parent, so nothing overlaps what follows.
            tryVerify(() => chips.parent.height >= chips.height)
            verify(t.head().height <= data.height / 2, "head " + t.head().height)
        }

        function test_goals_leave_a_head_too_low_for_them() {
            t.talkAt("konbini")
            t.conv.goals = t.goals(t.longGoal)
            sized(1000, 1400)
            tryVerify(() => inHead(t.chips()))
            sized(1000, 360)
            tryVerify(() => !inHead(t.chips()))
            verify(t.chips().visible)
            compare(t.titles().length, 1)
        }

        function test_the_picture_moves_only_where_it_may_data() {
            return [{ tag: "inactive window" }, { tag: "motion off" }, { tag: "hidden" }]
        }
        function test_the_picture_moves_only_where_it_may(data) {
            t.talkAt("konbini")
            const stage = t.stage()
            const picture = t.picture()
            tryVerify(() => picture.frames > 2)
            verify(picture.moving)
            t.conv.mouth = JSON.stringify({ amp: 0.6, open: 0.8, wide: 0.4, round: 0.1 })
            fuzzyCompare(picture.mouth.y, 0.8, 0.001)
            tryVerify(() => t.conv.count("pollMouth") > 1)
            if (data.tag === "inactive window") {
                stage.windowActive = false
            } else if (data.tag === "motion off") {
                KanteStyle.motion = false
            } else {
                t.conv.placementAsk = true
            }
            tryVerify(() => !picture.moving)
            // The mouth rests.
            compare(picture.mouth.y, 0)
            const frames = picture.frames
            t.conv.calls = []
            wait(150)
            compare(picture.frames, frames)
            compare(t.conv.count("pollMouth"), 0)
        }

        function test_tab_reaches_the_picture_and_shows_the_focus() {
            t.talkAt("konbini")
            const button = t.touch()
            tryVerify(() => button.width > 0 && button.visible)
            const ring = t.find(i => i.objectName === "stageFocus")
            t.answerField().forceActiveFocus()
            verify(!ring.visible, "no ring without focus")
            verify(tabToPicture(), "Tab does not reach the picture")
            verify(button.visualFocus)
            verify(ring.visible)
            // Inside the picture, where the page does not clip it.
            compare(ring.width, t.picture().width)
            compare(ring.height, t.picture().height)
            // Drawn, not only there: the cyan stroke at the left edge.
            const at = button.mapToItem(t, 1, button.height / 2)
            // A picture has 256 steps per channel, the style's colour more.
            const drawn = c => Qt.rgba(...[c.r, c.g, c.b].map(v => Math.round(v * 255) / 255), 1)
            tryVerify(() => Qt.colorEqual(grabImage(t).pixel(at.x, at.y), drawn(KanteStyle.focusColor)))
            compare(button.Accessible.name, "Bild berühren")
            t.page.lang = "en"
            compare(button.Accessible.name, "Touch the picture")
            t.page.lang = "de"
        }

        function test_enter_and_space_touch_the_next_surprise() {
            t.talkAt("konbini")
            // Without speech the space bar is free; with it the page talks, see below.
            t.conv.speechMissing = true
            const picture = t.picture()
            tryVerify(() => picture.width > 0 && picture.visible)
            verify(tabToPicture())
            picture.pokes = []
            picture.nexts = 0
            keyClick(Qt.Key_Space)
            compare(picture.nexts, 1)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Enter)
            compare(picture.nexts, 3)
            compare(picture.pokes.length, 0)
        }

        // /LF100/: the space bar talks wherever the focus is, as on every button of the page.
        function test_the_space_bar_still_talks_from_the_picture() {
            t.talkAt("konbini")
            const picture = t.picture()
            tryVerify(() => picture.width > 0 && picture.visible)
            verify(tabToPicture())
            picture.nexts = 0
            keyClick(Qt.Key_Space)
            compare(t.conv.count("startTalk"), 1)
            compare(picture.nexts, 0)
        }

        function test_a_click_touches_the_clicked_spot_also_after_a_key() {
            t.talkAt("konbini")
            const picture = t.picture()
            tryVerify(() => picture.width > 0 && picture.visible)
            picture.pokes = []
            picture.nexts = 0
            mouseClick(picture, 30, 20)
            compare(picture.pokes, [[30, 20]])
            keyClick(Qt.Key_Return)
            mouseClick(picture, 40, 25)
            compare(picture.pokes, [[30, 20], [40, 25]])
            compare(picture.nexts, 1)
            // A screen reader presses without a pointer: the next surprise, not the last spot.
            t.touch().clicked()
            compare(picture.nexts, 2)
            compare(picture.pokes.length, 2)
        }

        function test_a_face_alone_is_no_tab_stop() {
            t.talkAt("cafe")
            verify(!t.touch().visible)
            verify(!tabToPicture())
        }

        // Its surprises could not run their course.
        function test_a_still_picture_is_no_button() {
            t.talkAt("konbini")
            verify(t.touch().enabled)
            KanteStyle.motion = false
            tryVerify(() => !t.touch().enabled)
            verify(!tabToPicture())
        }

        function test_no_face_or_a_placement_result_hides_it() {
            const face = t.stageFace()
            t.conv.placementAsk = true
            tryVerify(() => !face.visible)
            t.conv.placementAsk = false
            t.conv.figure = JSON.stringify({ name: "Figur", role: "", face: "" })
            tryVerify(() => !face.visible)
        }
    }
}
