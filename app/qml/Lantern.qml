import QtQuick
import Kante

// A paper lantern for a day (/LF601/): lit when its daily goal is met.
KantePixelSprite {
    id: lantern

    property bool lit: false

    dot: KanteStyle.unit(4)
    // Cap, edge, body and stripes of the paper.
    rows: ["...ccc...",
           "..ooooo..",
           ".obbbbbo.",
           "oosssssoo",
           "obbbbbbbo",
           "oosssssoo",
           "obbbbbbbo",
           "oosssssoo",
           ".obbbbbo.",
           "..ooooo..",
           "...ccc..."]
    colors: lit
        ? ({ c: KanteStyle.mutedTextColor, o: KanteStyle.warningColor, b: KanteStyle.warningColor, s: KanteStyle.accentColor })
        : ({ c: KanteStyle.disabledTextColor, o: KanteStyle.frameColor, b: KanteStyle.frameColor, s: KanteStyle.sunkenColor })
}
