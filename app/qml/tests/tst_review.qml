import QtQuick
import QtTest
import org.shrippen.kaiwa
import "tree.js" as Tree

// The review page (ReviewPage.qml, /LF230/, D-7): the round shows how far it is, a finished
// round shows its result with two ways on. The counts come from the view (`reviewRound`).
// Run: tools/qml-tests.sh.
Item {
    id: root
    width: 900
    height: 900

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }
    Hearing { id: shared }

    readonly property var item: ({ text: "{学校|がっこう}", markup: "{学校|がっこう}", voice: "jf_tebukuro", kind: "word", unit: "n5-01", reps: 0, fromMistake: false, fromLookup: false, cue: null, practises: "" })
    readonly property var today: ({ next: { id: "n5-03-a", title: "Im Unterricht" } })

    TestCase {
        name: "ReviewPage"
        when: windowShown

        function page(round, items) {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.today = JSON.stringify(root.today)
            kaiwa.review = JSON.stringify(items)
            kaiwa.reviewRound = JSON.stringify(round)
            return createTemporaryObject(appWindow.review, root, { kaiwa: kaiwa, hearing: shared, width: root.width, height: root.height })
        }

        function button(item, text) {
            return Tree.find(item, n => n.hasOwnProperty("emphasis") && n.visible && n.text === text)
        }

        function byName(item, name) {
            return Tree.find(item, n => n.objectName === name)
        }

        function test_listening_says_the_item_with_its_voice() {
            const p = page({ done: 0, right: 0, left: 1, total: 1, finished: false }, [root.item])
            byName(p, "listen").clicked()
            const stub = shared
            compare(stub.calls, [["{学校|がっこう}", "jf_tebukuro"]])
        }

        function test_a_round_under_way_shows_where_it_is() {
            const p = page({ done: 2, right: 2, left: 5, total: 7, finished: false }, [root.item])
            const text = byName(p, "progressText")
            verify(text)
            verify(text.visible)
            compare(text.text, "3 von 7")
            verify(!byName(p, "result").visible)
        }

        function test_a_finished_round_shows_its_result_and_two_ways_on() {
            const p = page({ done: 7, right: 6, left: 0, total: 7, finished: true }, [])
            const result = byName(p, "result")
            verify(result.visible)
            compare(byName(p, "resultFigure").value, "6 von 7")
            compare(byName(p, "resultFigure").label, "ohne Hilfe gewusst")
            verify(!byName(p, "progress").visible)

            const shown = []
            p.showTab.connect(i => shown.push(i))
            const talks = []
            p.startTalk.connect(s => talks.push(s))
            byName(p, "backToday").clicked()
            byName(p, "startTalk").clicked()
            compare(shown, ["start"])
            compare(talks, ["n5-03-a"])
            compare(p.kaiwa.count("openReview"), 2)
        }

        function test_nothing_due_and_no_round_is_the_empty_state() {
            const p = page({ done: 0, right: 0, left: 0, total: 0, finished: false }, [])
            verify(!byName(p, "result").visible)
            verify(!byName(p, "progress").visible)
        }

        function test_the_meaning_waits_behind_show_answer() {
            const withMeaning = Object.assign({}, root.item, { meaning: "Schule" })
            const p = page({ done: 0, right: 0, left: 1, total: 1, finished: false }, [withMeaning])
            verify(byName(p, "asked").visible)
            verify(!byName(p, "meaning").visible)
            verify(!button(p, "Ging gut"))
            byName(p, "showAnswer").clicked()
            verify(byName(p, "meaning").visible)
            compare(byName(p, "meaning").text, "Schule")
            verify(button(p, "Ging gut"))
        }

        function test_a_word_without_a_meaning_shows_its_answer_row_at_once() {
            const p = page({ done: 0, right: 0, left: 1, total: 1, finished: false }, [root.item])
            verify(!byName(p, "showAnswer").visible)
            verify(button(p, "Ging gut"))
        }

        readonly property var yamada: ({ name: "山田 · Yamada", role: "Kasse", face: "kasse", place: "konbini" })
        readonly property var round: ({ done: 0, right: 0, left: 2, total: 2, finished: false })

        function cued(figure) {
            return Object.assign({}, root.item, { text: "お願いします", cue: "いらっしゃいませ！", figure: figure })
        }

        function texts(item) {
            const all = []
            Tree.find(item, n => { if (n.visible && typeof n.text === "string") { all.push(n.text) } return false })
            return all
        }

        function test_a_mini_talk_meets_the_figure_in_its_place() {
            const p = page(round, [cued(yamada)])
            p.windowActive = true
            const stage = byName(p, "reviewStage")
            const picture = byName(p, "reviewPicture")
            tryVerify(() => picture.height > 0)
            verify(stage.visible)
            compare(picture.place, "konbini")
            compare(picture.who, "kasse")
            compare(picture.width, 2 * picture.height)
            verify(picture.height <= root.height * 0.4)
            compare(stage.Accessible.name, "山田 · Yamada, Kasse")
            verify(picture.Accessible.ignored)
            compare(byName(p, "figureName").text, "山田 · Yamada, Kasse")
            verify(byName(p, "figureName").Accessible.ignored)
            verify(byName(p, "figureLine").visible)
            verify(!byName(p, "namelessLine").visible)
            verify(texts(p).indexOf("Die Figur") < 0)
            tryVerify(() => picture.moving)
            p.windowActive = false
            tryVerify(() => !picture.moving)
        }

        function test_the_picture_fits_a_narrow_page() {
            const p = createTemporaryObject(appWindow.review, root,
                { kaiwa: page(round, [cued(yamada)]).kaiwa, hearing: shared, width: 420, height: 900 })
            const picture = byName(p, "reviewPicture")
            tryVerify(() => picture.width > 0 && picture.width <= 420)
            compare(picture.width, 2 * picture.height)
        }

        function test_without_a_figure_the_line_stays_nameless() {
            const p = page(round, [cued(null)])
            verify(!byName(p, "reviewStage").visible)
            verify(!byName(p, "figureLine").visible)
            verify(byName(p, "namelessLine").visible)
            compare(byName(p, "namelessLine").author, "Die Figur")
        }

        function test_a_word_names_its_figure_small() {
            const p = page(round, [Object.assign({}, root.item, { figure: yamada })])
            verify(byName(p, "learnedWith").visible)
            compare(byName(p, "wordFace").face, "kasse")
            compare(byName(p, "learnedWithText").text, "aus dem Gespräch mit 山田 · Yamada")
            verify(!byName(p, "reviewStage").visible)
            p.kaiwa.lang = "en"
            compare(byName(p, "learnedWithText").text, "from the talk with 山田 · Yamada")
            verify(!byName(page(round, [root.item]), "learnedWith").visible)
        }

        function test_the_answered_figure_reacts_although_the_next_card_is_there_data() {
            return [{ tag: "right", right: true, mood: "happy" }, { tag: "wrong", right: false, mood: "neutral" }]
        }
        function test_the_answered_figure_reacts_although_the_next_card_is_there(data) {
            const next = Object.assign({}, root.item, { text: "水", figure: null })
            const p = page(round, [cued(yamada), next])
            const face = byName(p, "answerFace")
            verify(!face.visible)
            button(p, "Gesagt").clicked()
            button(p, "Ging gut").clicked()
            p.kaiwa.review = JSON.stringify([next])
            p.kaiwa.answer = JSON.stringify({ right: data.right, expected: "お願いします", next: "2027-01-02" })
            verify(face.visible)
            compare(face.face, "kasse")
            compare(face.mood, data.mood)
            // An answer this page did not give has no face.
            p.kaiwa.answer = JSON.stringify({ right: true, expected: "袋", next: "2027-01-02" })
            verify(!face.visible)
        }

        // They stood under each other, as wide as the widest piece, with room beside them.
        function test_a_word_and_its_buttons_stand_in_one_line() {
            const p = page({ done: 0, right: 0, left: 1, total: 1, finished: false }, [Object.assign({}, root.item, { text: "仕事" })])
            wait(50)
            const word = Tree.find(p, n => n.lineWidth !== undefined && n.markup === "仕事" && n.visible)
            verify(word.width >= word.lineWidth(), word.width + " of " + word.lineWidth())
            const y = text => button(p, text).mapToItem(null, 0, 0).y
            compare(y("Mit Mühe"), y("Ging gut"))
            compare(y("Noch nicht"), y("Ging gut"))
        }

        function test_a_finished_round_shows_no_card_even_with_items_left() {
            const p = page({ done: 3, right: 3, left: 0, total: 3, finished: true }, [root.item])
            verify(byName(p, "result").visible)
            verify(!button(p, "Ging gut"))
        }
    }
}
