#!/usr/bin/env bash
# Test of tools/qa-session.sh and tools/qactl.py: the folders of a session lie inside its
# workdir, the real folders stay untouched, a file dialog (import in the settings) opens in the
# session's X server and starts inside the session, input commands refuse outside a session,
# `qa stop` leaves no process. Skipped with a note where the demo build or Xvfb, xdotool,
# ImageMagick, AT-SPI (python gi) are missing. Not run by CI yet (the job `qt` would need those
# packages and a release build with the demo; a workflow change the owner confirms).
#
# The test never touches the caller's display: DISPLAY and WAYLAND_DISPLAY are unset at once,
# every window lives on the session's own Xvfb.
#
#   cargo build --release -p kaiwa-app --features demo
#   tools/qa-session-test.sh
set -euo pipefail
unset DISPLAY WAYLAND_DISPLAY
root="$(cd "$(dirname "$0")/.." && pwd)"
base="${TMPDIR:-$HOME/.cache/claude}"
mkdir -p "$base"
work=$(mktemp -d -p "$base" qa-session-test.XXXXXX)
s1="$work/s1"
s2="$work/s2"
cleanup() {
    "$s1/qa" stop > /dev/null 2>&1 || true
    "$s2/qa" stop > /dev/null 2>&1 || true
    rm -rf "${work:?}"
}
trap cleanup EXIT
fail() {
    echo "FAIL: $1"
    exit 1
}

app="${KAIWA_BIN:-${CARGO_TARGET_DIR:-$root/target}/release/kaiwa}"
for tool in Xvfb xdotool import dbus-daemon python3; do
    command -v "$tool" > /dev/null || { echo "qa-session-test: ok (skipped: no $tool)"; exit 0; }
done
python3 -c 'import gi; gi.require_version("Atspi", "2.0")' 2> /dev/null \
    || { echo "qa-session-test: ok (skipped: no python gi / AT-SPI)"; exit 0; }
[ -x "$app" ] && grep -aq 'kaiwa:demo-build' "$app" \
    || { echo "qa-session-test: ok (skipped: $app is no demo build)"; exit 0; }
export KAIWA_BIN="$app"

sv() { (. "$1/session.env"; echo "${!2}"); }
# Windows of the session's X server.
windows() { DISPLAY="$1" xdotool search --onlyvisible --name . 2> /dev/null | wc -l; }

touch "$work/marker"

# Two sessions at once: each on its own display.
# The caller's app variables must not reach the app: a real profile, a real tutor on the network.
KAIWA_PROFILE=/nonexistent/real.kaiwa KAIWA_PROVIDER=ollama KAIWA_MODEL=real \
    KAIWA_OPENAI_BASE=http://example.invalid KAIWA_NOW=1:0 \
    "$root/tools/qa-session.sh" start "$s1" > "$work/s1.log" 2>&1 &
first=$!
"$root/tools/qa-session.sh" start "$s2" > "$work/s2.log" 2>&1 &
second=$!
wait "$first" || { cat "$work/s1.log"; fail "session 1 did not start"; }
wait "$second" || { cat "$work/s2.log"; fail "session 2 did not start"; }
d1=$(sv "$s1" DISPLAY)
[ "$d1" != "$(sv "$s2" DISPLAY)" ] || fail "two sessions share a display"
"$s2/qa" stop

# Folders: the app's environment points into the workdir, nowhere else.
app_pid=$(sv "$s1" APP_PID)
env_of_app=$(tr '\0' '\n' < "/proc/$app_pid/environ")
for var in HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_STATE_HOME XDG_RUNTIME_DIR \
    TMPDIR KAIWA_DATA KAIWA_MODELS KAIWA_DICT; do
    echo "$env_of_app" | grep "^$var=" | grep -q "^$var=$s1/" || fail "the app's $var is outside the session"
done
cwd=$(readlink "/proc/$app_pid/cwd")
case "$cwd" in "$s1"/*) ;; *) fail "the app's working directory $cwd is outside the session" ;; esac
echo "$env_of_app" | grep -qx "DISPLAY=$d1" || fail "the app is not on the session's display"
# Of all KAIWA_* only what the script sets itself.
extra=$(echo "$env_of_app" | grep '^KAIWA_' | cut -d= -f1 \
    | grep -vxE 'KAIWA_(DEMO|LANG|DATA|MODELS|DICT)' || true)
[ -z "$extra" ] || fail "the caller's variables reached the app: $extra"
echo "$env_of_app" | grep -qx "KAIWA_DEMO=1" || fail "the app is not in demo mode"
echo "$env_of_app" | grep -qx "SDL_AUDIODRIVER=dummy" || fail "SDL audio is not the dummy"
if echo "$env_of_app" | grep -qE '^(WAYLAND_DISPLAY|PULSE_SERVER|PIPEWIRE_REMOTE)='; then
    fail "the app sees the desktop's Wayland or audio server"
fi
echo "$env_of_app" | grep "^DBUS_SESSION_BUS_ADDRESS=" | grep -q "$s1/" \
    || fail "the app's D-Bus session is not the session's"
[ -z "$(ls -A "$s1/models")" ] || fail "the models folder is not empty"
[ -f "$s1/dict/kaiwa-dict-excerpt.sqlite" ] || fail "no copy of the demo dictionary"

png="$("$s1/qa" shot)"
[ "$png" = "$s1/shot-001.png" ] || fail "shot printed '$png'"
[ "$(python3 -c 'import struct,sys; print(struct.unpack(">II", open(sys.argv[1],"rb").read()[16:24]))' "$png")" = "(1366, 800)" ] \
    || fail "shot is not 1366x800"

# The file dialog: Settings, scroll to "Import an export", open it. A window of the session's X
# server, and it starts in the session (its path bar has the session's Documents folder).
before=$(windows "$d1")
"$s1/qa" press --role "page tab" Einstellungen > /dev/null 2>&1
DISPLAY="$d1" xdotool mousemove 600 500
for _ in $(seq 40); do
    DISPLAY="$d1" xdotool click 5
done
"$s1/qa" wait "Export importieren …" > /dev/null 2>&1 || fail "no import button on the settings page"
"$s1/qa" press "Export importieren …" > /dev/null 2>&1
opened=0
for _ in $(seq 50); do
    [ "$(windows "$d1")" -gt "$before" ] && { opened=1; break; }
    sleep 0.1
done
[ "$opened" = 1 ] || fail "no dialog window in the session's X server"
"$s1/qa" wait --role button Documents --timeout 10 > /dev/null 2>&1 \
    || fail "the dialog does not start in the session's Documents folder"
"$s1/qa" shot > /dev/null
"$s1/qa" key Escape

# Typing Japanese reaches a text field intact (the dialog is closed first).
"$s1/qa" press --role "page tab" Heute > /dev/null 2>&1
"$s1/qa" press "Gespräch starten" > /dev/null 2>&1
"$s1/qa" wait --role text "Deine Antwort" > /dev/null 2>&1 || fail "no answer field"
# Click the middle of the field, wherever the page puts it.
box=$("$s1/qa" find --role text "Deine Antwort" 2> /dev/null | head -1 \
    | sed -E 's/.*\[([0-9]+),([0-9]+) ([0-9]+)×([0-9]+)\].*/\1 \2 \3 \4/')
read -r bx by bw bh <<< "$box"
"$s1/qa" click $((bx + bw / 2)) $((by + bh / 2))
"$s1/qa" type "こんにちは、日本語"
[ "$("$s1/qa" text --role text "Deine Antwort" 2> /dev/null)" = "こんにちは、日本語" ] \
    || fail "Japanese text was typed wrong"

# actions.log: time, command, arguments, last shot.
grep -qP '^\S+\tshot\t\tshot-001$' "$s1/actions.log" || fail "actions.log lacks the first shot"
grep -qP '^\S+\ttype\t.*\tshot-002$' "$s1/actions.log" || fail "actions.log lacks the type line"

# Nothing outside the session changed.
for dir in "$HOME/.local/share/kaiwa" "$HOME/.config/kaiwa" "$HOME/.cache/kaiwa"; do
    [ -d "$dir" ] || continue
    [ -z "$(find "$dir" -newer "$work/marker" 2> /dev/null | head -1)" ] || fail "$dir was touched"
done

# Input commands refuse outside a session: no QA_WORKDIR, or another DISPLAY than the session's
# (an unused number, so nothing real is hit even if the guard were broken).
for cmd in "click 1 1" "key space" "type x" "hover 1 1" "drag 1 1 2 2" shot; do
    # shellcheck disable=SC2086
    out=$(env -u QA_WORKDIR DISPLAY=:98765 python3 "$root/tools/qactl.py" $cmd 2>&1) \
        && fail "qactl $cmd ran without a session"
    echo "$out" | grep -q "not inside a session" || fail "qactl $cmd: unexpected '$out'"
done

# Stop: no process, no socket; shots and the log stay.
pids="$(sv "$s1" APP_PID) $(sv "$s1" BUS_PIDS) $(sv "$s1" XVFB_PID)"
"$s1/qa" stop
for pid in $pids; do
    ! kill -0 "$pid" 2> /dev/null || fail "process $pid is still there after stop"
done
[ -z "$(ps -o pid= -g "$app_pid" 2> /dev/null)" ] || fail "the app's process group is still there"
[ ! -e "/tmp/.X11-unix/X${d1#:}" ] || fail "the X socket is still there"
[ -f "$s1/shot-001.png" ] && [ -f "$s1/actions.log" ] || fail "stop removed shots or the log"
"$s1/qa" shot > /dev/null 2>&1 && fail "qa works after stop"
echo "qa-session-test: ok"
