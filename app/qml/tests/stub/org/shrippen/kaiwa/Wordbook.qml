import QtQuick

// Stands in for the Rust object `Wordbook` in the QML tests: the rows are set by the test and
// every call is kept in `calls` as [name, args...].
QtObject {
    property string list: ""
    property string error: ""
    // Why the tutor translates no more phrases, in words.
    property string note: ""
    // What reviewThese answers: how many words the round holds.
    property int reviewable: 1
    property var calls: []

    function record(name, args) { calls = calls.concat([[name].concat(args)]) }
    function last(name) {
        const all = calls.filter(c => c[0] === name)
        return all.length > 0 ? all[all.length - 1].slice(1) : null
    }
    function find(filter, query) { record("find", [filter, query]) }
    function explainPhrases() { record("explainPhrases", []) }
    function stop() { record("stop", []) }
    function reviewThese(filter, query) { record("reviewThese", [filter, query]); return reviewable }
}
