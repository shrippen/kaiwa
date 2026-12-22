.pragma library

// The first object at or below `from` for which `test` holds: through children, footer,
// header, content and the dialogs and popups of a page (those hang in `data`). The pages'
// items have no names for the outside; a test finds one by what it shows.
function find(from, test, seen) {
    const visited = seen || new Set()
    if (!from || visited.has(from)) {
        return null
    }
    visited.add(from)
    if (test(from)) {
        return from
    }
    const kids = []
    for (let d = 0; from.data && d < from.data.length; d++) {
        kids.push(from.data[d])
    }
    for (let c = 0; from.children && c < from.children.length; c++) {
        kids.push(from.children[c])
    }
    kids.push(from.footer, from.header, from.contentItem)
    for (const kid of kids) {
        const hit = find(kid, test, visited)
        if (hit) {
            return hit
        }
    }
    return null
}

// Every object at or below `from` for which `test` holds, in the order `find` meets them.
function findAll(from, test) {
    const hits = []
    const seen = new Set()
    let hit = null
    // `find` stops at the first hit: hide the ones found so far by testing for them.
    while ((hit = find(from, n => !hits.includes(n) && test(n), new Set(seen)))) {
        hits.push(hit)
    }
    return hits
}
