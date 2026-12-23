import QtQuick
import QtTest
import org.shrippen.kaiwa
import Kante
import "tree.js" as Tree

// „Dein Viertel“, the learning path as a neighbourhood (PathPage.qml, /LF600/, /LF119/): every
// unit is a house on a way that runs as a snake, states by word and sign, the selected unit in a
// bar at the bottom. Run: tools/qml-tests.sh.
Item {
    id: root
    width: 1000
    height: 900

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }

    // A unit as the view delivers it (kaiwa-backend `path`): the page holds no rule.
    function unit(number, title, state, extra) {
        const id = number.toLowerCase()
        const scenario = { id: id + "-a", label: title + " A", emphasis: state === "done" ? "quiet" : "normal" }
        const shows = state !== "locked"
        return Object.assign({
            id: id, number: number, title: title, canDo: "Ich kann " + title + ".", state: state,
            showCanDo: shows, showScenarios: shows, scenarios: [scenario], due: 0, badge: "",
            place: "konbini", face: "kasse", review: null, open: shows ? { scenario: scenario.id } : null,
            note: ""
        }, extra || {})
    }

    function level(name, units) {
        return { level: name, header: name + " · 1 von " + units.length + " Einheiten", progress: 0.125, units: units }
    }

    readonly property var levels: [level("N5 · A1", [
        unit("N5-01", "Grüßen", "done", {
            due: 2, badge: "2 fällig", open: { review: "n5-01" },
            review: { unit: "n5-01", label: "Wiederholung · ◆ 2 fällig" }
        }),
        unit("N5-02", "Vorstellen", "done", { place: "cafe" }),
        unit("N5-03", "Konbini", "current", {
            open: { scenario: "n5-03-a" },
            scenarios: [{ id: "n5-03-a", label: "Zahlen", emphasis: "primary" },
                        { id: "n5-03-b", label: "Nach dem Preis fragen", emphasis: "normal" }]
        }),
        unit("N5-04", "Café", "open"),
        unit("N5-05", "Familie", "open"),
        unit("N5-06", "Bahnhof", "locked", { note: "nach Familie (N5-05)" }),
        unit("N5-07", "Arzt", "locked", { note: "nach Bahnhof (N5-06)" })
    ])]

    TestCase {
        name: "PathPage"
        when: windowShown

        function init() {
            KanteStyle.motion = true
        }

        function page(levels, width, height) {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.path = JSON.stringify(levels || root.levels)
            const talks = []
            const p = createTemporaryObject(appWindow.path, root,
                { kaiwa: kaiwa, width: width || 1000, height: height || 900 })
            p.windowActive = true
            p.talk.connect(s => talks.push(s))
            waitForRendering(p)
            return { kaiwa: kaiwa, page: p, talks: talks }
        }

        function find(item, name) {
            return Tree.find(item, n => n.objectName === name)
        }
        function house(r, id) {
            return find(r.page, "house-" + id)
        }
        function picture(r, id) {
            return find(house(r, id), "housePicture")
        }
        function bar(r) {
            return find(r.page, "pathBar")
        }
        function texts(item) {
            const all = []
            Tree.find(item, n => { if (n.visible && typeof n.text === "string" && n.text) { all.push(n.text) } return false })
            return all
        }
        function button(item, text) {
            return Tree.find(item, n => n.hasOwnProperty("emphasis") && n.visible && n.text === text)
        }
        function at(r, id) {
            return house(r, id).mapToItem(r.page, 0, 0)
        }

        function test_the_page_is_named_and_ends_with_the_levels_sentence() {
            const r = page()
            const t = texts(r.page)
            verify(t.indexOf("Dein Viertel") >= 0, t.join("|"))
            verify(t.indexOf("Jede Einheit ist ein Haus. Wo Licht brennt, kannst du hinein.") >= 0)
            const last = t.indexOf("Die Stufen orientieren sich an JLPT und JF-Standard.")
            verify(last > t.indexOf("N5-07 · Geschlossen"), t.join("|"))
            verify(Tree.find(r.page, n => n.hasOwnProperty("rule") && n.text === "N5 · A1 · 1 von 7 Einheiten"))
            const progress = Tree.find(r.page, n => n.hasOwnProperty("segments") && n.hasOwnProperty("parts"))
            compare(progress.value, 0.125)
        }

        function test_every_unit_is_a_house_with_its_state_in_words() {
            const r = page()
            const want = { "n5-01": "N5-01 · ✓ Erledigt", "n5-03": "N5-03 · Du bist hier",
                           "n5-04": "N5-04 · Offen", "n5-06": "N5-06 · Geschlossen", "n5-07": "N5-07 · Geschlossen" }
            for (const id in want) {
                verify(texts(house(r, id)).indexOf(want[id]) >= 0, id + ": " + texts(house(r, id)).join("|"))
            }
            verify(texts(house(r, "n5-01")).indexOf("2 fällig") >= 0)
        }

        function test_a_house_has_one_reading_and_says_whether_it_is_selected() {
            const r = page()
            compare(house(r, "n5-01").Accessible.name, "N5-01, Grüßen, erledigt, 2 fällig")
            compare(house(r, "n5-03").Accessible.name, "N5-03, Konbini, du bist hier")
            compare(house(r, "n5-03").Accessible.role, Accessible.Button)
            compare(house(r, "n5-03").Accessible.selected, true)
            compare(house(r, "n5-04").Accessible.selected, false)
        }

        function test_at_first_the_bar_shows_the_current_unit_and_its_talks() {
            const r = page()
            const t = texts(bar(r))
            verify(t.indexOf("Konbini") >= 0, t.join("|"))
            verify(t.indexOf("Ich kann Konbini.") >= 0)
            button(bar(r), "Nach dem Preis fragen").clicked()
            compare(r.talks[0], "n5-03-b")
        }

        function test_one_talk_is_a_way_in_and_a_due_unit_has_its_review() {
            const r = page()
            mouseClick(house(r, "n5-01"))
            compare(house(r, "n5-01").Accessible.selected, true)
            compare(house(r, "n5-03").Accessible.selected, false)
            compare(r.talks.length, 0)
            button(bar(r), "Wiederholung · ◆ 2 fällig").clicked()
            compare(r.kaiwa.last("openReview")[0], "n5-01")
            const again = button(bar(r), "Hineingehen")
            compare(again.emphasis, KanteButton.Emphasis.Normal, "a button also where all is done")
            again.clicked()
            compare(r.talks[0], "n5-01-a")
        }

        function test_a_locked_house_shows_its_condition_instead() {
            const r = page()
            mouseClick(house(r, "n5-06"))
            const t = texts(bar(r))
            verify(t.indexOf("Geschlossen: nach Familie (N5-05)") >= 0, t.join("|"))
            verify(t.indexOf("Ich kann Bahnhof.") < 0)
            verify(!button(bar(r), "Hineingehen"))
        }

        function test_enter_and_space_select() {
            const r = page()
            house(r, "n5-04").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            tryCompare(house(r, "n5-04").Accessible, "selected", true)
            house(r, "n5-05").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            tryCompare(house(r, "n5-05").Accessible, "selected", true)
        }

        // Not through all houses to the bar: Enter on the selected one goes there.
        function test_enter_on_the_selected_house_goes_to_the_bar() {
            const r = page()
            house(r, "n5-03").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            verify(button(bar(r), "Zahlen").activeFocus)
            compare(r.talks.length, 0)

            // A closed one has nothing to press.
            house(r, "n5-06").clicked()
            house(r, "n5-06").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            verify(house(r, "n5-06").activeFocus)
        }

        function test_a_double_click_does_what_the_view_says() {
            const r = page()
            mouseDoubleClickSequence(house(r, "n5-01"))
            compare(r.kaiwa.last("openReview")[0], "n5-01")
            mouseDoubleClickSequence(house(r, "n5-04"))
            compare(r.talks[0], "n5-04-a")
            mouseDoubleClickSequence(house(r, "n5-06"))
            compare(r.talks.length, 1)
        }

        function test_tab_follows_the_way_and_reaches_the_bar() {
            const r = page()
            house(r, "n5-01").forceActiveFocus(Qt.TabFocusReason)
            for (const id of ["n5-02", "n5-03", "n5-04", "n5-05", "n5-06", "n5-07"]) {
                keyClick(Qt.Key_Tab)
                verify(house(r, id).activeFocus, id)
            }
            keyClick(Qt.Key_Tab)
            verify(button(bar(r), "Zahlen").activeFocus)
        }

        function test_the_way_is_a_snake_data() {
            return [{ tag: "three", width: 1000, columns: 3 }, { tag: "two", width: 700, columns: 2 },
                    { tag: "one", width: 533, columns: 1 }]
        }
        function test_the_way_is_a_snake(data) {
            const r = page(null, data.width)
            const first = at(r, "n5-01")
            const next = at(r, "n5-02")
            if (data.columns === 1) {
                compare(next.x, first.x)
                verify(next.y > first.y)
                return
            }
            compare(next.y, first.y)
            verify(next.x > first.x)
            // The second row starts below the end of the first and runs back.
            const last = at(r, "n5-0" + data.columns)
            const turn = at(r, "n5-0" + (data.columns + 1))
            compare(turn.x, last.x)
            verify(turn.y > last.y)
            verify(at(r, "n5-0" + (data.columns + 2)).x < turn.x)
        }

        // A dot of the road between two houses is really on the screen, along the row and down.
        function test_the_road_is_seen_between_the_houses() {
            const r = page()
            wait(100)
            const image = grabImage(r.page)
            const ground = image.pixel(1, r.page.height / 2)
            const dots = (x0, x1, y0, y1) => {
                let n = 0
                for (let x = x0; x < x1; x++) {
                    for (let y = y0; y < y1; y++) {
                        n += Qt.colorEqual(image.pixel(x, y), ground) ? 0 : 1
                    }
                }
                return n
            }
            const size = KanteStyle.unit(8) * KanteStyle.unit(8)
            const one = at(r, "n5-01"), two = at(r, "n5-02"), three = at(r, "n5-03"), four = at(r, "n5-04")
            const width = house(r, "n5-01").width
            verify(dots(one.x + width, two.x, one.y, one.y + width / 2) >= size, "along the row")
            verify(dots(three.x, three.x + width, three.y + house(r, "n5-03").height, four.y) >= size, "down")
        }

        function test_only_the_current_house_moves_and_has_its_character() {
            const r = page()
            tryVerify(() => picture(r, "n5-03") !== null && picture(r, "n5-04") !== null)
            const here = picture(r, "n5-03")
            compare(here.who, "kasse")
            compare(here.vacant, false)
            compare(here.moving, true)
            tryVerify(() => here.frames > 0)
            const other = picture(r, "n5-04")
            compare(other.vacant, true)
            compare(other.who, "")
            compare(other.moving, false)
            compare(other.frames, 0)

            r.page.windowActive = false
            compare(here.moving, false)
            r.page.windowActive = true
            KanteStyle.motion = false
            compare(here.moving, false)
        }

        function test_a_place_without_a_pixel_picture_keeps_its_image() {
            const r = page()
            tryVerify(() => picture(r, "n5-02") !== null)
            const image = find(house(r, "n5-02"), "houseImage")
            verify(image.visible)
            compare(String(image.source), "qrc:/kaiwa/places/cafe.svg")
            verify(!find(house(r, "n5-01"), "houseImage").visible)
        }

        // /LL020/: houses far below are drawn when they come near.
        function test_the_current_house_is_scrolled_into_view_and_far_ones_wait() {
            const many = []
            for (let i = 1; i <= 60; i++) {
                const n = "N5-" + String(i).padStart(2, "0")
                many.push(root.unit(n, "Einheit " + i, i < 25 ? "done" : i === 25 ? "current" : "locked"))
            }
            const r = page([root.level("N5 · A1", many)], 1000, 700)
            const flick = find(r.page, "pathScroll").contentItem
            tryVerify(() => flick.contentY > 0)
            // The tiles lay their words out with the next frames, and the page follows.
            tryVerify(() => {
                const top = at(r, "n5-25").y
                return top >= 0 && top + house(r, "n5-25").height <= flick.height
            })
            tryVerify(() => picture(r, "n5-25") !== null)
            verify(picture(r, "n5-60") === null)
        }

        // K-02: back from a talk that opened the next house, the page goes along, whatever was picked.
        function test_a_finished_unit_moves_the_page_on() {
            const street = here => {
                const all = []
                for (let i = 1; i <= 60; i++) {
                    all.push(root.unit("N5-" + String(i).padStart(2, "0"), "Einheit " + i,
                                       i < here ? "done" : i === here ? "current" : "locked"))
                }
                return [root.level("N5 · A1", all)]
            }
            const r = page(street(6), 1000, 700)
            const flick = find(r.page, "pathScroll").contentItem
            house(r, "n5-06").clicked()
            verify(texts(bar(r)).indexOf("Einheit 6") >= 0)

            // A review changes the path too, but not where the learner is.
            house(r, "n5-02").clicked()
            r.kaiwa.path = JSON.stringify(street(6))
            verify(texts(bar(r)).indexOf("Einheit 2") >= 0, "the pick stays")

            r.kaiwa.path = JSON.stringify(street(25))
            tryVerify(() => texts(bar(r)).indexOf("Einheit 25") >= 0)
            tryVerify(() => {
                const top = at(r, "n5-25").y
                return top >= 0 && top + house(r, "n5-25").height <= flick.height
            })
        }

        function test_the_bar_stays_small_in_a_low_window() {
            const r = page(null, 700, 420)
            const t = texts(bar(r))
            verify(t.indexOf("Ich kann Konbini.") < 0, t.join("|"))
            verify(button(bar(r), "Zahlen"))
            verify(bar(r).height < r.page.height / 2)
        }
    }
}
