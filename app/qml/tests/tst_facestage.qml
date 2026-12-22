import QtQuick
import QtTest
import Kante
import "tree.js" as Tree

// The character large above the talk (/LF118/): it follows mood and voice, and the look chosen
// in the settings calls through to the profile. Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    PageWindow { id: pages }
    Component { id: appObject; AppObject { } }

    function stageFace() {
        return t.find(i => i.objectName === "stageFace")
    }
    function lines(mood) {
        return JSON.stringify([{ who: "character", markup: "はじめまして。", mood: mood }])
    }

    TestCase {
        name: "FaceStage"
        when: windowShown

        function init() {
            t.conv.figure = JSON.stringify({ name: "田中 · Tanaka", role: "Lehrer", face: "tanaka-sensei" })
            t.conv.turns = t.lines("neutral")
            t.conv.busy = false
            t.conv.talkState = KanteTalkButton.State.Ready
            t.conv.mouth = ""
            t.conv.faceLook = "pixel"
            t.conv.placementAsk = false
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
            const face = t.stageFace()
            face.windowActive = false
            t.conv.calls = []
            t.conv.mouth = JSON.stringify({ amp: 0.6, open: 0.8, wide: 0.4, round: 0.1 })
            wait(100)
            compare(t.conv.count("pollMouth"), 0)
            face.windowActive = true
            tryVerify(() => t.conv.count("pollMouth") > 1)
        }

        function test_its_mouth_follows_the_voice() {
            const face = t.stageFace()
            face.windowActive = true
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

        function test_the_place_stands_beside_it_on_a_wide_page() {
            t.conv.figure = JSON.stringify({ name: "Yamada", role: "", face: "tanaka-sensei", place: "konbini" })
            const stage = t.stageFace().parent
            const place = t.find(i => i.objectName === "stagePlace")
            stage.pageWidth = KanteStyle.unit(560)
            tryVerify(() => place.visible)
            compare(String(place.source), "qrc:/kaiwa/places/konbini.svg")
            tryCompare(place, "height", t.stageFace().height)
            verify(place.Accessible.ignored)
            stage.pageWidth = KanteStyle.unit(559)
            verify(!place.visible, "narrow")
            stage.pageWidth = KanteStyle.unit(560)
            t.conv.figure = JSON.stringify({ name: "Figur", role: "", face: "tanaka-sensei", place: "" })
            verify(!place.visible, "no place")
        }

        function test_it_takes_the_look_of_the_settings() {
            compare(t.stageFace().look, "pixel")
            t.conv.faceLook = "neon"
            compare(t.stageFace().look, "neon")
        }

        function test_no_face_or_a_placement_result_hides_it() {
            const face = t.stageFace()
            t.conv.placementAsk = true
            tryVerify(() => !face.visible)
            t.conv.placementAsk = false
            t.conv.figure = JSON.stringify({ name: "Figur", role: "", face: "" })
            tryVerify(() => !face.visible)
        }

        function test_the_setting_calls_through() {
            const kaiwa = createTemporaryObject(appObject, t, { profile: JSON.stringify({ goal: {}, faceLook: "neon" }) })
            const page = createTemporaryObject(pages.settings, t, { kaiwa: kaiwa, width: t.width, height: t.height })
            const choice = Tree.find(page, i => i.objectName === "faceLook")
            verify(choice !== null, "no choice")
            compare(choice.currentIndex, 1)
            choice.activated(0)
            compare(kaiwa.last("setSetting"), ["faceLook", "pixel"])
        }
    }
}
