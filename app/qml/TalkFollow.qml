import QtQuick
import Kante

// Keeps the newest line of a talk in view: once the talk is a few turns long it lies below
// the window's edge. At the end the summary shows from its heading on. The learner's own
// scrolling goes first: who reads further up stays there until the next line.
Item {
    id: follow
    visible: false

    /** The page's Flickable and the number of lines in it. */
    required property Flickable view
    property int lines: 0
    /** What the end shows from its top on, or null while the talk runs. */
    property Item ending: null

    readonly property real highest: view.originY - view.topMargin
    readonly property real lowest: Math.max(highest, view.originY + view.contentHeight + view.bottomMargin - view.height)

    // Until the learner scrolls: a line still grows after it came (the answer, corrections).
    property bool following: false
    // The change of the position is this item's.
    property bool own: false

    property int seen: 0
    onLinesChanged: {
        // The first line is in view already.
        if (lines > seen && lines > 1) {
            start()
        }
        seen = lines
    }
    onEndingChanged: if (ending) { start() }

    function start() {
        following = true
        Qt.callLater(move)
    }
    function move() {
        if (!following) {
            return
        }
        const goal = ending ? view.contentItem.mapFromItem(ending, 0, 0).y - KanteStyle.unit(14) : lowest
        const to = Math.max(highest, Math.min(goal, lowest))
        gliding.stop()
        if (Math.abs(to - view.contentY) < 1) {
            return
        }
        own = true
        if (KanteStyle.animate) {
            gliding.to = to
            gliding.start()
            return
        }
        view.contentY = to
        own = false
    }

    Connections {
        target: follow.view
        function onContentHeightChanged() { Qt.callLater(follow.move) }
        function onHeightChanged() { Qt.callLater(follow.move) }
        function onMovementStarted() {
            gliding.stop()
            follow.following = false
        }
        // The wheel moves it without a "movement". At the end is where the view itself puts
        // it when it grows, and where the learner is at the newest line anyway.
        function onContentYChanged() {
            if (!follow.own && Math.abs(follow.view.contentY - follow.lowest) >= 1) {
                follow.following = false
            }
        }
    }
    NumberAnimation {
        id: gliding
        target: follow.view
        property: "contentY"
        duration: KanteStyle.durationSlow
        easing.type: Easing.OutCubic
        onStopped: follow.own = false
    }
}
