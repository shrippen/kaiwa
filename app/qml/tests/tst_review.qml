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

        function test_a_finished_round_shows_no_card_even_with_items_left() {
            const p = page({ done: 3, right: 3, left: 0, total: 3, finished: true }, [root.item])
            verify(byName(p, "result").visible)
            verify(!button(p, "Ging gut"))
        }
    }
}
