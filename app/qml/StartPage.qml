import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "lang.js" as Lang

// Today (Lastenheft Kap. 7): an interrupted session to continue (/LF121/), then the next
// scenario with the character who waits (/LF607/, StartHero). Below, on the left, the reviews
// that are due (/LF230/, /LF231/), the sentence of the day and free talk; on the right the
// week's lanterns, the daily goal, the streak and XP (/LF601/, /LF602/, without them when
// gamification is off, /LF605/) and the week's minutes. On Mondays last week on top
// (/LF612/), and once a day the surprise talk (/LF609/). In a compact window the columns stack.
QQC2.ScrollView {
    id: page
    required property var kaiwa
    signal talk(string scenario, bool resume)
    signal showTab(string view)
    signal place()
    function t(de, en) { return Lang.pick(kaiwa.lang, de, en) }
    // The app's one `Hearing` (Main.qml), for the sentence cards.
    required property var hearing

    readonly property var today: kaiwa.today.length > 0 ? JSON.parse(kaiwa.today) : ({})
    readonly property bool compact: applicationWindow().compact

    // Other pages use the voice too: what they could not say is no news here.
    onVisibleChanged: {
        hero.asked = false
        dayCards.asked = false
    }
    contentWidth: availableWidth

    ColumnLayout {
        width: page.availableWidth
        spacing: KanteStyle.unit(14)

        Item { implicitHeight: KanteStyle.unit(4) }

        KanteHeading {
            Layout.leftMargin: KanteStyle.unit(18)
            text: page.today.name ? page.t("Hallo, " + page.today.name, "Hello, " + page.today.name) : page.t("Heute", "Today")
            pageTitle: true
        }

        // Without a tutor there are no conversations (Q-15): the way to set one up comes first.
        KanteCallout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.today.needsTutor === true
            kind: KanteCallout.Kind.Warn
            title: page.t("Noch kein Tutor", "No tutor yet")
            text: page.t("Die Figuren spielt ein Sprachmodell: lokal auf deinem Rechner (Ollama, LM Studio) oder in der Cloud (Anthropic, OpenRouter und andere). Richte es in den Einstellungen unter „Tutor“ ein.",
                         "A language model plays the characters: locally on your computer (Ollama, LM Studio) or in the cloud (Anthropic, OpenRouter and others). Set it up in the settings under Tutor.")
        }
        KanteButton {
            Layout.leftMargin: KanteStyle.unit(18)
            visible: page.today.needsTutor === true
            text: page.t("Tutor einrichten", "Set up a tutor")
            emphasis: KanteButton.Emphasis.Primary
            onClicked: page.showTab("settings")
        }

        // Last week, on Mondays (/LF612/).
        StartWeek {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            kaiwa: page.kaiwa
            info: page.today.cards ? page.today.cards.weekReview || undefined : undefined
        }

        // Placement (/LF200/): a short talk that gets harder while it goes well, or start at
        // zero; both can be corrected later in the profile (/LF202/).
        KanteCallout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: page.today.placed === false
            title: page.t("Erst einmal ankommen", "Getting started")
            text: page.t("Kannst du schon etwas Japanisch? Ein kurzes Gespräch (höchstens 8 Minuten) zeigt, wo du einsteigst. Kein Test, keine Note. Wer bei null anfängt, überspringt es.",
                         "Do you know some Japanese already? A short talk (8 minutes at most) shows where you start. No test, no grade. Starting at zero skips it.")
        }
        RowLayout {
            Layout.leftMargin: KanteStyle.unit(18)
            visible: page.today.placed === false
            spacing: KanteStyle.unit(8)
            KanteButton {
                text: page.t("Einstufen", "Find my level")
                emphasis: KanteButton.Emphasis.Primary
                onClicked: page.place()
            }
            KanteButton {
                text: page.t("Bei null anfangen", "Start at zero")
                onClicked: page.kaiwa.leaveOutPlacement()
            }
        }

        // Continue where it stopped (/LF121/).
        KanteCallout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            visible: !!page.today.open
            kind: KanteCallout.Kind.Info
            title: page.t("Weiter, wo du warst", "Continue where you were")
            text: page.today.open ? page.today.open.title : ""
        }
        KanteButton {
            Layout.leftMargin: KanteStyle.unit(18)
            visible: !!page.today.open
            text: page.t("Fortsetzen", "Continue")
            emphasis: KanteButton.Emphasis.Primary
            onClicked: page.talk("", true)
        }

        // The next talk, in its place (/LF607/).
        StartHero {
            id: hero
            Layout.fillWidth: true
            kaiwa: page.kaiwa
            hearing: page.hearing
            next: page.today.next || undefined
            waiting: page.today.cards ? page.today.cards.waiting || undefined : undefined
            compact: page.compact
            pageHeight: page.height
            scrolled: page.contentItem.contentY
            onGo: page.talk(page.today.next.id, false)
            // The note why nothing is heard shows at the last "Listen" only.
            onAskedChanged: if (asked) { dayCards.asked = false }
        }

        GridLayout {
            Layout.fillWidth: true
            Layout.leftMargin: KanteStyle.unit(18)
            Layout.rightMargin: KanteStyle.unit(18)
            columns: page.compact ? 1 : 2
            columnSpacing: KanteStyle.unit(24)
            rowSpacing: KanteStyle.unit(14)

            // Left: what to do.
            ColumnLayout {
                Layout.fillWidth: true
                Layout.preferredWidth: KanteStyle.unit(17)
                Layout.alignment: Qt.AlignTop
                spacing: KanteStyle.unit(14)

                // The surprise talk (/LF609/): a short talk, started like the others.
                StartSurprise {
                    Layout.fillWidth: true
                    kaiwa: page.kaiwa
                    info: page.today.cards ? page.today.cards.surprise || undefined : undefined
                    onAnswered: talk => page.talk(talk, false)
                }

                // Reviews as mail (/LF230/); after a break a short refresher (/LF231/).
                KanteCard {
                    Layout.fillWidth: true
                    visible: (page.today.due || 0) > 0
                    barColor: KanteStyle.infoColor
                    implicitHeight: mail.implicitHeight + KanteStyle.unit(32)
                    ColumnLayout {
                        id: mail
                        anchors.fill: parent
                        anchors.margins: KanteStyle.unit(16)
                        spacing: KanteStyle.unit(10)
                        KanteHeading {
                            level: 3
                            text: page.today.refresher ? page.t("Willkommen zurück", "Welcome back") : page.t("Post für dich", "Mail for you")
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: KanteStyle.unit(16)
                            // A letter: paper, fold and stamp.
                            KantePixelSprite {
                                objectName: "letter"
                                rows: ["ffpppppppppppppf",
                                       "pffpppppppppppff",
                                       "pppffpppppppffpp",
                                       "pppppffpppffpppp",
                                       "pppppppfffpppppp",
                                       "pppppppppppppppp",
                                       "ppppppppppppsspp",
                                       "ppppppppppppsspp",
                                       "pppppppppppppppp"]
                                // Paper is the lighter of page and text, whatever the style.
                                readonly property bool lightPage: KanteStyle.backgroundColor.hslLightness > KanteStyle.textColor.hslLightness
                                colors: ({ p: lightPage ? KanteStyle.backgroundColor : KanteStyle.textColor, f: KanteStyle.mutedTextColor, s: KanteStyle.negativeTextColor })
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.Wrap
                                font: KanteStyle.defaultFont
                                color: KanteStyle.textColor
                                text: page.today.refresher
                                    ? page.t("Eine kurze Auffrischung mit höchstens zehn Wörtern, dann geht es weiter. Was sonst fällig war, kommt in den nächsten Tagen.", "A short refresher of at most ten words, then on we go. What else was due comes over the next days.")
                                    : (page.today.due === 1
                                        ? page.t("1 Wort oder Wendung ist fällig, etwa ", "1 word or phrase is due, about ")
                                        : page.t(page.today.due + " Wörter und Wendungen sind fällig, etwa ", page.today.due + " words and phrases are due, about "))
                                        + Lang.minutes(page.kaiwa.lang, page.today.reviewMinutes) + "."
                            }
                        }
                        KanteButton {
                            objectName: "mailOpen"
                            text: page.t("Post öffnen", "Open mail")
                            onClicked: page.showTab("review")
                        }
                    }
                }

                // The sentence of the day (/LF607/); with or without gamification.
                StartCards {
                    id: dayCards
                    Layout.fillWidth: true
                    kaiwa: page.kaiwa
                    hearing: page.hearing
                    info: page.today.cards || undefined
                    onAskedChanged: if (asked) { hero.asked = false }
                }

                // Free talk on a topic (/LF116/), outside the path, at the learner's difficulty.
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: (page.today.free || []).length > 0
                    spacing: KanteStyle.unit(8)
                    KanteSectionLabel { text: page.t("Freies Gespräch", "Free talk") }
                    Flow {
                        Layout.fillWidth: true
                        spacing: KanteStyle.unit(8)
                        Repeater {
                            model: page.today.free || []
                            delegate: KanteButton {
                                required property var modelData
                                text: modelData.topic
                                Accessible.description: page.t("Freies Gespräch über ", "Free talk about ") + modelData.topic
                                onClicked: page.talk(modelData.id, false)
                            }
                        }
                    }
                }
            }

            // Right: where I stand today; the figures and the chart only with gamification.
            ColumnLayout {
                Layout.fillWidth: true
                Layout.preferredWidth: KanteStyle.unit(10)
                Layout.alignment: Qt.AlignTop
                spacing: KanteStyle.unit(14)

                // The week's lanterns; only with gamification (/LF605/).
                StartLanterns {
                    Layout.fillWidth: true
                    visible: page.today.gamification === true
                    kaiwa: page.kaiwa
                    today: page.today
                }

                KanteCard {
                    Layout.fillWidth: true
                    implicitHeight: goal.implicitHeight + KanteStyle.unit(32)
                    ColumnLayout {
                        id: goal
                        anchors.fill: parent
                        anchors.margins: KanteStyle.unit(16)
                        spacing: KanteStyle.unit(8)
                        KanteSectionLabel { text: page.t("Tagesziel", "Daily goal") }
                        KanteKpi {
                            value: String(page.today.goalSpoken || 0)
                            label: (page.today.goalRest || "") + (page.today.goalMet ? page.t(" · erreicht", " · reached") : "")
                        }
                        KanteProgressBar {
                            Layout.fillWidth: true
                            visible: page.today.gamification === true
                            value: page.today.goalFraction || 0
                            Accessible.name: page.t("Tagesziel", "Daily goal")
                        }
                        QQC2.Label {
                            visible: text.length > 0
                            Layout.fillWidth: true
                            text: page.today.streakNote || ""
                            wrapMode: Text.Wrap
                            font: KanteStyle.smallFont
                            color: KanteStyle.mutedTextColor
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    objectName: "statRow"
                    visible: page.today.gamification === true
                    // Natural height: the taller left column must not stretch the tiles, and a
                    // line above that wraps late must not squeeze them.
                    Layout.minimumHeight: implicitHeight
                    Layout.maximumHeight: implicitHeight
                    spacing: KanteStyle.unit(14)
                    KanteCard {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.preferredWidth: 1
                        implicitHeight: streak.implicitHeight + KanteStyle.unit(28)
                        ColumnLayout {
                            id: streak
                            anchors.fill: parent
                            anchors.margins: KanteStyle.unit(14)
                            spacing: KanteStyle.unit(4)
                            KanteSectionLabel { text: page.t("Serie", "Streak") }
                            // Part of the row that shows only with gamification (/LF605/).
                            KanteKpi {
                                value: String(page.today.streakDays || 0)
                                label: page.t("Tage", "days")
                            }
                        }
                    }
                    KanteCard {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.preferredWidth: 1
                        implicitHeight: xp.implicitHeight + KanteStyle.unit(28)
                        ColumnLayout {
                            id: xp
                            anchors.fill: parent
                            anchors.margins: KanteStyle.unit(14)
                            spacing: KanteStyle.unit(4)
                            KanteSectionLabel { text: "XP" }
                            KanteKpi {
                                value: String(page.today.xpToday || 0)
                                label: page.t("heute", "today")
                            }
                        }
                    }
                }

                // Minutes per day of this week against the goal (/LF601/, /LF610/).
                KanteCard {
                    Layout.fillWidth: true
                    visible: page.today.gamification === true
                    implicitHeight: weekBox.implicitHeight + KanteStyle.unit(28)
                    ColumnLayout {
                        id: weekBox
                        anchors.fill: parent
                        anchors.margins: KanteStyle.unit(14)
                        spacing: KanteStyle.unit(8)
                        KanteSectionLabel { text: page.t("Diese Woche · Minuten je Tag", "This week · minutes per day") }
                        WeekChart {
                            Layout.fillWidth: true
                            kaiwa: page.kaiwa
                            today: page.today
                        }
                    }
                }
            }
        }
        Item { implicitHeight: KanteStyle.unit(12) }
    }
}
