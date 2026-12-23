import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Window
import Kante
import "lang.js" as Lang

// Review (Lastenheft /LF230/): the due words and phrases from the learner's own talks, one at a
// time, never as a flash card. A correction comes back as a mini conversation: the character
// says again the line the learner answered when the mistake happened, and the learner answers
// it with the better form, typed (Kaiwa looks for the form in the answer) or spoken (the form is
// shown after, the learner marks how it went). A hint shows the form first and counts as help
// (/LF212/). Words without such a line are said after reading, as before.
// Where the item names its figure, the learner meets them again: the place with them in it over
// their line, a small portrait on a word, and beside the result of an answer.
// A round shows how far it is ("3 von 7") and ends with its result and two ways on (D-7); the
// backend counts, the page shows (`reviewRound`).
QQC2.ScrollView {
    id: page
    required property var kaiwa
    /** Back to the start tab (the result's "Zurück zu Heute"). */
    signal showTab(string view)
    /** Start a talk (the result's "Gespräch starten"). */
    signal startTalk(string scenario)
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }
    // The app's one `Hearing` (Main.qml): what is said, and the note when it cannot be.
    required property var hearing

    readonly property var items: kaiwa.review.length > 0 ? JSON.parse(kaiwa.review) : []
    // {"done", "right", "left", "total", "finished"}: today's round, counted by the backend.
    readonly property var round: kaiwa.reviewRound.length > 0 ? JSON.parse(kaiwa.reviewRound) : ({ done: 0, right: 0, left: 0, total: 0, finished: false })
    readonly property bool finished: round.finished === true
    readonly property var next: kaiwa.today.length > 0 ? JSON.parse(kaiwa.today).next : null
    // The width of the card in a round: narrow and centred.
    // The word of a card in a round: a heading size, above the study size of a line.
    readonly property real wordScale: 1.5
    readonly property real cardWidth: KanteStyle.unit(560)
    // A finished round shows its result, not the next cards (a unit's round ends with others due).
    readonly property var current: items.length > 0 && !finished ? items[0] : null
    // Narrowed to one unit (its path node): its title and count.
    readonly property var scope: kaiwa.reviewScope.length > 0 ? JSON.parse(kaiwa.reviewScope) : null
    // The item on screen by its text: every refresh parses a new object for the same item.
    readonly property string currentText: current ? current.text : ""
    readonly property var answer: kaiwa.answer.length > 0 ? JSON.parse(kaiwa.answer) : null
    // The answer could not be saved: the page shows why instead of a date.
    readonly property bool failed: answer !== null && answer.error !== undefined
    // A mini conversation: the item has the character's line to answer.
    readonly property bool talk: current !== null && !!current.cue
    // The form is on screen: asked for as a hint (help) or shown after a spoken answer.
    property bool hinted: false
    property bool spoken: false
    // The meaning of a plain word is behind "Antwort zeigen" (D-7); a word without one shows its answer row at once.
    property bool shown: false
    readonly property string meaning: current && current.meaning ? current.meaning : ""
    readonly property bool answering: meaning.length === 0 || shown
    onCurrentTextChanged: { hinted = false; spoken = false; shown = false }

    // Who the card on screen was learned with; null where the backend names nobody.
    readonly property var figure: current && current.figure ? current.figure : null
    // The card answered last: its figure reacts beside the result, whatever card is next.
    property var answered: null
    readonly property var reacting: answered && answer && answer.expected === answered.text ? answered.figure : null
    function grade(said, helped) {
        answered = { text: current.text, figure: figure }
        kaiwa.answerReview(current.text, said, helped)
    }

    property bool windowActive: Window.active
    // The picture's largest share of the page's height.
    readonly property real sceneShare: 0.4

    contentWidth: availableWidth

    ColumnLayout {
        width: page.availableWidth
        spacing: KanteStyle.unit(14)

        Item { implicitHeight: KanteStyle.unit(4) }
        KanteHeading {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.t("Wiederholen", "Review")
            pageTitle: true
        }

        // Which unit this review is about, and the way back to everything due.
        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.scope !== null
            spacing: KanteStyle.unit(8)
            KanteSectionLabel {
                Layout.fillWidth: true
                text: page.scope ? page.t("Wiederholung: ", "Review: ") + page.scope.title + " · " + page.t("noch ", "") + page.scope.due + page.t("", " left") : ""
            }
            KanteButton {
                text: page.t("Alles Fällige", "All due")
                emphasis: KanteButton.Emphasis.Quiet
                onClicked: page.kaiwa.openReview("")
            }
        }

        // How far the round is: "3 von 7" over a bar.
        ColumnLayout {
            objectName: "progress"
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.current !== null && page.round.total > 0
            spacing: KanteStyle.unit(6)
            QQC2.Label {
                objectName: "progressText"
                text: Math.min(page.round.done + 1, page.round.total) + page.t(" von ", " of ") + page.round.total
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
            }
            KanteProgressBar {
                Layout.fillWidth: true
                value: page.round.total > 0 ? page.round.done / page.round.total : 0
                Accessible.name: page.t("Fortschritt der Runde", "Progress of the round")
            }
        }

        // The result of a finished round and two ways on (D-7).
        KanteCard {
            objectName: "result"
            Layout.fillWidth: true
            Layout.maximumWidth: page.cardWidth
            Layout.alignment: Qt.AlignHCenter
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.finished
            barColor: KanteStyle.positiveTextColor
            implicitHeight: resultBody.implicitHeight + KanteStyle.unit(48)
            ColumnLayout {
                id: resultBody
                anchors.fill: parent
                anchors.margins: KanteStyle.unit(24)
                spacing: KanteStyle.unit(12)
                KanteHeading {
                    Layout.alignment: Qt.AlignHCenter
                    level: 2
                    text: page.t("Geschafft", "Done")
                }
                KanteKpi {
                    objectName: "resultFigure"
                    Layout.alignment: Qt.AlignHCenter
                    value: page.round.right + page.t(" von ", " of ") + page.round.total
                    label: page.t("ohne Hilfe gewusst", "known without help")
                }
                Flow {
                    Layout.alignment: Qt.AlignHCenter
                    Layout.maximumWidth: parent.width
                    spacing: KanteStyle.unit(8)
                    KanteButton {
                        objectName: "backToday"
                        text: page.t("Zurück zu Heute", "Back to Today")
                        emphasis: KanteButton.Emphasis.Quiet
                        onClicked: {
                            page.kaiwa.openReview("")
                            page.showTab("start")
                        }
                    }
                    KanteButton {
                        objectName: "startTalk"
                        text: page.t("Gespräch starten", "Start a talk")
                        emphasis: KanteButton.Emphasis.Primary
                        enabled: page.next !== null && page.next !== undefined
                        onClicked: {
                            page.kaiwa.openReview("")
                            page.startTalk(page.next.id)
                        }
                    }
                }
            }
        }

        KanteEmptyState {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.current === null && !page.finished
            title: page.t("Nichts fällig", "Nothing due")
            text: page.t("Neue Wörter und deine Korrekturen kommen nach jedem Gespräch hierher, wenn es Zeit ist.",
                         "New words and your corrections come here after each talk, when it is time.")
        }

        KanteCard {
            Layout.fillWidth: true
            Layout.maximumWidth: page.cardWidth
            Layout.alignment: Qt.AlignHCenter
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.current !== null && !page.talk
            barColor: KanteStyle.accentColor
            implicitHeight: card.implicitHeight + KanteStyle.unit(72)
            ColumnLayout {
                id: card
                anchors.fill: parent
                anchors.margins: KanteStyle.unit(36)
                spacing: KanteStyle.unit(14)
                KanteSectionLabel {
                    Layout.alignment: Qt.AlignHCenter
                    text: page.current
                        ? (page.current.fromMistake ? page.t("Aus deinen Korrekturen", "From your corrections")
                           : page.current.fromLookup ? page.t("Nachgeschlagen", "Looked up")
                           : page.t("Neues Wort", "New word"))
                        : ""
                }
                // Who the word was learned with, small.
                RowLayout {
                    objectName: "learnedWith"
                    Layout.alignment: Qt.AlignHCenter
                    Layout.fillWidth: false
                    Layout.maximumWidth: card.width
                    visible: page.figure !== null
                    spacing: KanteStyle.unit(8)
                    Face {
                        objectName: "wordFace"
                        Layout.preferredWidth: implicitWidth
                        Layout.preferredHeight: implicitHeight
                        face: page.figure?.face ?? ""
                        lang: page.kaiwa.lang
                    }
                    QQC2.Label {
                        objectName: "learnedWithText"
                        Layout.fillWidth: true
                        text: page.figure ? page.t("aus dem Gespräch mit ", "from the talk with ") + page.figure.name : ""
                        wrapMode: Text.Wrap
                        font: KanteStyle.smallFont
                        color: KanteStyle.mutedTextColor
                    }
                }
                Item {
                    Layout.fillWidth: true
                    implicitHeight: word.height
                    KanteRubyText {
                        id: word
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: Math.min(lineWidth(), parent.width)
                        markup: page.current ? page.current.text : ""
                        density: KanteRubyText.Density.All
                        font: KanteStyle.studyFont(KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * page.wordScale))
                    }
                }
                QQC2.Label {
                    objectName: "asked"
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    visible: page.meaning.length > 0 && !page.shown
                    text: page.t("Was heißt das?", "What does this mean?")
                    font: KanteStyle.smallFont
                    color: KanteStyle.mutedTextColor
                }
                KanteButton {
                    objectName: "listen"
                    Layout.alignment: Qt.AlignHCenter
                    size: KanteButton.Size.Small
                    emphasis: KanteButton.Emphasis.Quiet
                    text: page.t("Anhören", "Listen")
                    onClicked: hearing.say(page.current.markup, page.current.voice)
                }
                KanteButton {
                    objectName: "showAnswer"
                    Layout.alignment: Qt.AlignHCenter
                    visible: page.meaning.length > 0 && !page.shown
                    text: page.t("Antwort zeigen", "Show answer")
                    emphasis: KanteButton.Emphasis.Primary
                    onClicked: page.shown = true
                }
                QQC2.Label {
                    objectName: "meaning"
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    visible: page.meaning.length > 0 && page.shown
                    text: page.meaning
                    wrapMode: Text.Wrap
                    font: KanteStyle.defaultFont
                    color: KanteStyle.textColor
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    visible: page.answering
                    text: page.t("Sprich es laut nach und sag, wie es ging. Oder tipp es.", "Say it out loud and tell how it went. Or type it.")
                    wrapMode: Text.Wrap
                    font: KanteStyle.smallFont
                    color: KanteStyle.mutedTextColor
                }
                Flow {
                    Layout.alignment: Qt.AlignHCenter
                    Layout.maximumWidth: parent.width
                    // A Flow's own width is the one it wrapped to.
                    Layout.preferredWidth: Array.from(children).reduce((sum, c) => sum + c.implicitWidth + spacing, -spacing)
                    visible: page.answering
                    spacing: KanteStyle.unit(8)
                    KanteButton {
                        text: page.t("Ging gut", "Went well")
                        emphasis: KanteButton.Emphasis.Primary
                        onClicked: page.grade(page.current.text, false)
                    }
                    KanteButton {
                        text: page.t("Mit Mühe", "With effort")
                        onClicked: page.grade(page.current.text, true)
                    }
                    KanteButton {
                        text: page.t("Noch nicht", "Not yet")
                        emphasis: KanteButton.Emphasis.Quiet
                        onClicked: page.grade("", false)
                    }
                }
                RowLayout {
                    spacing: KanteStyle.unit(8)
                    visible: page.answering
                    KanteTextField {
                        id: typed
                        Layout.fillWidth: true
                        placeholderText: page.t("Auf Japanisch tippen …", "Type in Japanese …")
                        Accessible.name: page.t("Deine Antwort", "Your answer")
                        onAccepted: check()
                        function check() {
                            if (text.length === 0) return
                            page.grade(text, false)
                            text = ""
                        }
                    }
                    KanteButton {
                        text: page.t("Prüfen", "Check")
                        enabled: typed.text.length > 0
                        onClicked: typed.check()
                    }
                }
            }
        }

        // The mini conversation (/LF230/).
        ColumnLayout {
            id: miniTalk
            Layout.fillWidth: true
            Layout.maximumWidth: page.cardWidth
            Layout.alignment: Qt.AlignHCenter
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.talk
            spacing: KanteStyle.unit(10)
            KanteSectionLabel {
                text: page.t("Mini-Gespräch", "Mini conversation")
                      + (page.current && page.current.practises ? " · " + page.current.practises : "")
            }
            // Back in the place, with the one who said the line. The room is the card's width,
            // the picture stands in its middle and keeps its shape.
            Item {
                id: room
                Layout.fillWidth: true
                implicitHeight: Math.floor(Math.min(width / scene.aspect, page.height * page.sceneShare))
                visible: page.figure !== null
                PlaceScene {
                    id: scene
                    objectName: "reviewStage"
                    pictureName: "reviewPicture"
                    faceName: "reviewFace"
                    anchors.horizontalCenter: parent.horizontalCenter
                    height: room.implicitHeight
                    width: height * aspect
                    figure: page.figure
                    lang: page.kaiwa.lang
                    windowActive: page.windowActive
                    // Scrolled out of sight, nothing moves.
                    inView: miniTalk.y + room.y + height > page.contentItem.contentY
                        && miniTalk.y + room.y < page.contentItem.contentY + page.height
                }
            }
            KanteSpeechBubble {
                objectName: "figureLine"
                Layout.fillWidth: true
                visible: page.figure !== null
                side: KanteSpeechBubble.Side.Top
                // Read with the picture.
                QQC2.Label {
                    objectName: "figureName"
                    Layout.fillWidth: true
                    text: page.figure ? [page.figure.name, page.figure.role].filter(s => !!s).join(", ") : ""
                    wrapMode: Text.Wrap
                    font: KanteStyle.smallFont
                    color: KanteStyle.mutedTextColor
                    Accessible.ignored: true
                }
                KanteRubyText {
                    Layout.fillWidth: true
                    Layout.preferredWidth: lineWidth()
                    markup: page.talk ? page.current.cue : ""
                    density: KanteRubyText.Density.All
                    font: KanteStyle.studyFont()
                }
            }
            KanteMessage {
                objectName: "namelessLine"
                Layout.fillWidth: true
                visible: page.figure === null
                from: KanteMessage.From.Other
                author: page.t("Die Figur", "The character")
                KanteRubyText {
                    Layout.fillWidth: true
                    markup: page.talk ? page.current.cue : ""
                    density: KanteRubyText.Density.All
                    font: KanteStyle.studyFont()
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: page.t("Antworte wie im Gespräch, mit der besseren Form aus deiner Korrektur. Sprich laut oder tipp.",
                             "Answer as in the talk, with the better form from your correction. Say it out loud or type.")
                wrapMode: Text.Wrap
                font: KanteStyle.smallFont
                color: KanteStyle.mutedTextColor
            }
            KanteCallout {
                Layout.fillWidth: true
                visible: page.hinted || page.spoken
                kind: KanteCallout.Kind.Info
                title: page.t("Die Form", "The form")
                text: page.current ? page.current.text : ""
            }
            RowLayout {
                spacing: KanteStyle.unit(8)
                visible: !page.spoken
                KanteTextField {
                    id: reply
                    Layout.fillWidth: true
                    placeholderText: page.t("Auf Japanisch antworten …", "Answer in Japanese …")
                    Accessible.name: page.t("Deine Antwort", "Your answer")
                    onAccepted: check()
                    function check() {
                        if (text.length === 0) return
                        page.grade(text, page.hinted)
                        text = ""
                    }
                }
                KanteButton {
                    text: page.t("Prüfen", "Check")
                    enabled: reply.text.length > 0
                    onClicked: reply.check()
                }
            }
            RowLayout {
                spacing: KanteStyle.unit(8)
                visible: !page.spoken
                KanteButton {
                    text: page.t("Gesagt", "Said it")
                    emphasis: KanteButton.Emphasis.Primary
                    Accessible.description: page.t("Zeigt die Form, dann sagst du, wie es ging.", "Shows the form, then you tell how it went.")
                    onClicked: page.spoken = true
                }
                KanteButton {
                    text: page.t("Tipp", "Hint")
                    emphasis: KanteButton.Emphasis.Quiet
                    enabled: !page.hinted
                    Accessible.description: page.t("Zeigt die Form vorher; zählt als Hilfe.", "Shows the form first; counts as help.")
                    onClicked: page.hinted = true
                }
            }
            RowLayout {
                spacing: KanteStyle.unit(8)
                visible: page.spoken
                KanteButton {
                    text: page.t("Ging gut", "Went well")
                    emphasis: KanteButton.Emphasis.Primary
                    onClicked: page.grade(page.current.text, page.hinted)
                }
                KanteButton {
                    text: page.t("Mit Mühe", "With effort")
                    onClicked: page.grade(page.current.text, true)
                }
                KanteButton {
                    text: page.t("Noch nicht", "Not yet")
                    emphasis: KanteButton.Emphasis.Quiet
                    onClicked: page.grade("", false)
                }
            }
        }

        QQC2.Label {
            objectName: "hearNote"
            visible: hearing.note.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            text: hearing.note
            wrapMode: Text.Wrap
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
        }

        // What came of the answer, beside who asked: glad when it was right, never sad (/LF606/).
        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.answer !== null && !page.finished
            spacing: KanteStyle.unit(10)
            Face {
                objectName: "answerFace"
                Layout.preferredWidth: implicitWidth
                Layout.preferredHeight: implicitHeight
                Layout.alignment: Qt.AlignTop
                visible: page.reacting !== null
                face: page.reacting?.face ?? ""
                mood: page.answer?.right ? "happy" : "neutral"
                lang: page.kaiwa.lang
            }
            KanteCallout {
                Layout.fillWidth: true
                kind: page.failed ? KanteCallout.Kind.Warn
                    : page.answer && page.answer.right ? KanteCallout.Kind.Ok : KanteCallout.Kind.Info
                title: page.failed ? page.t("Nicht gespeichert", "Not saved")
                    : page.answer && page.answer.right ? page.t("Gut", "Good") : page.t("Noch einmal später", "Again later")
                text: page.failed ? page.t("Die Antwort wurde nicht gespeichert: ", "The answer was not saved: ") + page.answer.error
                    : page.answer
                    ? (page.answer.right ? page.t("Wieder dran am ", "Back on ") + page.answer.next
                                         : page.t("So heißt es: ", "It goes: ") + page.answer.expected + page.t(". Morgen kommt es wieder.", ". It comes back tomorrow."))
                    : ""
            }
        }
        Item { implicitHeight: KanteStyle.unit(12) }
    }
}
