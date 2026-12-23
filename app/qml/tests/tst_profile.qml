import QtQuick
import QtTest
import "tree.js" as Tree

// The profile (ProfilePage.qml): a skill's row opens on a click and shows its sentence and the
// two corrections, which do what the view says; the kinds of mistakes are line charts with
// both axes named, the days of the first and last talk, and a read-out per talk. Run:
// tools/qml-tests.sh.
Item {
    id: root
    width: 900
    height: 1200

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }

    // As the views deliver them (kaiwa-backend `learner`, `stats`): the page holds no rule.
    readonly property var nMarks: [{ name: "N5", at: 0.375 }, { name: "N4", at: 0.625 }]
    readonly property var learner: ({
        skills: [
            { skill: "listening", name: "Hören", words: "Hören: Anfang N5 mit Hilfe.", short: "Anfang N5", share: 0.25, marks: root.nMarks },
            { skill: "register", name: "Höflichkeitsformen", words: "Spricht locker wie unter Freunden.", short: "です/ます fehlt", share: 0.25, marks: [{ name: "です/ます", at: 0.5 }, { name: "敬語", at: 1.0 }] }
        ],
        weak: [], knobs: []
    })
    readonly property var stats: ({
        heat: [],
        talks: [{ date: "2026-11-03", scenario: "Café" }, { date: "2026-11-05", scenario: "Konbini" }, { date: "2026-11-16", scenario: "Bahnhof" }],
        mistakes: [
            { kind: "particle", word: "Partikel", counts: [4, 2, 1], trend: "seltener", text: "Partikel: seltener" },
            { kind: "counter", word: "Zählwort", counts: [0, 1, 2], trend: "häufiger", text: "Zählwort: häufiger" }
        ]
    })

    TestCase {
        name: "ProfilePage"
        when: windowShown

        // The page goes before the app object it reads, not after.
        property var made: []
        function cleanup() {
            for (const k of made.reverse()) {
                k.destroy()
            }
            made = []
        }

        function page() {
            const kaiwa = appObject.createObject(root)
            made.push(kaiwa)
            kaiwa.learner = JSON.stringify(root.learner)
            kaiwa.stats = JSON.stringify(root.stats)
            const p = appWindow.profile.createObject(root, { kaiwa: kaiwa, width: root.width, height: root.height })
            made.push(p)
            return { kaiwa: kaiwa, page: p }
        }

        function row(item, name) {
            return Tree.find(item, n => n.hasOwnProperty("minTextWidth") && n.visible && n.text === name)
        }

        function button(item, text) {
            return Tree.find(item, n => n.hasOwnProperty("emphasis") && n.visible && n.text === text)
        }

        function charts(item) {
            const all = []
            Tree.find(item, n => { if (n.hasOwnProperty("xTitle") && n.hasOwnProperty("thresholds")) { all.push(n) } return false })
            return all
        }

        function test_a_skill_shows_its_level_as_a_bar_with_the_levels_named() {
            const r = page()
            verify(row(r.page, "Hören"))
            verify(row(r.page, "Höflichkeitsformen"))
            const bars = []
            Tree.find(r.page, n => { if (n.hasOwnProperty("segments") && n.hasOwnProperty("parts") && n.Accessible.name === "Hören") { bars.push(n) } return false })
            compare(bars.length, 1)
            compare(bars[0].value, 0.25)
            const heads = []
            Tree.find(r.page, n => { if (n.hasOwnProperty("rule") && n.hasOwnProperty("elide") && n.visible) { heads.push(n.text) } return false })
            verify(heads.indexOf("N5") >= 0)
            verify(heads.indexOf("N4") >= 0)
            verify(heads.indexOf("Stufe") >= 0)
            // The politeness has its own marks under its bar, not the N levels of the head.
            verify(heads.indexOf("です/ます") >= 0)
            verify(heads.indexOf("敬語") >= 0)
            compare(heads.filter(h => h === "N5").length, 1)
        }

        function test_a_click_opens_a_row_and_shows_its_buttons() {
            const r = page()
            verify(!button(r.page, "Zu schwer"))
            verify(!button(r.page, "Kann ich schon"))
            row(r.page, "Höflichkeitsformen").clicked()
            verify(button(r.page, "Zu schwer"))
            verify(button(r.page, "Kann ich schon"))
            // One row at a time: its buttons, not those of every skill.
            compare(r.page.contentItem.children.length > 0, true)
            row(r.page, "Hören").clicked()
            verify(button(r.page, "Zu schwer"))
            row(r.page, "Hören").clicked()
            verify(!button(r.page, "Zu schwer"))
        }

        function test_the_buttons_correct_the_skill_of_their_row() {
            const r = page()
            row(r.page, "Höflichkeitsformen").clicked()
            button(r.page, "Zu schwer").clicked()
            compare(r.kaiwa.last("nudge"), ["register", false])
            button(r.page, "Kann ich schon").clicked()
            compare(r.kaiwa.last("nudge"), ["register", true])
        }

        function test_a_chart_per_kind_with_axes_and_a_read_out_per_talk() {
            const r = page()
            const found = charts(r.page)
            compare(found.length, 2)
            for (const c of found) {
                verify(c.axis)
                compare(c.xTitle, "Gespräch")
                verify(c.yTitle !== "")
                compare(c.xStart, "3.11.")
                compare(c.xEnd, "16.11.")
                compare(c.labels, ["3.11. · Café", "5.11. · Konbini", "16.11. · Bahnhof"])
                verify(c.readout)
            }
            compare(found[0].series, [[4, 2, 1]])
            compare(found[1].series, [[0, 1, 2]])
            // One scale for all of them.
            compare(found[0].maxValue, found[1].maxValue)
        }

        function test_the_trend_stands_over_its_chart() {
            const r = page()
            r.page.einschaetzung = true
            const words = []
            Tree.find(r.page, n => { if (n.hasOwnProperty("wrapMode") && n.visible) { words.push(n.text) } return false })
            verify(words.indexOf("seltener") >= 0)
            verify(words.indexOf("häufiger") >= 0)
        }

        function test_the_figures_on_top_and_the_streak_only_with_gamification() {
            const r = page()
            r.kaiwa.today = JSON.stringify({ streakDays: 13 })
            r.kaiwa.stats = JSON.stringify({ items: 85, week: { minutes: 39 }, heat: [] })
            r.kaiwa.profile = JSON.stringify({ gamification: true })
            const streak = Tree.find(r.page, n => n.objectName === "streakFigure")
            verify(streak.visible)
            compare(streak.value, "13")
            const all = []
            Tree.find(r.page, n => { if (n.hasOwnProperty("value") && n.hasOwnProperty("label") && n.visible) { all.push(n.value + " " + n.label) } return false })
            verify(all.indexOf("39 Minuten, letzte 7 Tage") >= 0, all.join("|"))
            verify(all.indexOf("85 Wörter und Wendungen") >= 0, all.join("|"))
            r.kaiwa.profile = JSON.stringify({ gamification: false })
            verify(!streak.visible)
        }

        // /LF613/: the stamp book, earned stamps with their word, the others with their count.
        function test_the_stamp_book_shows_what_is_earned_and_what_is_left() {
            const r = page()
            const book = Tree.find(r.page, n => n.objectName === "stampBook")
            verify(!book.visible, "no stamps in the view yet")
            const stamp = (place, name, markup, done, total) =>
                ({ place: place, name: name, markup: markup, done: done, total: total, earned: done === total })
            r.kaiwa.profile = JSON.stringify({ gamification: true, stamps: [
                stamp("bahnhof", "Bahnhof", "{駅|えき}", 2, 2), stamp("cafe", "Café", "{喫茶店|きっさてん}", 1, 3)] })
            verify(book.visible)
            const texts = []
            Tree.findAll(book, n => n.visible && typeof n.text === "string").forEach(n => texts.push(n.text))
            verify(texts.indexOf("1 von 2 Stempeln") >= 0, texts.join("|"))
            verify(texts.indexOf("1 von 3") >= 0, texts.join("|"))
            verify(texts.indexOf("駅") >= 0, "the word of the earned stamp")
            verify(texts.indexOf("喫茶店") < 0, "no word before the stamp is earned")
            verify(Tree.find(book, n => n.children !== undefined && n.Accessible.name === "Bahnhof, Stempel erhalten"))
            verify(Tree.find(book, n => n.children !== undefined && n.Accessible.name === "Café, 1 von 3 Gesprächen erledigt"))
            r.kaiwa.profile = JSON.stringify({ gamification: false, stamps: null })
            verify(!book.visible)
        }

        // The app builds its pages ahead of time: 1954 rectangles nobody saw cost 13 MB of heap (/LL012/).
        function test_the_stamps_are_drawn_only_while_the_page_is_open() {
            const r = page()
            r.page.visible = false
            r.kaiwa.profile = JSON.stringify({ gamification: true, stamps: [
                { place: "bahnhof", name: "Bahnhof", markup: "{駅|えき}", done: 2, total: 2, earned: true }] })
            const book = Tree.find(r.page, n => n.objectName === "stampBook")
            const drawn = () => Tree.findAll(book, n => n.rows !== undefined && n.dot !== undefined).length
            compare(drawn(), 0)
            r.page.visible = true
            compare(drawn(), 1)
            r.page.visible = false
            compare(drawn(), 0, "given back")
        }

        function test_how_kaiwa_sees_you_is_folded_until_clicked() {
            const r = page()
            const fold = Tree.find(r.page, n => n.objectName === "einschaetzung")
            verify(!fold.visible)
            const head = row(r.page, "Wie Kaiwa dich einschätzt")
            verify(head)
            head.clicked()
            verify(fold.visible)
            head.clicked()
            verify(!fold.visible)
        }
    }
}
