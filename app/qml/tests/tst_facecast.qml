import QtQuick
import QtTest
import Qt.labs.folderlistmodel
import Kante
import "../faces/cast.js" as Cast
import "../faces/colors.js" as Colors

// The faces' data (/LF118/): every scenario's `face` is in the cast, and every colour is one of
// Kante's. Reads data/scenarios, so tools/qml-tests.sh allows XHR on files.
TestCase {
    name: "FaceCast"

    // Tokens of Kante's palette.json that its app palette (KantePalette) does not carry.
    readonly property var webOnly: ["#2a2826", "#504945", "#d5c4a1", "#458588", "#076678", "#689d6a", "#427b58",
        "#b8bb26", "#d79921", "#b57614", "#d65d0e", "#cc241d", "#b16286", "#3f9a94"]

    FolderListModel {
        id: scenarios
        folder: Qt.resolvedUrl("../../../data/scenarios")
        nameFilters: ["*.json"]
        showDirs: false
    }

    function read(url) {
        const request = new XMLHttpRequest()
        request.open("GET", url, false)
        request.send()
        return JSON.parse(request.responseText)
    }

    function test_every_scenario_face_is_in_the_cast() {
        tryVerify(() => scenarios.status === FolderListModel.Ready && scenarios.count > 0)
        for (let i = 0; i < scenarios.count; i++) {
            const scenario = read(scenarios.get(i, "fileUrl"))
            verify(!!scenario.face && Cast.character(scenario.face) !== null,
                   scenarios.get(i, "fileName") + ": no character " + scenario.face)
        }
    }

    function test_every_colour_is_kantes() {
        const kante = new Set(webOnly)
        for (const theme of [KantePalette.dark, KantePalette.light]) {
            for (const role in theme) {
                kante.add(String(theme[role]))
            }
        }
        for (const name in Colors.tokens) {
            verify(kante.has(Colors.tokens[name]), name + " " + Colors.tokens[name] + " is not Kante's")
        }
    }
}
