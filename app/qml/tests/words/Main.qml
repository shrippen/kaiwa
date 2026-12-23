import QtQuick
import Kante

/**
 * Kante's own words follow the app's language, there and back, whatever the system speaks
 * (words.qrc, Main.qml). Not a tst_ file: only a QQmlApplicationEngine loads translations, so
 * tools/qml-tests.sh runs it with `qml`.
 */
Item {
    id: root

    property string lang: "en"
    readonly property var wanted: ({ de: "Eingabe: nachschlagen", en: "Enter: look up" })

    Binding {
        target: Qt
        property: "uiLanguage"
        value: root.lang
    }
    KanteRubyText { id: ruby }

    // Not in onCompleted: before the event loop runs, Qt.exit is lost.
    Timer {
        running: true
        interval: 1
        onTriggered: root.check()
    }

    function check() {
        for (const lang of ["en", "de", "en", "de"]) {
            root.lang = lang
            if (ruby.wordHint !== wanted[lang]) {
                console.error("FAIL words: " + lang + " says \"" + ruby.wordHint + "\"")
                Qt.exit(1)
                return
            }
        }
        console.info("PASS words: Kante follows the app's language")
        Qt.exit(0)
    }
}
