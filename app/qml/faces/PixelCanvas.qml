import QtQuick
import "pixel.js" as Pixel

// The "Pixelporträt" look of one face (/LF118/): three 50 x 50 layers. The portrait is the
// slow one and is painted again only when the head moves a step, nods or blushes.
Item {
    id: root

    property var rig: null
    /** The character from faces/cast.js. */
    property var character: null

    function refresh() {
        if (!rig || !character) {
            return
        }
        backdrop.refresh(Pixel.backdropKey(rig, character))
        portrait.refresh(Pixel.portraitKey(rig, character))
        features.refresh()
    }

    // Another character: every layer anew.
    onCharacterChanged: {
        backdrop.key = ""
        portrait.key = ""
        refresh()
    }

    PixelLayer {
        id: backdrop
        side: root.width
        draw: function (c) {
            if (root.rig && root.character) {
                Pixel.backdrop(c, root.rig, root.character)
            }
        }
    }
    PixelLayer {
        id: portrait
        objectName: "portrait"
        side: root.width
        draw: function (c) {
            if (root.rig && root.character) {
                Pixel.portrait(c, root.rig, root.character)
            }
        }
    }
    PixelLayer {
        id: features
        side: root.width
        draw: function (c) {
            if (root.rig && root.character) {
                Pixel.features(c, root.rig, root.character)
            }
        }
    }
}
