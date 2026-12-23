#!/usr/bin/env bash
# Runs the QML tests of the app without a screen (app/qml/tests). Needs Qt 6 with QtTest and
# Kirigami; no microphone, no speech models, no tutor: the pages run on stand-ins for the app
# objects (app/qml/tests/stub, AppObject.qml). CI runs it in the job `qt`; `kaiwa-sim run` runs
# the files persona checks name (crates/kaiwa-sim/src/qml.rs).
#
#   tools/qml-tests.sh
set -euo pipefail
cd "$(dirname "$0")/.."
RUNNER=${QMLTESTRUNNER:-/usr/lib/qt6/bin/qmltestrunner}
# Not `qmltestrunner` from the path: where Qt 5 is installed too, that is Qt 5's.
[ -x "$RUNNER" ] || RUNNER=$(command -v qmltestrunner6 || command -v qmltestrunner-qt6 || true)
[ -n "$RUNNER" ] || { echo "no Qt 6 qmltestrunner found; set QMLTESTRUNNER" >&2; exit 1; }
QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 QML_XHR_ALLOW_FILE_READ=1 "$RUNNER" -input app/qml/tests -import app/qml -import app/qml/tests/stub

# Kante's words in both languages of the app: the files of words.qrc next to a main page, as
# the engine finds them in the app, on a German and on an English system.
words=$(mktemp -d)
trap 'rm -rf "$words"' EXIT
mkdir "$words/i18n"
cp app/qml/tests/words/Main.qml "$words/"
sed -n 's|.*alias="\([^"]*\)">\([^<]*\)<.*|\1 \2|p' app/qml/words.qrc | while read -r alias file; do
  cp "app/qml/$file" "$words/$alias"
done
for lang in de_DE en_US; do
  LANGUAGE=$lang LC_ALL=$lang.UTF-8 QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 \
    "$(dirname "$RUNNER")/qml" -I app/qml "$words/Main.qml"
done
