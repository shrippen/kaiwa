.pragma library
.import "colors.js" as Colors

// The characters of the scenarios (their `face` ids) as data: who has which head, hair,
// clothes and extras. Add a line for a new face; tst_facecast.qml finds a missing one.

// Head shapes: width, top, chin, jaw, brow weight. f, r, o are women; m, s, b men.
var builds = {
    f: { w: 72, top: -92, chin: 86, jaw: 30, brow: 4.2 },
    r: { w: 76, top: -88, chin: 80, jaw: 42, brow: 4.4 },
    o: { w: 70, top: -94, chin: 91, jaw: 30, brow: 3.8 },
    m: { w: 75, top: -92, chin: 94, jaw: 48, brow: 7, man: true },
    s: { w: 72, top: -94, chin: 96, jaw: 36, brow: 6, man: true },
    b: { w: 79, top: -90, chin: 92, jaw: 58, brow: 8, man: true }
}

// id, hair style, hair colour, accent, shirt colour, clothes, build, extras.
// Extras: ear rings, flower, pin, band, head band, cap, headset (set), gr/gs round or square
// glasses, mus(tache), brd (beard), stub(ble), old.
var people = [
    ["kobayashi-mei", "part", "black", "yellow", "yellowNeutral", "round", "f", "ear"],
    ["nakamura-aki", "pixie", "brown", "blue", "blueNeutral", "hood", "r", ""],
    ["sato-ken", "messy", "black", "aqua", "aquaFaded", "hood", "s", ""],
    ["yamada-yui", "bun", "brown", "cyan", "orangeBright", "round", "f", ""],
    ["morita-haruka", "pony", "chestnut", "aqua", "aquaNeutral", "hood", "o", "band"],
    ["ishikawa", "low", "black", "cyan", "fg0", "coat", "o", "gr"],
    ["misaki", "fringe", "chestnut", "purple", "purpleNeutral", "round", "r", "ear"],
    ["okada", "short", "black", "yellow", "blueFaded", "tie", "m", "gs"],
    ["suzuki-father", "bald", "slate", "green", "aquaFaded", "polo", "b", "mus old"],
    ["yui", "long", "tea", "yellow", "yellowBright", "round", "f", "flower"],
    ["yamamoto", "bob", "brown", "aqua", "aquaNeutral", "shirt", "r", "gr"],
    ["endo", "part", "chestnut", "cyan", "cyanNeutral", "shirt", "r", ""],
    ["fujii", "low", "brown", "orange", "redFaded", "apron", "o", "gr"],
    ["ogawa", "low", "silver", "purple", "purpleFaded", "kimono", "r", "pin old"],
    ["daiki", "crop", "black", "red", "redNeutral", "hood", "m", "head"],
    ["nishida", "swept", "black", "blue", "bg2", "tie", "s", "gr"],
    ["suzuki-mother", "curly", "slate", "yellow", "yellowNeutral", "apron", "r", "old"],
    ["aoi", "pony", "black", "cyan", "blueFaded", "kimono", "f", "flower"],
    ["nakajima", "bun", "black", "blue", "blueFaded", "scarf", "o", ""],
    ["hayashi", "crop", "slate", "aqua", "blueNeutral", "tie", "b", "gs cap"],
    ["matsumoto", "pixie", "silver", "green", "aquaFaded", "round", "r", "ear old"],
    ["kobayashi-shop", "fringe", "black", "red", "redFaded", "scarf", "o", ""],
    ["takeda", "part", "black", "purple", "bg2", "shirt", "o", "gs set"],
    ["uketsuke", "low", "chestnut", "blue", "blueNeutral", "scarf", "f", "ear"],
    ["kenta", "messy", "tea", "orange", "orangeNeutral", "polo", "m", "stub"],
    ["yamada-elder", "bald", "silver", "aqua", "bg2", "polo", "s", "gr old brd"],
    ["tanaka-yui", "long", "black", "cyan", "cyanFaded", "round", "o", "ear"],
    ["kasse", "pony", "brown", "green", "aquaNeutral", "apron", "r", ""],
    ["kellner", "swept", "brown", "yellow", "bg1", "bow", "s", "mus"],
    ["schalter", "bob", "black", "blue", "blueFaded", "scarf", "f", "cap"],
    ["passantin", "curly", "brown", "yellow", "aquaFaded", "coat", "o", "ear"],
    ["ishida", "crop", "black", "green", "aquaFaded", "kimono", "s", ""],
    ["kimura", "short", "brown", "cyan", "cyanFaded", "tie", "b", ""],
    ["sakura", "hime", "black", "purple", "purpleBright", "hood", "f", ""],
    ["kellnerin", "bun", "chestnut", "orange", "orangeNeutral", "apron", "r", "ear"],
    ["verkaeufer", "curly", "tea", "purple", "purpleNeutral", "round", "s", "gr"],
    ["sato-colleague", "fringe", "brown", "cyan", "yellowNeutral", "shirt", "r", "gr"],
    ["tanaka-sensei", "short", "slate", "aqua", "orangeFaded", "tie", "b", "gr brd"]
]

function ids() {
    return people.map(function (p) { return p[0] })
}

// Three skin tones, taken in turn down the list; men's a little warmer.
function skin(index, man) {
    const c = Colors.tokens
    return Colors.mix(Colors.mix(c.fg0, c.fg2, [0.1, 0.3, 0.55][index * 7 % 3]), c.orangeBright, man ? 0.23 : 0.17)
}

// The light on the hair: white on grey and bald heads, else the hair's colour lifted.
function shine(style, colour) {
    const c = Colors.tokens
    if (style === "bald" || colour === "silver" || colour === "slate") {
        return c.fg0
    }
    return Colors.mix(Colors.hair[colour], colour === "black" ? c.blueBright : c.orangeBright, 0.36)
}

// One person's line as everything the drawing needs.
function build(line, index) {
    const c = Colors.tokens
    const [id, style, colour, accent, shirt, clothes, head, list] = line
    const extras = {}
    list.split(" ").forEach(function (x) { extras[x] = true })
    const man = builds[head].man === true
    return Object.assign({}, builds[head], {
        id: id, index: index, man: man, hairStyle: style,
        hair: Colors.hair[colour], blackHair: colour === "black", shine: shine(style, colour),
        accent: Colors.accents[accent].accent, ground: Colors.accents[accent].ground,
        shirt: c[shirt], shirt2: shirt === "fg0" ? c.cyanBright : c.fg0, clothes: clothes,
        extras: extras, old: extras.old === true, glasses: extras.gr === true || extras.gs === true,
        flip: index % 2 === 1, skin: skin(index, man), blush: c.redBright,
        lip: man ? Colors.mix(c.redFaded, c.orangeBright, 0.42) : Colors.mix(c.redNeutral, c.orangeBright, 0.2)
    })
}

// The character of a face id, or null where the cast has none.
var built = {}
function character(id) {
    if (built[id] === undefined) {
        const index = ids().indexOf(id)
        built[id] = index < 0 ? null : build(people[index], index)
    }
    return built[id]
}
