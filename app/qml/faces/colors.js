.pragma library

// Every colour of the drawn faces (/LF118/). `tokens` are Kante's palette.json values, named
// group + shade as there (semantic.blue.neutral = blueNeutral); everything else is a mix of two.
// A face looks the same in every theme, so these are not the roles of KanteStyle.
var tokens = {
    bgVoid: "#141312", bg0: "#282828", bg1: "#3c3836", bg2: "#504945",
    fg0: "#fbf1c7", fg1: "#ebdbb2", fg2: "#d5c4a1", fg3: "#a89984",
    blueBright: "#83a598", blueNeutral: "#458588", blueFaded: "#076678",
    aquaBright: "#8ec07c", aquaNeutral: "#689d6a", aquaFaded: "#427b58",
    greenBright: "#b8bb26",
    yellowBright: "#fabd2f", yellowNeutral: "#d79921", yellowFaded: "#b57614",
    orangeBright: "#fe8019", orangeNeutral: "#d65d0e", orangeFaded: "#af3a03",
    redBright: "#fb4934", redNeutral: "#cc241d", redFaded: "#9d0006",
    purpleBright: "#d3869b", purpleNeutral: "#b16286", purpleFaded: "#8f3f71",
    cyanBright: "#5ccfc4", cyanNeutral: "#3f9a94", cyanFaded: "#0f6b66"
}

// "#rrggbb" as [r, g, b].
function channels(color) {
    return [1, 3, 5].map(function (i) { return parseInt(color.slice(i, i + 2), 16) })
}

// The colour `share` of the way from `from` to `to`, e.g. mix(black, white, 0.5) is grey.
function mix(from, to, share) {
    const target = channels(to)
    return "#" + channels(from).map(function (v, i) {
        return Math.round(v + (target[i] - v) * share).toString(16).padStart(2, "0")
    }).join("")
}

// The colour with an opacity, for the canvas.
function alpha(color, opacity) {
    return "rgba(" + channels(color).join(",") + "," + opacity + ")"
}

// Perceived brightness 0..1: a dark line would vanish on the neon ground.
function luminance(color) {
    const v = channels(color)
    return (v[0] * 0.3 + v[1] * 0.59 + v[2] * 0.11) / 255
}

// Hair colours of the cast.
var hair = {
    black: mix(tokens.bg0, tokens.blueFaded, 0.12),
    brown: mix(tokens.bg1, tokens.orangeFaded, 0.22),
    chestnut: mix(tokens.orangeFaded, tokens.bg1, 0.5),
    tea: mix(tokens.yellowFaded, tokens.bg1, 0.42),
    silver: mix(tokens.fg3, tokens.fg1, 0.4),
    slate: mix(tokens.bg2, tokens.fg3, 0.4)
}

// A character's own colour: the line in the neon look, the ground behind the pixel portrait.
var accents = {
    yellow: { neon: tokens.yellowBright, ground: tokens.yellowFaded },
    blue: { neon: mix(tokens.blueNeutral, tokens.cyanBright, 0.3), ground: tokens.blueFaded },
    aqua: { neon: tokens.aquaBright, ground: tokens.aquaFaded },
    cyan: { neon: tokens.cyanBright, ground: tokens.cyanFaded },
    purple: { neon: mix(tokens.purpleBright, tokens.purpleNeutral, 0.45), ground: tokens.purpleFaded },
    red: { neon: tokens.redBright, ground: tokens.redFaded },
    orange: { neon: tokens.orangeBright, ground: tokens.orangeFaded },
    green: { neon: tokens.greenBright, ground: tokens.aquaFaded }
}
