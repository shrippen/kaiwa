import QtQuick
import QtTest
import org.shrippen.kaiwa
import "tree.js" as Tree

// "Deine Wörter" (WordsPage.qml, /LF611/, F-7): search and filter ask the backend and the list
// shows its rows; "Diese wiederholen" asks for a round of the same filter and search and says
// so. What is firm and what matches is the backend's (Rust tests, `wordlist.rs`).
// Run: tools/qml-tests.sh.
Item {
    id: root
    width: 900
    height: 900

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }
    // The one Hearing of the app (Main.qml), handed to every page.
    Hearing { id: shared }

    readonly property var all: [
        { text: "学校", markup: "{学校|がっこう}", meaning: "Schule", sure: true, lastSure: "2026-12-18", kind: "word", voice: "jf_tebukuro" },
        { text: "先生", markup: "{先生|せんせい}", meaning: "Lehrer", sure: false, lastSure: "", kind: "word", voice: "jf_tebukuro" }
    ]

    TestCase {
        name: "WordsPage"
        when: windowShown

        function page(rows) {
            const kaiwa = createTemporaryObject(appObject, root)
            const p = createTemporaryObject(appWindow.words, root, { kaiwa: kaiwa, hearing: shared, width: root.width, height: root.height })
            p.book.list = JSON.stringify({ filters: ["all", "unsure", "sure"], rows: rows })
            return p
        }

        function byName(item, name) {
            return Tree.find(item, n => n.objectName === name)
        }

        function labels(item) {
            return Tree.findAll(item, n => typeof n.text === "string" && n.visible && /zuletzt|noch nicht/.test(n.text)).map(n => n.text)
        }

        function test_it_asks_for_all_words_when_shown() {
            const p = page(root.all)
            compare(p.book.last("find"), ["all", ""])
        }

        function test_listening_says_the_row_with_its_voice() {
            const p = page(root.all)
            const buttons = Tree.findAll(p, n => n.objectName === "listen")
            compare(buttons.length, 2)
            compare(buttons[0].text, "Anhören")
            buttons[1].clicked()
            const stub = shared
            compare(stub.calls, [["{先生|せんせい}", "jf_tebukuro"]])
        }

        function test_the_page_uses_the_hearing_it_is_given() {
            const p = page(root.all)
            verify(p.hearing === shared)
        }

        function test_the_rows_show_the_last_firm_day() {
            const p = page(root.all)
            compare(labels(p), ["zuletzt sicher: 18.12.", "noch nicht sicher"])
            verify(!byName(p, "empty").visible)
        }

        function test_a_filter_asks_the_backend_again() {
            const p = page(root.all)
            byName(p, "filter-unsure").clicked()
            compare(p.filter, "unsure")
            compare(p.book.last("find"), ["unsure", ""])
            byName(p, "filter-sure").clicked()
            compare(p.book.last("find"), ["sure", ""])
            verify(byName(p, "filter-sure").checked)
            verify(!byName(p, "filter-all").checked)
        }

        function test_a_search_asks_the_backend_again() {
            const p = page(root.all)
            byName(p, "search").text = "がっこう"
            compare(p.book.last("find"), ["all", "がっこう"])
        }

        function test_no_rows_is_the_empty_state_and_nothing_to_repeat() {
            const p = page([])
            verify(byName(p, "empty").visible)
            verify(!byName(p, "repeat").enabled)
        }

        function test_repeat_asks_for_the_shown_selection_and_says_so() {
            const p = page(root.all)
            const started = []
            p.reviewStarted.connect(() => started.push(true))
            byName(p, "filter-unsure").clicked()
            byName(p, "search").text = "先"
            byName(p, "repeat").clicked()
            compare(p.book.last("reviewThese"), ["unsure", "先"])
            compare(started.length, 1)
        }

        // /LF611/: the tutor translates the phrases of the list while it is shown.
        function test_showing_the_list_has_the_phrases_translated_and_leaving_stops_it() {
            const p = page(root.all)
            verify(p.book.last("explainPhrases") !== null)
            p.visible = false
            verify(p.book.last("stop") !== null)
            p.book.calls = []
            p.visible = true
            compare(p.book.last("find"), ["all", ""])
            verify(p.book.last("explainPhrases") !== null)
        }

        function test_a_meaning_that_arrives_is_shown_in_its_row() {
            const phrase = { text: "ビールを二つください", markup: "ビールを{二|ふた}つください", meaning: "", sure: false, lastSure: "", kind: "pattern", voice: "jf_tebukuro" }
            const p = page([phrase])
            const meanings = () => Tree.findAll(p, n => typeof n.text === "string" && n.visible && /Bier/.test(n.text))
            compare(meanings().length, 0)
            phrase.meaning = "Zwei Bier, bitte."
            p.book.list = JSON.stringify({ filters: ["all", "unsure", "sure"], rows: [phrase] })
            compare(meanings().map(n => n.text), ["Zwei Bier, bitte."])
        }

        function test_the_note_of_a_failed_translation_shows_above_the_list() {
            const p = page(root.all)
            verify(!byName(p, "phraseNote").visible)
            p.book.note = "Gerade keine Übersetzung: x"
            verify(byName(p, "phraseNote").visible)
            compare(byName(p, "phraseNote").text, "Gerade keine Übersetzung: x")
        }

        function test_a_failure_to_read_the_words_is_shown() {
            const p = page(root.all)
            verify(!byName(p, "error").visible)
            p.book.error = "Das Profil ließ sich nicht vollständig laden: x"
            verify(byName(p, "error").visible)
        }

        function test_a_round_of_nothing_stays_on_the_page() {
            const p = page(root.all)
            p.book.reviewable = 0
            const started = []
            p.reviewStarted.connect(() => started.push(true))
            byName(p, "repeat").clicked()
            compare(started.length, 0)
        }
    }
}
