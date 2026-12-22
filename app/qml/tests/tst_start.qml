import QtQuick
import QtTest
import Kante
import "tree.js" as Tree

// The start page (StartPage.qml): the next scenario and the review estimate on the left, the
// goal, streak, XP and the week's chart with its legend on the right; the figures and the chart
// only with gamification. Run: tools/qml-tests.sh.
Item {
    id: root
    width: 900
    height: 900

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }

    // As the view delivers it (kaiwa-backend `today`).
    readonly property var view: ({
        name: "Mara", gamification: true, placed: true, needsTutor: false,
        goalFraction: 0.4, goalSpoken: 2, goalRest: "von 5 Minuten gesprochen", goalValue: 5,
        goalMet: false, streakDays: 13, streakNote: "", xpToday: 40,
        due: 7, reviewMinutes: 4, refresher: false,
        next: { id: "n5-03-a", title: "Im Unterricht", unit: "N5-03", canDo: "Ich kann nachfragen." },
        free: [{ id: "frei-alltag", topic: "Alltag" }],
        week: { labels: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"], minutes: [3, 5, 1, 6, 0, 2, 0],
                met: [false, true, false, true, false, false, false], today: 5 }
    })

    readonly property var cardsView: Object.assign({}, view, { cards: {
        sentence: { markup: "{今日|きょう}はいい{天気|てんき}ですね。", meaning: "Heute ist das Wetter schön, nicht wahr?",
                    voice: "jf_tebukuro", from: "next", title: "Im Unterricht", unit: "Im Unterricht" },
        waiting: { name: "山本先生 · Yamamoto", markup: "では、{質問|しつもん}です。", meaning: "Also, eine Frage.", voice: "jf_a" }
    } })

    TestCase {
        name: "StartPage"
        when: windowShown

        function page(view) {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.today = JSON.stringify(view)
            const p = createTemporaryObject(appWindow.start, root, { kaiwa: kaiwa, width: root.width, height: root.height })
            return p
        }

        function texts(item) {
            const all = []
            Tree.find(item, n => { if (n.visible && typeof n.text === "string") { all.push(n.text) } return false })
            return all
        }

        function test_the_review_names_its_minutes() {
            const t = texts(page(view))
            verify(t.indexOf("7 Wörter und Wendungen sind fällig, etwa 4 Minuten.") >= 0, t.join("|"))
            verify(t.indexOf("Jetzt wiederholen") >= 0)
        }

        function test_the_week_colours_today_goal_and_the_rest() {
            const chart = Tree.find(page(view), n => n.objectName === "weekChart")
            verify(chart)
            compare(chart.values[1], [0, 5, 0])
            compare(chart.values[5], [0, 0, 2])
            compare(chart.values[0], [3, 0, 0])
            verify(chart.axis)
            compare(chart.axisTitle, "Minuten")
        }

        // /LF601/, /LF610/: two colours in the legend; the goal is named on its line, not in it.
        function test_the_legend_has_two_entries_and_the_goal_is_named() {
            const p = page(view)
            const legend = Tree.find(p, n => n.objectName === "weekLegend")
            verify(legend)
            compare(legend.model.map(m => m.text), ["erreicht", "nicht erreicht"])
            const chart = Tree.find(p, n => n.objectName === "weekChart")
            compare(chart.goalLabel, "Ziel 5 min")
            compare(chart.goal, 5)
            compare(chart.goalColor, KanteStyle.mutedTextColor)
        }

        function test_the_goal_label_follows_the_goal() {
            const p = page(Object.assign({}, view, { goalValue: 12 }))
            compare(Tree.find(p, n => n.objectName === "weekChart").goalLabel, "Ziel 12 min")
        }

        // /LF607/: the meaning only on a click; the line is said with the character's voice.
        function test_the_meaning_shows_on_a_click() {
            const p = page(cardsView)
            const meaning = Tree.find(p, n => n.objectName === "sentenceMeaning")
            verify(!meaning.visible)
            compare(meaning.text, "Heute ist das Wetter schön, nicht wahr?")
            const button = Tree.find(p, n => n.objectName === "sentenceMeaningButton")
            verify(button.visible)
            button.clicked()
            verify(meaning.visible)
            verify(!button.visible)
        }

        function test_the_cards_name_the_source_and_the_character() {
            const t = texts(page(cardsView))
            verify(t.indexOf("Satz des Tages") >= 0, t.join("|"))
            verify(t.indexOf("aus der nächsten Einheit: Im Unterricht") >= 0, t.join("|"))
            verify(t.indexOf("Wartet auf dich") >= 0)
            verify(t.indexOf("山本先生 · Yamamoto") >= 0)
        }

        function test_listening_says_the_line_with_its_voice() {
            const p = page(cardsView)
            const hearing = Tree.find(p, n => n.objectName === "sentenceListen")
            hearing.clicked()
            Tree.find(p, n => n.objectName === "waitingListen").clicked()
            const stub = Tree.find(p, n => n.hasOwnProperty("calls") && n.hasOwnProperty("note"))
            compare(stub.calls, [["{今日|きょう}はいい{天気|てんき}ですね。", "jf_tebukuro"],
                                 ["では、{質問|しつもん}です。", "jf_a"]])
        }

        function test_a_talk_lets_the_cards_voice_go() {
            const p = page(cardsView)
            const stub = Tree.find(p, n => n.hasOwnProperty("calls") && n.hasOwnProperty("note"))
            compare(stub.releases, 0)
            p.release()
            compare(stub.releases, 1)
        }

        function test_a_new_sentence_hides_the_meaning() {
            const p = page(cardsView)
            const meaning = Tree.find(p, n => n.objectName === "sentenceMeaning")
            Tree.find(p, n => n.objectName === "sentenceMeaningButton").clicked()
            verify(meaning.visible)
            p.kaiwa.today = JSON.stringify(Object.assign({}, cardsView, { cards: Object.assign({}, cardsView.cards, {
                sentence: Object.assign({}, cardsView.cards.sentence, { markup: "{雨|あめ}ですね。", meaning: "Es regnet." }) }) }))
            verify(!meaning.visible)
            compare(meaning.text, "Es regnet.")
        }

        function test_the_cards_stay_without_gamification() {
            const p = page(Object.assign({}, cardsView, { gamification: false }))
            verify(Tree.find(p, n => n.objectName === "sentenceText").visible)
            verify(Tree.find(p, n => n.objectName === "waitingText").visible)
        }

        function test_without_gamification_no_chart_streak_or_xp() {
            const p = page(Object.assign({}, view, { gamification: false }))
            const chart = Tree.find(p, n => n.objectName === "weekChart")
            verify(!chart || !chart.visible)
            const t = texts(p)
            verify(t.indexOf("Serie") < 0)
            verify(t.indexOf("XP") < 0)
            verify(t.indexOf("von 5 Minuten gesprochen") >= 0)
        }

        function test_the_stat_tiles_keep_their_natural_height() {
            const p = page(cardsView)
            const row = Tree.find(p, n => n.objectName === "statRow")
            verify(row.visible)
            tryVerify(() => row.height > 0)
            compare(row.height, row.implicitHeight)
        }

        function test_two_columns_in_a_wide_window() {
            const p = page(view)
            const grid = Tree.find(p, n => n.hasOwnProperty("columnSpacing") && n.hasOwnProperty("columns"))
            compare(grid.columns, 2)
        }

        // /LF612/: the card shows what the backend gives; a figure that is null is not shown.
        readonly property var weekReview: ({
            day: 20443, minutes: 39, newWords: 5, fell: { kind: "particle", text: "Partikel seltener falsch" },
            line: { name: "田中 · Tanaka", text: "がんばったね！" }
        })

        function shown(p, name) {
            const n = Tree.find(p, x => x.objectName === name)
            return !!n && n.visible
        }

        function test_last_week_shows_its_figures_and_the_line() {
            const p = page(Object.assign({}, view, { cards: { weekReview: weekReview } }))
            const t = texts(p)
            verify(t.indexOf("Letzte Woche") >= 0, t.join("|"))
            verify(t.indexOf("39") >= 0 && t.indexOf("5") >= 0)
            verify(t.indexOf("Partikel seltener falsch") >= 0)
            verify(t.indexOf("がんばったね！") >= 0)
            verify(t.indexOf("Ausblenden") >= 0)
        }

        function test_last_week_leaves_out_a_figure_it_has_not() {
            const bare = { day: 20443, minutes: 12, newWords: null, fell: null, line: null }
            const p = page(Object.assign({}, view, { cards: { weekReview: bare } }))
            verify(shown(p, "weekMinutes"))
            verify(!shown(p, "weekWords"))
            verify(!shown(p, "weekFell"))
            verify(!shown(p, "weekLine"))
        }

        function test_without_the_review_there_is_no_card() {
            const p = page(view)
            verify(!shown(p, "weekMinutes"))
            verify(texts(p).indexOf("Letzte Woche") < 0)
        }

        function test_hiding_asks_the_backend() {
            const p = page(Object.assign({}, view, { cards: { weekReview: weekReview } }))
            Tree.find(p, n => n.objectName === "weekHide").clicked()
            compare(p.kaiwa.last("setSetting"), ["weekHidden", "20443"])
        }

        // /LF609/: the offer names no character; "Antworten" starts the talk it names.
        function test_the_surprise_names_no_one_and_starts_its_talk() {
            const p = page(Object.assign({}, view, { cards: { surprise: { talk: "surprise", minutes: 2 } } }))
            const t = texts(p)
            verify(t.indexOf("Jemand spricht dich an · 2 min") >= 0, t.join("|"))
            verify(t.indexOf("aus Einheiten, die du kennst") >= 0)
            verify(t.indexOf("Antworten") >= 0)
            const talks = []
            p.talk.connect((scenario, resume) => talks.push([scenario, resume]))
            Tree.find(p, n => n.objectName === "surpriseAnswer").clicked()
            compare(talks, [["surprise", false]])
        }

        function test_without_an_offer_the_surprise_is_gone() {
            const p = page(view)
            verify(!shown(p, "surpriseAnswer"))
        }
    }
}
