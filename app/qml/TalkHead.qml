import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import org.shrippen.kaiwa
import "lang.js" as Lang

// The head of a talk (/LF118/, /LF119/): the whole picture on the left, beside it the title,
// the character's name and role, the goals and the buttons. It stays while the talk scrolls and
// takes at most half of the page: goals that do not fit there start the page (`elsewhere`).
// Narrow, only the picture stays over the page's width and the rest starts the page; a face
// alone is small enough to keep title and name beside it.
//
//   beside                                  narrow
//   +-----------------+ Title               +---------------------+
//   |                 | Name  Role          |       picture       |  stays
//   |     picture     | Goals               +---------------------+
//   |                 | [Grammar] [Later]   | Title, name, Later, |  scrolls
//   +-----------------+                     | goals, talk         |
Item {
    id: head
    objectName: "talkHead"

    /** The app object of the talk (`Conversation`). */
    property var talk: null
    /** The talk's log: [{ who, mood }]. */
    property var turns: []
    /** The goals as the backend reports them. */
    property var goals: []
    /** The placement's stages are over: only the title stays. */
    property bool over: false
    /** The unit has grammar to show. */
    property bool hasGrammar: false
    property real pageHeight: 0
    property real pageWidth: 0
    /** The column's distance from the page's edges, as the talk below. */
    property real pad: KanteStyle.unit(14)
    /** The start of the scrolling page, for what the head does not hold. */
    property Item elsewhere: null
    property string lang: "de"

    signal grammar()
    signal later()

    function t(de, en) { return Lang.pick(lang, de, en) }

    readonly property real gap: KanteStyle.unit(8)
    // The least width of a column beside the picture.
    readonly property real columnLeast: KanteStyle.unit(230)
    // Shares of the page: the head, the picture's height and width, a narrow page's face.
    readonly property real headShare: 0.5
    readonly property real heightShare: 0.44
    readonly property real widthShare: 0.62
    readonly property real faceShare: 0.3
    readonly property real maxHeight: pageHeight * headShare

    readonly property bool pictured: stage.visible
    // The drawn place is twice as wide as high, the face alone square.
    readonly property int aspect: stage.wide ? 2 : 1
    readonly property int sideHeight: Math.floor(Math.min(pageHeight * heightShare, pageWidth * widthShare / 2))
    // By the drawn place's width, so every talk turns narrow at the same window.
    readonly property bool narrow: width - 2 * sideHeight - 2 * pad < columnLeast
    readonly property int pictureHeight: {
        if (!pictured) {
            return 0
        }
        if (!narrow) {
            return sideHeight
        }
        return Math.floor(stage.wide ? Math.min(width / 2, pageHeight * heightShare)
                                     : Math.min(width, pageHeight * faceShare))
    }
    readonly property int pictureWidth: pictureHeight * aspect

    // Title and name stay in the head beside the picture, or beside a narrow page's face.
    readonly property bool introInHead: !narrow || (pictured && !stage.wide)
    readonly property real columnX: (narrow || pictured ? pictureWidth : 0) + pad
    readonly property real columnWidth: Math.max(0, width - columnX - pad)

    readonly property bool hasGoals: !over && goals.length > 0
    // The column without the goals.
    readonly property real restHeight: intro.height + 2 * pad + (over ? 0 : buttons.height + gap)
    // The goals' height at the column's width. Kept while they stand in the page: wider there,
    // they are lower and would seem to fit.
    property real columnGoals: 0
    readonly property string goalTexts: goals.map(g => g.text).join("\n")
    onColumnWidthChanged: columnGoals = 0
    onGoalTextsChanged: columnGoals = 0
    function measureGoals() {
        if (chips.parent === slot && chips.width === columnWidth) {
            columnGoals = chips.implicitHeight
        }
    }
    readonly property bool goalsFit: hasGoals && !narrow && restHeight + gap + columnGoals <= maxHeight
    /** The goals stand in the page, not in the head. */
    readonly property bool goalsBelow: hasGoals && !goalsFit

    /** What `elsewhere` needs to show. */
    readonly property bool hasBelow: !introInHead || (narrow && !over) || goalsBelow
    readonly property real belowHeight: below.implicitHeight

    implicitHeight: {
        if (!narrow) {
            return Math.max(pictureHeight, restHeight + (goalsFit ? gap + chips.implicitHeight : 0))
        }
        return introInHead ? Math.max(pictureHeight, intro.height + 2 * pad) : pictureHeight
    }

    CharacterStage {
        id: stage
        talk: head.talk
        turns: head.turns
        shown: !head.over
        lang: head.lang
        width: head.pictureWidth
        height: head.pictureHeight
        // Narrow, the drawn place stands in the middle; the face keeps to the left.
        x: head.narrow && wide ? Math.floor((head.width - width) / 2) : 0
    }

    Item {
        id: column
        x: head.columnX
        width: head.columnWidth
        height: head.height
    }

    // What leaves the head, in a fixed order whatever moved there first.
    Column {
        id: below
        parent: head.elsewhere
        width: parent ? parent.width : 0
        spacing: head.gap

        Item {
            id: introSlot
            visible: !head.introInHead
            width: parent.width
            height: intro.height
        }
        Item {
            id: buttonsSlot
            visible: head.narrow && !head.over
            width: parent.width
            height: buttons.height
        }
        Item {
            id: chipsSlot
            visible: head.goalsBelow
            width: parent.width
            height: chips.implicitHeight
        }
    }

    // One of each, in the head or in the page.
    Column {
        id: intro
        parent: head.introInHead ? column : introSlot
        y: head.introInHead ? head.pad : 0
        width: parent.width
        spacing: head.gap

        KanteHeading {
            id: title
            width: parent.width
            text: head.talk?.title ?? ""
            pageTitle: true
            wrapMode: Text.Wrap
        }
        // Read with the picture (CharacterStage).
        Flow {
            id: names
            objectName: "headName"
            visible: !head.over && (stage.who.name ?? "") !== ""
            width: parent.width
            spacing: KanteStyle.unit(10)
            Text {
                id: name
                width: Math.min(implicitWidth, names.width)
                text: stage.who.name ?? ""
                color: KanteStyle.strongTextColor
                font: KanteStyle.defaultFont
                wrapMode: Text.Wrap
                Accessible.ignored: true
            }
            Text {
                width: Math.min(implicitWidth, names.width)
                height: Math.max(implicitHeight, name.height)
                verticalAlignment: Text.AlignVCenter
                visible: text.length > 0
                text: stage.who.role ?? ""
                color: KanteStyle.mutedTextColor
                font: KanteStyle.labelFont()
                wrapMode: Text.Wrap
                Accessible.ignored: true
            }
        }
    }

    Item {
        id: slot
        parent: column
        visible: head.goalsFit
        y: head.pad + intro.height + head.gap
        width: parent.width
        height: chips.implicitHeight
    }

    // Beside the picture at the bottom: level with its lower edge where it is the higher one.
    Flow {
        id: buttons
        parent: head.narrow ? buttonsSlot : column
        visible: !head.over
        y: head.narrow ? 0 : parent.height - height - head.pad
        width: parent.width
        spacing: head.gap

        // H-02: Kokoro speaks without pitch accent, so the page says it is a stand-in.
        KantePill {
            height: later.implicitHeight
            text: (head.talk?.voice ?? "") !== "" ? head.t(head.talk.voice, "Interim voice") : head.t("Ohne Stimme", "No voice")
            status: head.talk?.talkState === KanteTalkButton.State.Speaking ? KantePill.State.Running : KantePill.State.Off
            QQC2.ToolTip.visible: pillHover.hovered
            QQC2.ToolTip.text: (head.talk?.voice ?? "") !== ""
                ? head.t("Kokoro spricht die Antworten der Figur, aber ohne Tonhöhenakzent. Zum Nachsprechen kommt eine eigene Stimme.",
                         "Kokoro speaks the character's replies, but without pitch accent. A voice of its own follows for repeating after it.")
                : head.talk?.voiceNote ?? ""
            HoverHandler { id: pillHover }
        }
        // The grammar of the unit (/LF220/, /LL112/): explanations in the UI language,
        // examples with readings.
        KanteButton {
            visible: head.hasGrammar
            text: head.t("Grammatik", "Grammar")
            emphasis: KanteButton.Emphasis.Quiet
            Accessible.description: head.t("Zeigt die Grammatik dieser Einheit mit Erklärung und Beispielen.", "Shows this unit's grammar with explanations and examples.")
            onClicked: head.grammar()
        }
        KanteButton {
            id: later
            visible: !(head.talk?.finished ?? true) && !head.talk.placing
            text: head.t("Später weiter", "Continue later")
            emphasis: KanteButton.Emphasis.Quiet
            Accessible.description: head.t("Das Gespräch bleibt offen und lässt sich auf der Startseite fortsetzen.", "The talk stays open; continue it from the start page.")
            enabled: !(head.talk?.busy ?? false)
            onClicked: head.later()
        }
    }

    // F-3 (/LF124/): a goal reached pulses, the character answers, a short tone. One item, in
    // the head or in the page, so no goal is celebrated twice.
    GoalChips {
        id: chips
        parent: head.goalsBelow ? chipsSlot : slot
        visible: head.hasGoals
        width: parent ? parent.width : 0
        goals: head.goals
        figure: head.talk?.figure ?? ""
        lang: head.lang
        // After the steps are laid out, not inside the width's own binding.
        onWidthChanged: Qt.callLater(head.measureGoals)
        onImplicitHeightChanged: Qt.callLater(head.measureGoals)
    }
}
