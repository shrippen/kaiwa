import QtQuick
import QtTest
import "tree.js" as Tree

// The learning path as a way (PathPage.qml, PathLevel.qml, /LF600/, /LF119/): a header with the
// done count and a bar; a done unit as one line with a check mark whose click reviews; the
// current unit as a card with its talks as buttons, its due badge and its place image; every
// locked unit folded into one line that opens to each with its condition. Run:
// tools/qml-tests.sh.
Item {
    id: root
    width: 640
    height: 900

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }

    // A unit as the view delivers it (kaiwa-backend `path`): the page holds no rule.
    function unit(id, title, state, extra) {
        const scenario = { id: id.toLowerCase() + "-a", label: title + " A", emphasis: state === "done" ? "quiet" : "normal" }
        const shows = state !== "locked"
        return Object.assign({
            id: id.toLowerCase(), number: id, title: title, canDo: "Ich kann " + title + ".", state: state,
            showCanDo: shows && state !== "done", showScenarios: shows, scenarios: [scenario],
            due: 0, badge: "", place: null, review: null, open: shows ? { scenario: scenario.id } : null, note: "", folded: state === "locked"
        }, extra || {})
    }

    readonly property var levels: [{
        level: "N5 · A1",
        header: "N5 · A1 · 1 von 8 Einheiten",
        progress: 0.125,
        units: [
            unit("N5-01", "Grüßen", "done", {
                due: 2, badge: "2 fällig", note: "◆ 2 fällig", open: { review: "n5-01" },
                review: { unit: "n5-01", label: "Wiederholung: Grüßen · ◆ 2 fällig" },
                scenarios: [{ id: "n5-01-a", label: "Grüßen A (erledigt)", emphasis: "quiet" },
                            { id: "n5-01-b", label: "Grüßen B (erledigt)", emphasis: "quiet" }]
            }),
            unit("N5-02", "Vorstellen", "current", {
                note: "Als nächstes", place: "cafe", open: { scenario: "n5-02-a" },
                scenarios: [{ id: "n5-02-a", label: "Sich vorstellen", emphasis: "primary" },
                            { id: "n5-02-b", label: "Nach dem Namen fragen", emphasis: "normal" }]
            }),
            unit("N5-03", "Konbini", "open", {
                due: 3, badge: "3 fällig", review: { unit: "n5-03", label: "Wiederholung: Konbini · ◆ 3 fällig" }
            }),
            unit("N5-04", "Essen", "locked", { note: "nach Konbini (N5-03)" }),
            unit("N5-05", "Reisen", "locked", { note: "nach Essen (N5-04)" }),
            unit("N5-06", "Arzt", "locked", { note: "nach Reisen (N5-05)" }),
            unit("N5-07", "Bank", "locked", { note: "nach Arzt (N5-06)" }),
            unit("N5-08", "Post", "locked", { note: "nach Bank (N5-07)" })
        ],
        foldedCount: 5,
        foldedNames: "Essen, Reisen, Arzt, Bank, Post"
    }]

    TestCase {
        name: "PathPage"
        when: windowShown

        function page() {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.path = JSON.stringify(root.levels)
            const talks = []
            const p = createTemporaryObject(appWindow.path, root, { kaiwa: kaiwa, width: root.width, height: root.height })
            p.talk.connect(s => talks.push(s))
            return { kaiwa: kaiwa, page: p, talks: talks }
        }

        // The lines of done units (check mark first) and the cards of the others.
        function row(item, text) {
            return Tree.find(item, n => n.hasOwnProperty("overflow") && n.visible && n.text === text)
        }

        function fold(item) {
            return Tree.find(item, n => n.hasOwnProperty("overflow") && n.visible && n.text.indexOf("+ 5 gesperrt") >= 0)
        }

        function button(item, text) {
            return Tree.find(item, n => n.hasOwnProperty("emphasis") && n.visible && n.text === text)
        }

        function test_header_with_the_done_count_and_a_bar() {
            const r = page()
            verify(Tree.find(r.page, n => n.hasOwnProperty("rule") && n.text === "N5 · A1 · 1 von 8 Einheiten"))
            const bar = Tree.find(r.page, n => n.hasOwnProperty("segments") && n.hasOwnProperty("parts"))
            compare(bar.value, 0.125)
        }

        function test_a_done_unit_is_one_line_with_a_check_mark() {
            const r = page()
            const line = row(r.page, "✓ N5-01 · Grüßen")
            verify(line)
            compare(line.subtitle, "2 fällig")
            verify(!button(r.page, "Grüßen A (erledigt)"))
        }

        function test_locked_units_are_one_line_that_opens_to_each_with_its_condition() {
            const r = page()
            verify(fold(r.page))
            verify(fold(r.page).text.indexOf("Essen, Reisen, Arzt, Bank, Post") > 0)
            verify(!row(r.page, "N5-04 · Essen"))
            fold(r.page).clicked()
            const line = row(r.page, "N5-04 · Essen")
            verify(line)
            compare(line.subtitle, "gesperrt: nach Konbini (N5-03)")
            verify(row(r.page, "N5-08 · Post"))
            verify(!button(r.page, "Essen A"))
        }

        function test_the_current_unit_is_a_card_with_its_talks_and_place_image() {
            const r = page()
            const image = Tree.find(r.page, n => n.hasOwnProperty("fillMode") && String(n.source).indexOf("places/cafe.svg") >= 0)
            verify(image)
            verify(Tree.find(r.page, n => n.hasOwnProperty("status") && n.visible && n.text === "3 fällig"))
            button(r.page, "Sich vorstellen").clicked()
            compare(r.talks[0], "n5-02-a")
        }

        function test_a_click_does_what_the_view_says() {
            const r = page()
            row(r.page, "✓ N5-01 · Grüßen").clicked()
            compare(r.kaiwa.last("openReview")[0], "n5-01")
            compare(r.talks.length, 0)
        }

        function test_the_review_button_names_its_unit() {
            const r = page()
            const b = button(r.page, "Wiederholung: Konbini · ◆ 3 fällig")
            verify(b)
            compare(b.Accessible.name, "Wiederholung: Konbini · ◆ 3 fällig")
            b.clicked()
            compare(r.kaiwa.last("openReview")[0], "n5-03")
        }

        function test_the_next_unit_lists_its_scenarios_with_a_start_each() {
            const r = page()
            button(r.page, "Nach dem Namen fragen").clicked()
            compare(r.talks[0], "n5-02-b")
        }
    }
}
