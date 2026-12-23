import QtQuick
import QtTest
import Kante
import "tree.js" as Tree

// The look back at the end of a talk (/LF608/, mara_look_back): the sentences that worked,
// the goodbye, the daily goal, a new stamp (/LF613/) and the ways on.
// Run: tools/qml-tests.sh.
ConversationTest {
    id: t

    SignalSpy { id: done; target: t.page; signalName: "done" }
    SignalSpy { id: today; target: t.page; signalName: "showToday" }

    TestCase {
        name: "TalkSummary"
        when: windowShown

        readonly property var recorded: ({
            xp: 30, xpWhy: [], minutes: 4, newItems: 1, scenarioDone: true,
            unaided: [{ text: "駅はどこですか。", segments: [{ text: "駅", reading: "えき" }, { text: "はどこですか。" }] }],
            farewell: "では、また。",
            goal: { spoken: 3, value: 5, met: false, streak: 2, fraction: 0.6 },
            stamp: { place: "bahnhof", name: "Bahnhof", markup: "{駅|えき}" },
            next: "n5-07-mise"
        })

        function init() {
            KanteStyle.kind = KanteStyle.Kind.System
            KanteStyle.motion = false
            t.conv.finished = false
            t.conv.summary = ""
            t.conv.recorded = ""
            t.conv.voiceOn = true
            t.conv.voice = "Kokoro"
            t.conv.calls = []
            done.clear()
            today.clear()
        }
        function cleanupTestCase() {
            KanteStyle.motion = true
        }

        function finish(changes) {
            t.conv.recorded = JSON.stringify(Object.assign({}, recorded, changes || {}))
            t.conv.summary = JSON.stringify({ goalsMet: 1, goalsTotal: 1, top: [], review: [], spoken: 3, typed: 0, helps: 0 })
            t.conv.finished = true
        }
        function named(name) {
            return t.find(i => i.objectName === name)
        }
        function shown(name) {
            const item = named(name)
            return item !== null && item.visible
        }

        function test_the_sentences_that_worked_or_nothing() {
            finish()
            verify(shown("unaided"))
            verify(Tree.find(named("unaided"), i => i.segments !== undefined && i.text === "駅はどこですか。"))
            finish({ unaided: [] })
            verify(!shown("unaided"))
        }

        function test_the_goodbye_is_spoken_once() {
            finish()
            verify(shown("farewell"))
            tryCompare(t.conv, "calls", [["sayFarewell", "では、また。"]])
            // A mark on the summary records the talk anew.
            finish({ xp: 40 })
            wait(20)
            compare(t.conv.count("sayFarewell"), 1)
        }

        function test_no_goodbye_aloud_when_muted() {
            t.conv.voiceOn = false
            finish()
            wait(20)
            compare(t.conv.count("sayFarewell"), 0)
            verify(shown("farewell"))
        }

        function test_the_goal_is_full_at_once_without_motion() {
            finish()
            const bar = named("goalBar")
            compare(bar.value, 0.6)
            verify(!named("goalLantern").lit)
            verify(Tree.find(named("goal"), i => i.text === "3 von 5 Minuten" && i.visible))
            finish({ goal: { spoken: 6, value: 5, met: true, streak: 3, fraction: 1 } })
            compare(bar.value, 1)
            verify(named("goalLantern").lit)
            verify(Tree.find(named("goal"), i => i.text === "Tagesziel erreicht · 3 Tage in Folge" && i.visible))
        }

        function test_the_goal_fills_with_motion() {
            // Only Kante's own styles move.
            KanteStyle.kind = KanteStyle.Kind.Kante
            KanteStyle.motion = true
            if (!KanteStyle.animate) {
                skip("this platform does not animate")
            }
            finish()
            verify(named("goalBar").value < 0.6)
            tryVerify(() => named("stampMark").opacity < 1, 1000, "the stamp lands")
            tryCompare(named("goalBar"), "value", 0.6, 3000)
            tryCompare(named("stampMark"), "opacity", 1, 3000)
        }

        // It would land unseen below the window's edge.
        function test_the_stamp_lands_in_view() {
            finish()
            wait(100)
            const view = t.page.flickable
            const y = named("stampMark").mapToItem(view, 0, 0).y
            verify(y >= 0 && y + named("stampMark").height <= view.height, "the stamp is at " + y)
        }

        function test_nothing_more_can_be_said() {
            verify(t.answerField().visible)
            finish()
            verify(!t.answerField().visible)
        }

        function test_the_stamp_comes_down_once() {
            finish()
            const stamp = named("stampMark")
            verify(shown("newStamp"))
            compare(stamp.scale, 1)
            compare(stamp.opacity, 1)
            verify(Tree.find(named("newStamp"), i => i.text === "Neuer Stempel: Bahnhof"))
            KanteStyle.motion = true
            finish({ xp: 40 })
            compare(stamp.opacity, 1, "it does not come down again")
        }

        function test_no_goal_and_no_stamp_without_gamification() {
            finish({ goal: null, stamp: null, xp: null })
            verify(!shown("goal"))
            verify(!shown("newStamp"))
            verify(shown("unaided"))
        }

        // A talk is done after two good rounds: the path then offers the same one.
        function test_the_same_talk_is_named_so() {
            t.conv.scenario = recorded.next
            finish()
            verify(t.button("Noch einmal"))
            verify(!t.button("Nächstes Gespräch"))
            t.conv.scenario = ""
        }

        function test_the_next_talk_or_back_to_today() {
            finish()
            const next = t.button("Nächstes Gespräch")
            verify(next)
            next.clicked()
            compare(JSON.stringify(t.conv.last("start")), JSON.stringify(["n5-07-mise"]))
            compare(done.count, 0)

            finish({ next: null })
            verify(!t.button("Nächstes Gespräch"))
            const back = t.button("Zurück zu Heute")
            compare(back.emphasis, KanteButton.Emphasis.Primary)
            back.clicked()
            compare(today.count, 1)
            compare(done.count, 1)
        }
    }
}
