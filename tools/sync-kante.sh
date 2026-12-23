#!/usr/bin/env bash
# Copies Kante's QML module unchanged into the app (GUI rule: generated from Kante, not
# inspired by it) and writes the resource file that compiles it into the binary, so
# `import Kante` works without an import path.
#
#   tools/sync-kante.sh [path to the Kante checkout, default ../Kante]
#
# It records Kante's commit in app/qml/kante.ref. CI (job `qt`) checks that commit out, runs
# this script and fails when app/qml differs. So Kante's main moving on does not break CI
# here; a newer Kante arrives by running this script against it. Sync only from commits on
# Kante's main: CI does not check that.
set -euo pipefail
cd "$(dirname "$0")/.."
KANTE=${1:-../Kante}
[ -f "$KANTE/qml/Kante/qmldir" ] || { echo "no Kante checkout at $KANTE" >&2; exit 1; }
# Read before anything is copied: without a commit to record, the copy stays as it is.
ref=$(git -C "$KANTE" rev-parse HEAD)
rm -rf app/qml/Kante
cp -r "$KANTE/qml/Kante" app/qml/Kante
{
  echo '<!DOCTYPE RCC><RCC version="1.0">'
  echo '<qresource prefix="/qt/qml">'
  (cd app/qml && find Kante -type f | LC_ALL=C sort | sed 's|.*|  <file>&</file>|')
  echo '</qresource>'
  echo '</RCC>'
} > app/qml/kante.qrc
echo "$ref" > app/qml/kante.ref
echo "synced app/qml/Kante from $KANTE ($ref)"
