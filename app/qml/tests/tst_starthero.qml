import QtQuick
import QtTest
import org.shrippen.kaiwa
import Kante
import "tree.js" as Tree

// The top of the start page: the place of the next talk with its character (StartHero), the
// week's lanterns (StartLanterns) and the mail. Run: tools/qml-tests.sh.
Item {
    id: root
    width: 1000
    height: 700

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }
    Component { id: spy; SignalSpy { } }
    Hearing { id: shared }

    readonly property var waiting: ({
        name: "山田 · Yamada", role: "Kasse", face: "kasse", place: "konbini",
        markup: "いらっしゃいませ！", meaning: "Willkommen!", voice: "jf_a"
    })
    readonly property var view: ({
        gamification: true, placed: true, goalSpoken: 2, goalRest: "von 5 Minuten gesprochen",
        goalValue: 5, due: 7, reviewMinutes: 4, refresher: false,
        next: { id: "n5-03-a", title: "An der Konbini", unit: "N5-03", canDo: "Ich kann zahlen." },
        week: { labels: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"], minutes: [6, 5, 3, 0, 0, 0, 0],
                met: [true, true, false, false, false, false, false], today: 2 },
        cards: { waiting: waiting }
    })
    readonly property var sentence: ({
        markup: "お願いします。", meaning: "Bitte.", voice: "jf_a", from: "next", unit: "N5-03"
    })

    TestCase {
        name: "StartHero"
        when: windowShown

        function init() {
            KanteStyle.motion = true
            shared.calls = []
            shared.note = ""
        }

        function page(view, width, height) {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.today = JSON.stringify(view)
            const p = createTemporaryObject(appWindow.start, root,
                { kaiwa: kaiwa, hearing: shared, width: width || 1000, height: height || 700 })
            const hero = find(p, "startHero")
            if (hero) {
                hero.windowActive = true
            }
            return p
        }
        function find(p, name) {
            return Tree.find(p, n => n.objectName === name)
        }
        function texts(item) {
            const all = []
            Tree.find(item, n => { if (n.visible && typeof n.text === "string") { all.push(n.text) } return false })
            return all
        }
        function at(p, name) {
            const item = find(p, name)
            const pos = item.mapToItem(p, 0, 0)
            return Qt.rect(pos.x, pos.y, item.width, item.height)
        }

        function test_it_shows_who_waits_in_the_place() {
            const p = page(view)
            const picture = find(p, "heroPicture")
            compare(picture.place, "konbini")
            compare(picture.who, "kasse")
            compare(picture.mood, "neutral")
            compare(picture.mouth.y, 0)
            verify(!find(p, "heroFace").visible)
            const t = texts(p)
            for (const want of ["An der Konbini", "Ich kann zahlen.", "山田 · Yamada", "Anhören", "Hineingehen"]) {
                verify(t.indexOf(want) >= 0, want + ": " + t.join("|"))
            }
            verify(find(p, "heroLabel").text === "Als Nächstes · N5-03")
            compare(find(p, "heroLine").markup, "いらっしゃいませ！")
            compare(find(p, "heroStage").Accessible.name, "山田 · Yamada, Kasse")
            verify(picture.Accessible.ignored)
            verify(t.indexOf("Gespräch starten") < 0 && t.indexOf("Wartet auf dich") < 0)
        }

        function test_a_unit_named_like_its_talk_is_said_once() {
            const same = Object.assign({}, view, { next: Object.assign({}, view.next, { unit: view.next.title }) })
            compare(find(page(same), "heroLabel").text, "Als Nächstes")
        }

        function test_listen_and_go_in() {
            const p = page(view)
            find(p, "heroListen").clicked()
            compare(shared.calls, [["いらっしゃいませ！", "jf_a"]])
            const talks = []
            p.talk.connect((scenario, resume) => talks.push([scenario, resume]))
            find(p, "heroGo").clicked()
            compare(talks, [["n5-03-a", false]])
            p.kaiwa.lang = "en"
            verify(texts(p).indexOf("Go in") >= 0)
        }

        function test_a_missing_voice_is_said_at_the_button() {
            const p = page(view)
            shared.note = "Die Stimme fehlt."
            const note = find(p, "heroNote")
            verify(!note.visible, "nobody asked here")
            find(p, "heroListen").clicked()
            verify(note.visible)
            compare(note.text, "Die Stimme fehlt.")
        }

        function test_the_note_shows_only_where_listen_was_pressed_last() {
            const p = page(Object.assign({}, view, { cards: { waiting: waiting, sentence: sentence } }))
            const atHero = find(p, "heroNote")
            const atCard = find(p, "sentenceNote")
            shared.note = "Die Stimme fehlt."
            verify(!atHero.visible && !atCard.visible, "nobody asked")
            find(p, "heroListen").clicked()
            verify(atHero.visible && !atCard.visible, "asked at the hero")
            find(p, "sentenceListen").clicked()
            verify(!atHero.visible && atCard.visible, "asked at the card")
            find(p, "heroListen").clicked()
            verify(atHero.visible && !atCard.visible, "asked at the hero again")
        }

        function test_the_picture_is_whole_data() {
            return [{ tag: "wide", width: 1000, height: 700, beside: true },
                    { tag: "large", width: 1400, height: 900, beside: true },
                    { tag: "compact", width: 533, height: 700, beside: false }]
        }
        function test_the_picture_is_whole(data) {
            root.width = data.width
            const p = page(view, data.width, data.height)
            // The test window is never compact.
            find(p, "startHero").compact = !data.beside
            const picture = find(p, "heroPicture")
            tryVerify(() => picture.height > 0)
            wait(50)
            compare(picture.width, 2 * picture.height)
            const shot = at(p, "heroPicture")
            const go = at(p, "heroGo")
            verify(shot.x >= 0 && shot.x + shot.width <= data.width)
            verify(go.x + go.width <= data.width)
            if (data.beside) {
                verify(picture.width <= data.width * 0.62)
                verify(picture.height <= data.height * 0.44)
                verify(go.x >= shot.x + shot.width, "text on the picture")
            } else {
                verify(picture.width >= data.width - 2)
                verify(go.y >= shot.y + shot.height, "text on the picture")
            }
            root.width = 1000
        }

        function test_a_place_not_drawn_shows_the_face() {
            const p = page(Object.assign({}, view, { cards: { waiting: Object.assign({}, waiting, { place: "cafe" }) } }))
            const face = find(p, "heroFace")
            tryVerify(() => face.visible && face.height > 0)
            compare(face.face, "kasse")
            compare(face.width, face.height)
            verify(!find(p, "heroPicture").visible)
        }

        function test_it_moves_only_where_it_may_data() {
            return [{ tag: "inactive window" }, { tag: "motion off" }, { tag: "scrolled away" }]
        }
        function test_it_moves_only_where_it_may(data) {
            const many = Array.from({ length: 200 }, (_, i) => ({ id: "f" + i, topic: "Ein langes Thema " + i }))
            const p = page(Object.assign({}, view, { free: many }))
            const picture = find(p, "heroPicture")
            tryVerify(() => picture.frames > 2)
            verify(picture.moving)
            if (data.tag === "inactive window") {
                find(p, "startHero").windowActive = false
            } else if (data.tag === "motion off") {
                KanteStyle.motion = false
            } else {
                tryVerify(() => p.contentItem.contentHeight > 2 * p.height)
                p.contentItem.contentY = p.contentItem.contentHeight - p.height
            }
            tryVerify(() => !picture.moving)
            const frames = picture.frames
            wait(150)
            compare(picture.frames, frames)
        }

        function test_without_a_next_talk_there_is_no_hero() {
            const p = page(Object.assign({}, view, { next: null, cards: {} }))
            verify(!find(p, "startHero").visible)
        }

        // One lantern a day, lit where the goal was met; today's in word and weight.
        function test_a_lantern_for_every_day() {
            const p = page(view)
            const lanterns = Tree.findAll(p, n => n.objectName === "lantern")
            compare(lanterns.length, 7)
            compare(lanterns.map(l => l.lit), [true, true, false, false, false, false, false])
            compare(lanterns[0].Accessible.name, "Mo: 6 Minuten, Ziel erreicht")
            compare(lanterns[2].Accessible.name, "Mi, heute: 3 Minuten")
            const days = Tree.findAll(p, n => n.objectName === "lanternDay")
            compare(days.map(d => d.font.bold), [false, false, true, false, false, false, false])
            const t = texts(p)
            verify(t.indexOf("Deine Laternen") >= 0, t.join("|"))
            verify(t.indexOf("Leuchtet, wenn das Tagesziel geschafft ist. Heute: 2 von 5 Minuten.") >= 0, t.join("|"))
            verify(t.indexOf("Tagesziel") >= 0)
            p.kaiwa.lang = "en"
            verify(texts(p).indexOf("Lights up when the daily goal is met. Today: 2 of 5 minutes.") >= 0, texts(p).join("|"))
        }

        function test_one_minute_is_singular() {
            const one = Object.assign({}, view, {
                week: Object.assign({}, view.week, { minutes: [1, 0, 0, 0, 0, 0, 0] }) })
            const p = page(one)
            const lantern = Tree.findAll(p, n => n.objectName === "lantern")[0]
            compare(lantern.Accessible.name, "Mo: 1 Minute, Ziel erreicht")
            p.kaiwa.lang = "en"
            compare(lantern.Accessible.name, "Mo: 1 minute, goal met")
        }

        function test_the_lanterns_hang_apart() {
            const p = page(view)
            const lanterns = Tree.findAll(p, n => n.objectName === "lantern")
            tryVerify(() => lanterns[1].x - lanterns[0].x >= lanterns[0].children[0].width + KanteStyle.unit(6),
                      1000, "step " + (lanterns[1].x - lanterns[0].x))
        }

        function test_without_gamification_no_lanterns() {
            const p = page(Object.assign({}, view, { gamification: false }))
            verify(!find(p, "startLanterns").visible)
        }

        function test_the_mail() {
            const p = page(view)
            const t = texts(p)
            verify(t.indexOf("Post für dich") >= 0, t.join("|"))
            verify(t.indexOf("7 Wörter und Wendungen sind fällig, etwa 4 Minuten.") >= 0)
            const tabs = []
            p.showTab.connect(tab => tabs.push(tab))
            find(p, "mailOpen").clicked()
            compare(tabs, ["review"])
        }

        // Paper is the lighter of page and text in every style. The app always prefers dark; the
        // platform's theme here is light, so System and Kante Light have a light page.
        function test_the_letter_is_paper_in_every_style_data() {
            return [{ tag: "system", kind: KanteStyle.Kind.System, dark: true },
                    { tag: "kante light", kind: KanteStyle.Kind.KanteLight, dark: true },
                    { tag: "kante", kind: KanteStyle.Kind.Kante, dark: true },
                    { tag: "kante, light colours", kind: KanteStyle.Kind.Kante, dark: false }]
        }
        function test_the_letter_is_paper_in_every_style(data) {
            const letter = find(page(view), "letter")
            const kind = KanteStyle.kind
            const dark = KanteStyle.preferDark
            KanteStyle.kind = data.kind
            KanteStyle.preferDark = data.dark
            const paper = letter.colors.p.hslLightness
            KanteStyle.kind = kind
            KanteStyle.preferDark = dark
            verify(paper > 0.7, "paper " + paper)
        }

        function test_one_due_is_singular() {
            const p = page(Object.assign({}, view, { due: 1, reviewMinutes: 1 }))
            verify(texts(p).indexOf("1 Wort oder Wendung ist fällig, etwa 1 Minute.") >= 0, texts(p).join("|"))
            p.kaiwa.lang = "en"
            verify(texts(p).indexOf("1 word or phrase is due, about 1 minute.") >= 0, texts(p).join("|"))
            const two = page(Object.assign({}, view, { due: 2, reviewMinutes: 1 }))
            verify(texts(two).indexOf("2 Wörter und Wendungen sind fällig, etwa 1 Minute.") >= 0, texts(two).join("|"))
        }

        // Words and review share the voice: what fails there says nothing here.
        function test_leaving_the_page_forgets_who_asked() {
            const p = page(view)
            find(p, "heroListen").clicked()
            p.visible = false
            shared.note = "Die Stimme fehlt."
            p.visible = true
            verify(!find(p, "heroNote").visible)
        }

        function test_after_a_break_the_mail_welcomes_back() {
            const t = texts(page(Object.assign({}, view, { refresher: true })))
            verify(t.indexOf("Willkommen zurück") >= 0, t.join("|"))
            verify(t.indexOf("Post für dich") < 0)
        }
    }
}
