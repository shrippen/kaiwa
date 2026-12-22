.pragma library
.import "colors.js" as Colors
.import "shapes.js" as Shapes

// Clothes and extras as shapes in head space, painted in list order. A shape is
// { z: depth, path, color, stroke: a line instead of an area, width }.

function area(list, path, color, z) {
    list.push({ z: z || 0, path: path, color: color, stroke: false, width: 3 })
}

function line(list, path, color, width, z) {
    list.push({ z: z || 0, path: path, color: color, stroke: true, width: width })
}

// Shirt collar, over a white shirt front where a tie or bow sits on it.
function collar(list, h) {
    const c = Colors.tokens
    if (h.clothes !== "shirt") {
        area(list, "M-34,142L0,232L34,142Z", c.fg0)
    }
    area(list, "M-36,136L-4,170L-22,196L-54,152ZM36,136L4,170L22,196L54,152Z", h.clothes === "shirt" ? h.shirt2 : c.fg1)
}

var garments = {
    round: function (list, h) {
        area(list, "M-36,140Q0,176 36,140L46,154Q0,204 -46,154Z", h.shirt2)
    },
    hood: function (list, h) {
        area(list, "M-58,152C-58,118 -34,112 -26,124Q0,170 26,124C34,112 58,118 58,152Q0,214 -58,152Z", Colors.mix(h.shirt, Colors.tokens.bgVoid, 0.28))
        line(list, "M-13,186L-15,220M13,186L15,220", h.shirt2, 5)
    },
    shirt: collar,
    tie: function (list, h) {
        collar(list, h)
        area(list, "M-9,168L9,168L6,182L13,232L-13,232L-6,182Z", h.accent)
    },
    bow: function (list, h) {
        collar(list, h)
        area(list, "M0,176L-22,164L-22,190ZM0,176L22,164L22,190Z", h.accent)
    },
    polo: function (list, h) {
        area(list, "M-40,138L0,176L40,138L52,156L6,196L0,184L-6,196L-52,156Z", Colors.mix(h.shirt, Colors.tokens.fg0, 0.5))
    },
    coat: function (list, h) {
        const c = Colors.tokens
        area(list, "M-30,142L0,226L30,142Z", h.extras.gr ? c.cyanNeutral : c.fg1)
        area(list, "M-36,136L-8,206L-30,232L-66,158ZM36,136L8,206L30,232L66,158Z", Colors.mix(h.shirt, h.shirt === c.fg0 ? c.bg2 : c.fg0, 0.2))
    },
    kimono: function (list, h) {
        area(list, "M-46,132L8,212L16,194L-32,122ZM46,132L-10,218L-18,200L32,122Z", h.shirt2)
        area(list, "M-60,146L4,232L10,214L-46,132ZM60,146L-6,236L-12,218L46,132Z", h.accent)
    },
    apron: function (list, h) {
        area(list, "M-34,138Q0,168 34,138L42,150Q0,186 -42,150Z", h.shirt2)
        area(list, "M-52,150L-30,232L30,232L52,150L40,146L26,196L-26,196L-40,146Z", Colors.mix(h.accent, Colors.tokens.bgVoid, 0.15))
    },
    scarf: function (list, h) {
        area(list, "M-34,136Q0,166 34,136L40,150Q0,186 -40,150Z", h.accent)
        area(list, "M0,164L-20,204L-4,196L2,212L18,190Z", h.accent)
    }
}

function clothes(h) {
    const list = []
    garments[h.clothes](list, h)
    return list
}

// What is worn on the head or grows on the face, in painting order.
var trinkets = {
    ear: function (list, h) {
        for (const side of [-1, 1]) {
            area(list, Shapes.ellipse(side * (h.w + 1), 40, 5, 6), Colors.tokens.yellowBright, 4)
        }
    },
    flower: function (list, h) {
        const x = (h.flip ? 1 : -1) * 56
        for (let i = 0; i < 5; i++) {
            const a = i * Shapes.TAU / 5
            area(list, Shapes.ellipse(x + Math.cos(a) * 10, -66 + Math.sin(a) * 10, 8, 8), Colors.tokens.redBright, 30)
        }
        area(list, Shapes.ellipse(x, -66, 5, 5), Colors.tokens.yellowBright, 31)
    },
    pin: function (list) {
        line(list, "M34,-112L74,-84", Colors.tokens.yellowBright, 5, 26)
        area(list, Shapes.ellipse(76, -82, 7, 7), Colors.tokens.redBright, 27)
    },
    band: function (list, h) {
        const w = h.w
        area(list, `M${-w - 4},-46Q0,-116 ${w + 4},-46L${w + 2},-60Q0,-130 ${-w - 2},-60Z`, Colors.tokens.orangeBright, 26)
    },
    head: function (list, h) {
        const w = h.w
        area(list, `M${-w - 3},-36Q0,-66 ${w + 3},-36L${w + 3},-56Q0,-86 ${-w - 3},-56Z`, Colors.tokens.fg0, 26)
    },
    cap: function (list, h) {
        const c = Colors.tokens
        const w = h.w
        area(list, `M${-w - 8},-56C${-w - 14},-126 ${w + 14},-126 ${w + 8},-56Q0,-80 ${-w - 8},-56Z`, h.shirt, 28)
        area(list, `M${-w - 8},-60Q0,-86 ${w + 8},-60L${w + 8},-48Q0,-74 ${-w - 8},-48Z`, c.bgVoid, 29)
        area(list, `M${-w + 6},-56Q0,-78 ${w - 6},-56Q0,-34 ${-w + 6},-56Z`, Colors.mix(h.shirt, c.bgVoid, 0.45), 30)
        area(list, Shapes.ellipse(0, -92, 8, 8), c.yellowBright, 31)
    },
    set: function (list, h) {
        const c = Colors.tokens
        const w = h.w
        line(list, `M${-w - 6},4C${-w - 14},-130 ${w + 14},-130 ${w + 6},4`, c.fg3, 6, 28)
        area(list, Shapes.ellipse(-w - 5, 12, 10, 16), c.bg2, 28)
        line(list, `M${-w - 2},26Q-60,70 -26,68`, c.fg3, 4, 34)
        area(list, Shapes.ellipse(-24, 68, 5, 5), c.orangeBright, 35)
    },
    mus: function (list, h) {
        const color = h.hairStyle === "bald" ? h.hair : Colors.mix(h.hair, Colors.tokens.bgVoid, 0.2)
        area(list, "M0,45C-10,40 -24,44 -29,53C-18,53 -8,52 0,49C8,52 18,53 29,53C24,44 10,40 0,45Z", color, MUSTACHE_DEPTH)
    },
    brd: function (list, h) {
        area(list, `M-34,70C-32,96 -18,${h.chin + 9} 0,${h.chin + 9}C18,${h.chin + 9} 32,96 34,70C22,80 14,82 0,82C-14,82 -22,80 -34,70Z`, h.hair, BEARD_DEPTH)
    }
}

// The portrait treats these two on their own: the mustache is drawn dot by dot, the beard lies
// under the features.
var MUSTACHE_DEPTH = 33
var BEARD_DEPTH = 20

function extras(h) {
    const list = []
    for (const name in trinkets) {
        if (h.extras[name]) {
            trinkets[name](list, h)
        }
    }
    return list
}
