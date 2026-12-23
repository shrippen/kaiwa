import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// Kaiwa's window (Lastenheft Kap. 7): tabs for today, the learning path, review, words, profile and
// settings; a conversation opens as its own page on top. The GUI comes from Kante (/LL301/;
// the CI checks the copy against the commit in kante.ref). A new profile starts in Kante; System and
// Kante Light from the settings.
//
// Screenshot mode: --shot out.png [--view start|path|review|words|profile|settings|talk|place]
// [--scenario id] [--resume] [--say "a|b|wav:file|?|!|~|read:KK|translate:N"] [--kind 0|1|2]
// [--light 0|1] [--check-text]. Only in a build with the feature `demo` (kaiwa.demoBuild); a
// package has none of these switches.
Kirigami.ApplicationWindow {
    id: root
    width: Number(arg("--width", "900"))
    height: Number(arg("--height", "760"))
    minimumWidth: narrowest
    visible: true
    title: "Kaiwa"

    // Narrower, the views lose their layout; every view is checked at this width (/LL303/:
    // 800 px on a screen scaled by 150 %).
    readonly property int narrowest: 533
    // Below this, settings put the control under its title and the conversation puts the
    // talk button on a line of its own.
    readonly property int compactBelow: 700
    readonly property bool compact: width < compactBelow

    readonly property var args: Qt.application.arguments
    function arg(name, fallback) {
        if (!kaiwa.demoBuild)
            return fallback
        var i = args.indexOf(name)
        return i >= 0 && i + 1 < args.length ? args[i + 1] : fallback
    }
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }

    // Kante's own words (what a screen reader hears) in the language of the app (words.qrc).
    Binding {
        target: Qt
        property: "uiLanguage"
        value: kaiwa.lang
    }

    // With --check-text the screenshot mode says which texts of the page do not fit: elided,
    // wider than their place, or beyond the window's right edge (hinnerk_font, /LL202/;
    // tools/font-160.sh runs it at 160 % and reads the lines). Text fields are left out:
    // their text scrolls. So are the section tabs of a page's sticky header (objectName
    // "sectionTabs"), for the window's edge only: they scroll sideways, past the edge on
    // purpose. The main tabs stay checked.
    readonly property var edge: ({ window: "window", scrolls: "scrolls" })
    function unfitTexts(item, found, edgeOf) {
        if (!item || item.visible === false)
            return found
        if (typeof item.text === "string" && item.text.length > 0 && item.cursorPosition === undefined
                && item.contentWidth !== undefined) {
            var what = item.truncated === true ? "elided"
                : item.contentWidth > item.width + 1 ? "wider than its place"
                : edgeOf === edge.window && item.mapToItem(null, item.width, 0).x > root.width + 1 ? "beyond the window"
                : ""
            if (what.length > 0)
                found.push(what + ": " + item.text.replace(/\s+/g, " ").substring(0, 60))
        }
        var below = item.objectName === "sectionTabs" ? edge.scrolls : edgeOf
        var kids = item.children || []
        for (var i = 0; i < kids.length; i++)
            unfitTexts(kids[i], found, below)
        return found
    }
    function checkText(item) {
        if (!kaiwa.demoBuild || args.indexOf("--check-text") < 0)
            return
        var found = unfitTexts(item, [], edge.window)
        for (var i = 0; i < found.length; i++)
            console.log("kaiwa-text: " + found[i])
        console.log("kaiwa-text-checked: " + found.length)
    }

    KaiwaApp {
        id: kaiwa
        Component.onCompleted: refresh()
    }
    // For the pages built in a Loader: there the name `kaiwa` would be the page's own property.
    readonly property var app: kaiwa
    readonly property var profile: kaiwa.profile.length > 0 ? JSON.parse(kaiwa.profile) : ({})

    readonly property int styleKind: arg("--kind", "") !== "" ? Number(arg("--kind", "0")) : (profile.style || 0)
    Binding { target: KanteStyle; property: "kind"; value: root.styleKind }
    Binding { target: KanteStyle; property: "preferDark"; value: root.arg("--light", "0") !== "1" }
    // Pixel stairs instead of the cut, as the pictures are drawn.
    Binding { target: KanteStyle; property: "corners"; value: KanteStyle.Corners.Stepped }

    readonly property string shot: arg("--shot", "")
    readonly property var views: ["start", "path", "review", "words", "profile", "settings"]

    // The page is made here, under an item: the stack would make it under a plain object, and
    // Qt warns that the graphical object is not in the scene. It is gone with the pop (`done`).
    // The one voice for the sentence cards, the words and the review: a second `Hearing` would
    // load the model again and speak over the first. It goes after the profile's idle time
    // (/LL012/), as the conversation's does.
    Hearing {
        id: hearing
    }
    // As `app`: a page has a property of that name, and `hearing: hearing` can mean the page's own.
    readonly property var voice: hearing
    Timer {
        interval: 60000
        running: true
        repeat: true
        onTriggered: hearing.idle()
    }

    function pushTalk(props) {
        // Whichever page started it: a talk holds the voice, the pages' listening does not (/LF510/).
        hearing.release()
        pageStack.push(talkPage.createObject(pageStack, props))
    }

    function talk(scenario, resume) {
        pushTalk({ scenarioId: scenario, resume: resume, lang: kaiwa.lang, kaiwa: kaiwa, script: shot.length > 0 ? arg("--say", "") : "", shot: shot })
    }

    function place() {
        pushTalk({ placement: true, lang: kaiwa.lang, kaiwa: kaiwa, script: shot.length > 0 ? arg("--say", "") : "", shot: shot })
    }

    Component {
        id: talkPage
        ConversationPage {
            onDone: {
                kaiwa.refresh()
                var gone = root.pageStack.pop()
                if (gone) {
                    gone.destroy(1000)
                }
            }
            onShowSettings: tabs.currentIndex = root.views.indexOf("settings")
            onShowToday: tabs.currentIndex = root.views.indexOf("start")
        }
    }

    // One page at a time: a conversation takes the whole window.
    // No swiping between pages: a conversation is left through back, which asks first.
    Component.onCompleted: {
        pageStack.columnView.columnResizeMode = Kirigami.ColumnView.SingleColumn
        pageStack.interactive = false
    }

    pageStack.initialPage: Kirigami.Page {
        id: home
        title: "Kaiwa"
        padding: 0
        background: Rectangle { color: KanteStyle.backgroundColor }
        // Shallow: watching every item for disabled platform controls cost 18 MB idle (/LL012/),
        // and there are none here; Kante's own controls colour themselves.
        KanteScope { target: home; shallow: true }
        globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None

        header: Column {
            Rectangle {
                width: parent.width
                color: KanteStyle.backgroundColor
                implicitHeight: tabs.implicitHeight + KanteStyle.unit(16)
                MainTabs {
                    id: tabs
                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(8)
                    // Compact: the settings tab keeps only its icon, so six tabs fit; `names`
                    // keeps its name for screen readers and as its tooltip.
                    readonly property var labels: [root.t("Heute", "Today"), root.t("Lernpfad", "Path"), root.t("Wiederholen", "Review"), root.t("Wörter", "Words"), root.t("Profil", "Profile"), root.t("Einstellungen", "Settings")]
                    names: labels
                    model: root.compact ? labels.slice(0, -1).concat([""]) : labels
                    signs: root.compact ? [null, null, null, null, null, gear] : []
                    Component { id: gear; KanteGear { } }
                    counts: ["", "", reviewCount > 0 ? String(reviewCount) : "", "", "", ""]
                    // Everything due, as the start page counts it (the review page holds ten at a time).
                    readonly property int reviewCount: kaiwa.today.length > 0 ? (JSON.parse(kaiwa.today).due || 0) : 0
                    currentIndex: Math.max(0, root.views.indexOf(root.arg("--view", "start")))
                    review: root.views.indexOf("review")
                    // Every change reloads the views; leaving the review also forgets its unit.
                    // What the last tab said (a notice) is not for the next.
                    onSwitched: function (kind) {
                        kaiwa.notice = ""
                        if (kind === MainTabs.FromReview) {
                            kaiwa.openReview("")
                            return
                        }
                        kaiwa.refresh()
                    }
                }
            }
            // Profile and settings show the notice themselves.
            SpareLine { width: parent.width; kaiwa: kaiwa }
            NoticeLine { width: parent.width; kaiwa: kaiwa; wanted: tabs.currentIndex < root.views.indexOf("profile") }
        }

        // The page of the tab shown is built first, the others but the settings after the first
        // frame: the start does not wait for them (/LL020/). A page stays built once it was shown.
        StackLayout {
            id: stack
            anchors.fill: parent
            currentIndex: tabs.currentIndex
            // Set once the window has swapped its first frame; then the other pages are
            // built, one after the other without blocking the window.
            property bool idle: false
            Connections {
                target: root
                function onFrameSwapped() {
                    stack.idle = true
                }
            }

            Loader {
                id: startLoader
                active: stack.idle || tabs.currentIndex === 0
                asynchronous: tabs.currentIndex !== 0
                sourceComponent: StartPage {
                    kaiwa: root.app
                    hearing: root.voice
                    onTalk: function (scenario, resume) { root.talk(scenario, resume) }
                    onShowTab: function (view) { kaiwa.openReview(""); tabs.currentIndex = root.views.indexOf(view) }
                    onPlace: root.place()
                }
            }
            Loader {
                active: stack.idle || tabs.currentIndex === 1
                asynchronous: tabs.currentIndex !== 1
                sourceComponent: PathPage {
                    kaiwa: root.app
                    onTalk: function (scenario) { root.talk(scenario, false) }
                    onShowTab: function (view) { tabs.currentIndex = root.views.indexOf(view) }
                }
            }
            Loader {
                active: stack.idle || tabs.currentIndex === 2
                asynchronous: tabs.currentIndex !== 2
                sourceComponent: ReviewPage {
                    kaiwa: root.app
                    hearing: root.voice
                    onShowTab: function (view) { tabs.currentIndex = root.views.indexOf(view) }
                    onStartTalk: function (scenario) { root.talk(scenario, false) }
                }
            }
            Loader {
                active: stack.idle || tabs.currentIndex === 3
                asynchronous: tabs.currentIndex !== 3
                sourceComponent: WordsPage {
                    kaiwa: root.app
                    hearing: root.voice
                    onReviewStarted: tabs.currentIndex = root.views.indexOf("review")
                }
            }
            Loader {
                active: stack.idle || tabs.currentIndex === 4
                asynchronous: tabs.currentIndex !== 4
                sourceComponent: ProfilePage { kaiwa: root.app; onPlace: root.place() }
            }
            // Built when opened, not ahead: 23 MB of controls on a page seldom visited (/LL012/).
            Loader {
                active: tabs.currentIndex === 5
                onLoaded: active = true
                sourceComponent: SettingsPage { kaiwa: root.app }
            }
        }
    }

    // Screenshot mode for the tab pages; the conversation takes its own shot.
    Timer {
        running: root.shot.length > 0
        interval: 900
        onTriggered: {
            var v = root.arg("--view", "start")
            if (v === "place") {
                root.place()
            } else if (v === "talk") {
                root.talk(root.arg("--scenario", ""), root.args.indexOf("--resume") >= 0)
            } else {
                root.checkText(home)
                home.grabToImage(function (r) { r.saveToFile(root.shot); Qt.quit() })
            }
        }
    }
}
