import QtQuick
import QtTest
import Kante

// The character large above the talk (/LF118/): it follows mood and voice; where the place is
// drawn (/LF119/) it stands in one wide picture.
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
    function strip() {
        return t.find(i => i.objectName === "stageStrip")
    }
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
            t.stage().pageHeight = Qt.binding(() => t.page.height)
            t.stage().pageWidth = Qt.binding(() => t.page.width)
            KanteStyle.motion = true
            t.conv.speechMissing = false
            t.conv.calls = []
        }

        function test_it_shows_the_live_face_with_name_and_role() {
            const face = t.stageFace()
            tryVerify(() => face.visible)
            verify(face.live)
            compare(face.face, "tanaka-sensei")
            // The test window is low: the small stage.
            compare(face.width, KanteStyle.unit(64))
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

        function test_a_place_not_drawn_stands_beside_the_face_on_a_wide_page() {
            t.talkAt("cafe")
            const stage = t.stage()
            const place = t.find(i => i.objectName === "stagePlace")
            verify(!t.picture().visible, "no wide picture")
            stage.pageWidth = KanteStyle.unit(560)
            tryVerify(() => place.visible)
            compare(String(place.source), "qrc:/kaiwa/places/cafe.svg")
            tryCompare(place, "height", t.stageFace().height)
            verify(place.Accessible.ignored)
            stage.pageWidth = KanteStyle.unit(559)
            verify(!place.visible, "narrow")
            stage.pageWidth = KanteStyle.unit(560)
            t.talkAt("")
            verify(!place.visible, "no place")
        }

        function test_a_drawn_place_takes_the_page_width_with_the_character_in_it() {
            t.talkAt("konbini")
            const stage = t.stage()
            const picture = t.picture()
            tryVerify(() => picture.visible)
            verify(!t.stageFace().visible, "the face alone is gone")
            verify(!t.find(i => i.objectName === "stagePlace").visible)
            compare(picture.who, "kasse")
            compare(stage.width, t.page.width)
            verify(t.find(i => i.text === "Kasse" && i.visible) !== null, "no role")
            t.conv.turns = t.lines("happy")
            compare(picture.mood, "happy")
            compare(stage.Accessible.name, "Yamada, Kasse, freut sich")
            verify(picture.Accessible.ignored)
        }

        function test_the_picture_is_flat_on_a_low_page_and_never_cuts_the_face_data() {
            return [{ tag: "tall page", pageHeight: 2000 }, { tag: "low page", pageHeight: 400 }]
        }
        function test_the_picture_is_flat_on_a_low_page_and_never_cuts_the_face(data) {
            t.talkAt("konbini")
            const stage = t.stage()
            const picture = t.picture()
            stage.pageHeight = data.pageHeight
            // The page's width first: the margins of a face alone go with the wide picture.
            tryCompare(stage, "width", t.page.width)
            tryCompare(picture, "height", Math.floor(Math.min(stage.width / 3, data.pageHeight * 0.36)))
            tryCompare(stage, "height", picture.height)
            verify(picture.width <= stage.width)
            // The face takes 66 of the 240 dots' width.
            verify(picture.height * 240 >= picture.width * 66, picture.width + " x " + picture.height)
        }

        function test_name_and_role_keep_off_the_face() {
            t.talkAt("konbini")
            const picture = t.picture()
            const strip = t.strip()
            tryVerify(() => strip.width > 0)
            // The face ends at dot 86 of 240.
            verify(strip.x >= picture.width * 86 / 240, strip.x + " of " + picture.width)
            compare(strip.y + strip.height, picture.height)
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
            tryVerify(() => Qt.colorEqual(grabImage(t).pixel(at.x, at.y), KanteStyle.focusColor))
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
