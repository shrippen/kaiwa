import QtQuick

// Stands in for the Rust item `PixelHead` in the QML tests: it keeps what it is told.
Item {
    property string who: ""
    property string mood: ""
    property vector4d mouth
    property bool moving: false
}
