import QtQuick

// Stands in for the Rust object `CharacterMemory` in the QML tests: the list is whatever the
// test sets in `view`, and every call is kept in `calls` as [name, args...].
QtObject {
    property string view: ""
    property string error: ""
    property var calls: []

    function reload() { calls = calls.concat([["reload"]]) }
    function forget(character, keyword) { calls = calls.concat([["forget", character, keyword]]) }
    function forgetAll() { calls = calls.concat([["forgetAll"]]) }
    function count(name) { return calls.filter(c => c[0] === name).length }
    function last(name) {
        const all = calls.filter(c => c[0] === name)
        return all.length > 0 ? all[all.length - 1].slice(1) : null
    }
}
