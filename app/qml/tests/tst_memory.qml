import QtQuick
import QtTest
import "tree.js" as Tree

// /LF123/: the settings tile "Was sich die Figuren merken" lists each character's keywords
// with "Löschen" and all of them with "Alles löschen"; an empty memory says so. Run:
// tools/qml-tests.sh.
Item {
    id: root
    width: 640
    height: 480

    PageWindow { id: appWindow }
    Component { id: appObject; AppObject { } }

    TestCase {
        name: "MemoryTile"
        when: windowShown

        readonly property var memory: ({
            total: 3,
            characters: [
                { character: "田中 · Tanaka", name: "Tanaka", keywords: [
                    { keyword: "コーヒー", reading: "こーひー", date: "18.12." },
                    { keyword: "ビール", reading: "", date: "17.12." } ] },
                { character: "山田 · Yamada", name: "Yamada", keywords: [
                    { keyword: "おにぎり", reading: "おにぎり", date: "12.12." } ] }
            ]
        })

        function page(memory) {
            const kaiwa = createTemporaryObject(appObject, root)
            kaiwa.profile = JSON.stringify({ goal: {} })
            const p = createTemporaryObject(appWindow.settings, root, { kaiwa: kaiwa, width: root.width, height: root.height })
            const store = tile(p).store
            store.view = JSON.stringify(memory)
            return { kaiwa: kaiwa, page: p, store: store }
        }

        function tile(p) {
            return Tree.find(p, i => i.settingGroup === true && i.title === "Was sich die Figuren merken")
        }

        function button(item, text, name) {
            return Tree.find(item, i => i.text === text && i.clicked !== undefined && (name === undefined || i.Accessible.name === name))
        }

        function click(p, item) {
            const flick = Tree.find(p, i => i.flickableDirection === Flickable.VerticalFlick)
            flick.contentY = item.mapToItem(flick.contentItem, 0, 0).y - 250
            mouseClick(item)
        }

        function test_each_character_lists_its_keywords() {
            const t = page(memory)
            const group = tile(t.page)
            verify(group !== null, "no tile")
            compare(group.countText, "3 Stichworte")
            for (const w of ["Tanaka", "Yamada", "コーヒー", "ビール", "おにぎり"]) {
                verify(Tree.find(group, i => i.text === w) !== null, w + " not shown")
            }
            verify(Tree.find(group, i => i.text === "Noch nichts gemerkt." && i.visible) === null)
        }

        function test_a_keyword_is_deleted_with_its_character() {
            const t = page(memory)
            const del = button(tile(t.page), "Löschen", "Löschen: ビール (Tanaka)")
            verify(del !== null, "no delete button for ビール")
            click(t.page, del)
            compare(JSON.stringify(t.store.last("forget")), JSON.stringify(["田中 · Tanaka", "ビール"]))
        }

        function test_everything_is_deleted_with_one_button() {
            const t = page(memory)
            click(t.page, button(tile(t.page), "Alles löschen"))
            compare(t.store.count("forgetAll"), 1)
        }

        function test_the_list_is_read_when_the_tile_is_made_and_when_the_profile_changes() {
            const t = page({ total: 0, characters: [] })
            compare(t.store.count("reload"), 1)
            t.kaiwa.profile = JSON.stringify({ goal: {}, name: "Lena" })
            compare(t.store.count("reload"), 2)
        }

        function test_a_failure_is_said() {
            const t = page(memory)
            t.store.error = "Das Profil ließ sich nicht ändern"
            const line = Tree.find(tile(t.page), i => i.text === "Das Profil ließ sich nicht ändern")
            verify(line !== null && line.visible, "the failure is not shown")
        }

        function test_an_empty_memory_says_so_and_offers_no_deletion() {
            const t = page({ total: 0, characters: [] })
            const group = tile(t.page)
            const empty = Tree.find(group, i => i.text === "Noch nichts gemerkt.")
            verify(empty !== null && empty.visible, "no empty note")
            const all = button(group, "Alles löschen")
            verify(all === null || !all.visible, "delete all without anything to delete")
            compare(group.countText, "")
        }
    }
}
