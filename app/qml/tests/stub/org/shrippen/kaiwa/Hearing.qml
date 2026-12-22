import QtQuick

// Stands in for the Rust object `Hearing`: what the page says lands in `calls` as [markup, voice].
QtObject {
    property var calls: []
    property bool playing: false
    property string note: ""
    function say(markup, voice) { calls = calls.concat([[markup, voice]]) }
    property int releases: 0
    function release() { releases++ }
    function idle() { }
}
