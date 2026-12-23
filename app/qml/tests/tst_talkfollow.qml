import QtQuick
import QtTest
import Kante

// The newest line stays in view as the talk grows (TalkFollow.qml), and the end shows the
// summary from its heading on. Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    TestCase {
        name: "TalkFollow"
        when: windowShown

        readonly property var view: t.page.flickable

        function init() {
            KanteStyle.motion = false
            t.conv.finished = false
            t.conv.summary = ""
            t.conv.recorded = ""
            t.conv.notice = ""
            show(1)
            view.contentY = view.originY - view.topMargin
        }
        function cleanupTestCase() {
            KanteStyle.motion = true
        }

        function show(n, last) {
            const turns = []
            for (let i = 0; i < n; ++i) {
                turns.push({ who: i % 2 === 0 ? "character" : "learner", text: "コーヒーが好きです。",
                             markup: "コーヒーが好きです。", corrections: [], typed: true })
            }
            Object.assign(turns[n - 1], last || {})
            t.conv.turns = JSON.stringify(turns)
            wait(50)
        }
        // How much of the content lies below the window's edge.
        function below() {
            return Math.max(0, view.originY + view.contentHeight + view.bottomMargin - view.height - view.contentY)
        }

        function test_a_new_line_comes_into_view() {
            show(6)
            verify(view.contentHeight > view.height)
            verify(below() < 2, "hidden below: " + below())
        }

        // The tutor answers seconds after the learner's line.
        function test_a_late_answer_is_followed() {
            show(6, { pending: true })
            wait(700)
            const before = view.contentHeight
            show(6, { text: "コーヒーが好きです。".repeat(20), markup: "コーヒーが好きです。".repeat(20) })
            tryVerify(() => view.contentHeight > before)
            tryVerify(() => below() < 2)
        }

        function test_who_reads_further_up_stays_there() {
            show(8)
            view.contentY = 100
            show(8, { text: "コーヒーが好きです。".repeat(20), markup: "コーヒーが好きです。".repeat(20) })
            compare(view.contentY, 100)
            show(9)
            verify(below() < 2, "the next line is followed again: " + below())
        }

        function test_the_end_shows_the_summary_from_its_heading() {
            show(8)
            t.conv.recorded = JSON.stringify({ xp: 30, xpWhy: [], minutes: 4, newItems: 1, scenarioDone: true,
                unaided: [], farewell: "では、また。", goal: null, stamp: null, next: "" })
            t.conv.summary = JSON.stringify({ goalsMet: 1, goalsTotal: 1, top: [], review: [], spoken: 3, typed: 0, helps: 0 })
            t.conv.finished = true
            wait(100)
            const heading = t.find(i => i.text === "Bilanz" && i.visible)
            const y = heading.mapToItem(view, 0, 0).y
            verify(y >= 0 && y < view.height / 2, "the heading is at " + y)
        }

        // A talk that was not saved says so above the summary: that comes first.
        function test_a_failure_at_the_end_is_in_view() {
            show(8)
            t.conv.notice = "Die Platte ist voll."
            // Long enough to scroll the message out of view.
            t.conv.recorded = JSON.stringify({ xp: 30, xpWhy: Array(20).fill("Grund"), minutes: 4, newItems: 1, scenarioDone: true,
                unaided: [], farewell: "では、また。", goal: null, stamp: null, next: "" })
            t.conv.summary = JSON.stringify({ goalsMet: 1, goalsTotal: 1, top: [], review: [], spoken: 3, typed: 0, helps: 0 })
            t.conv.finished = true
            wait(100)
            const y = t.find(i => i.text === "Die Platte ist voll." && i.visible).mapToItem(view, 0, 0).y
            verify(y >= 0 && y < view.height, "the message is at " + y)
        }
    }
}
