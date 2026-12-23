import QtQuick

// Stands in for the Rust item `PixelStage` in the QML tests: it keeps what it is told, counts
// frames and pokes, and knows the places the engine draws.
Item {
    property string place: ""
    property string who: ""
    property string mood: ""
    property vector4d mouth
    property bool moving: false
    property bool vacant: false
    readonly property bool known: place === "konbini" && (who !== "" || vacant)

    property int frames: 0
    property var pokes: []
    property int nexts: 0

    function advance(ms) { frames += 1 }
    function poke(x, y) {
        pokes = pokes.concat([[x, y]])
        return ""
    }
    function pokeNext() {
        nexts += 1
        return ""
    }
}
