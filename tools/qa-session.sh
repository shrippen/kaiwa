#!/usr/bin/env bash
# One isolated QA session of the Kaiwa demo app (skill qa-personas; rounds: qa/ui/), modelled
# on Kontra's scripts/qa-session.sh. The app never sees the desktop, the real data, audio
# devices or the keyring of the owner:
#
#   Xvfb :N ─► kaiwa (xcb, release build with the demo, recorded tutor answers, no models,
#              own D-Bus session + AT-SPI bus, own HOME and XDG folders) ─► qactl.py
#
#   tools/qa-session.sh start <workdir> [--size 1366x800] [--lang de|en] [-- <kaiwa args>]
#   <workdir>/qa <command>        qactl.py in this session: shot, click, drag, key, type, hover,
#                                 tree, find, press, text, wait, layout, focus
#   <workdir>/qa stop             end the session, no process stays
#   tools/qa-session.sh stop <workdir>   the same
#
#   start returns once the window is painted. <workdir> holds session.env (DISPLAY, buses,
#   PIDs, folders; sourceable), the wrapper qa, home/ data/ models/ runtime/ tmp/ and the logs.
#   shot-<nr>.png (one pixel per click coordinate: no scaling) and actions.log stay after stop.
#   Only the process groups in session.env are stopped, each by PID and start time (and boot
#   id), never a process found by name.
#
# Isolation:
#   - KAIWA_DEMO=1: the demo profile is made fresh in $TMPDIR (= <workdir>/tmp); a profile
#     outside the profiles directory is "EnvOnly": the system keyring is never read or written
#     (crates/kaiwa-ai/src/secrets.rs). KAIWA_DATA, KAIWA_MODELS (empty), KAIWA_DICT (a copy of
#     data/dict) lie in the workdir. The private session bus has no Secret Service either.
#   - No Wayland, no PulseAudio/PipeWire (own XDG_RUNTIME_DIR), SDL_AUDIODRIVER=dummy, ALSA
#     set to a null device: no microphone, no sound.
#   - Not isolated by a namespace: the app runs as the owner's user, so it could open a file by
#     an absolute path; the session only makes sure nothing points there.
#
# Binary: $KAIWA_BIN, else $CARGO_TARGET_DIR/release/kaiwa, else target/release/kaiwa; it must
# be built with the demo: cargo build --release -p kaiwa-app --features demo
# These scripts are no part of any package (packaging/ lists its files by name).
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"

# Start time of a process (field 22 of /proc/<pid>/stat, in ticks since boot). With the boot id it
# names one process for good: a PID alone is reused.
pstart() {
    awk -F') ' '{ split($2, f, " "); print f[20] }' "/proc/$1/stat" 2> /dev/null
}
# PID in the lock file of an X display (empty if there is none).
lock_pid() {
    { tr -d ' \n' < "/tmp/.X$1-lock"; } 2> /dev/null || true
}
boot_id() {
    cat /proc/sys/kernel/random/boot_id
}

# Ends a background session. session.env lists its process group leaders as "pid:start". A
# group is signalled only if its leader is still the process we started (same start time, same
# boot) or is gone: then no other process can hold that PID, and what still runs in the group
# is ours. A PID that now belongs to another process is left alone, whatever it leads.
stop_session() {
    local dir="$1"
    if [ ! -f "$dir/session.env" ]; then
        echo "qa-session: $dir has no session.env" >&2
        return 2
    fi
    [ -e "$dir/stopped" ] && return 0
    (
        # shellcheck disable=SC1091
        . "$dir/session.env"
        ours() {
            [ "$BOOT_ID" = "$(boot_id)" ] || return 1
            [ -d "/proc/${1%%:*}" ] || return 0
            [ "$(pstart "${1%%:*}")" = "${1##*:}" ]
        }
        running() {
            local entry
            for entry in $PROCS; do
                ours "$entry" && kill -0 -- "-${entry%%:*}" 2> /dev/null && return 0
            done
            return 1
        }
        signal() {
            local entry
            for entry in $PROCS; do
                ours "$entry" && kill "-$1" -- "-${entry%%:*}" 2> /dev/null || true
            done
        }
        signal TERM
        for _ in $(seq 50); do
            running || break
            sleep 0.1
        done
        signal KILL
        rm -rf "${dir:?}/runtime"
    )
    date +%FT%T > "$dir/stopped"
}

case "${1:-}" in
    stop)
        [ $# -eq 2 ] || { echo "qa-session: stop <workdir>" >&2; exit 2; }
        stop_session "$(realpath "$2")"
        exit $?
        ;;
    start)
        [ $# -ge 2 ] || { echo "qa-session: start <workdir> [options]" >&2; exit 2; }
        mkdir -p "$2"
        work="$(realpath "$2")"
        shift 2
        if [ -e "$work/session.env" ] && [ ! -e "$work/stopped" ]; then
            echo "qa-session: $work holds a running session" >&2
            exit 2
        fi
        # Not the caller's terminal or pipe: the session outlives this script.
        exec < /dev/null
        ;;
    *)
        echo "usage: qa-session.sh start <workdir> [--size WxH] [--lang de|en] [-- kaiwa args] | stop <workdir>" >&2
        exit 2
        ;;
esac

size="1366x800" lang="de"
while [ $# -gt 0 ]; do
    case "$1" in
        --size) size="$2"; shift 2 ;;
        --lang) lang="$2"; shift 2 ;;
        --) shift; break ;;
        *) echo "qa-session: unknown option $1 (see the head of this script)" >&2; exit 2 ;;
    esac
done

app="${KAIWA_BIN:-${CARGO_TARGET_DIR:-$repo/target}/release/kaiwa}"
app="$(realpath -m "$app")"
if [ ! -x "$app" ]; then
    echo "qa-session: $app not found; cargo build --release -p kaiwa-app --features demo first" >&2
    exit 2
fi
if ! grep -aq 'kaiwa:demo-build' "$app"; then
    echo "qa-session: $app has no demo; build it with --features demo" >&2
    exit 2
fi

for part in stopped data models runtime home tmp dict session.env qa; do
    rm -rf "${work:?}/$part"
done
mkdir -p "$work/data" "$work/models" "$work/runtime" "$work/tmp" "$work/dict"
chmod 700 "$work/runtime"
# A copy of the demo's dictionary excerpt: the app never reads the repository's file.
cp "$repo/data/dict/kaiwa-dict-excerpt.sqlite" "$work/dict/"

xvfb_pid="" app_pid="" bus_pids=()
cleanup() {
    [ -n "$app_pid" ] && kill -- "-$app_pid" 2> /dev/null || true
    for pid in "${bus_pids[@]}"; do
        kill -- "-$pid" 2> /dev/null || true
    done
    [ -n "$xvfb_pid" ] && kill -- "-$xvfb_pid" 2> /dev/null || true
    wait 2> /dev/null || true
    echo "qa-session: start failed, see the logs in $work" >&2
}
trap cleanup EXIT INT TERM

# A free display from :99 up. Xvfb takes its lock file atomically; the display is ours only
# when the lock holds our Xvfb's PID (a socket may be another session's).
display=99
while :; do
    if [ ! -e "/tmp/.X11-unix/X$display" ] && [ ! -e "/tmp/.X$display-lock" ]; then
        setsid Xvfb ":$display" -screen 0 "${size}x24" -nolisten tcp > "$work/xvfb.log" 2>&1 &
        xvfb_pid=$!
        state=wait
        for _ in $(seq 100); do
            if ! kill -0 "$xvfb_pid" 2> /dev/null; then
                state=ended
                break
            fi
            if [ "$(lock_pid "$display")" = "$xvfb_pid" ] \
                && [ -e "/tmp/.X11-unix/X$display" ]; then
                state=up
                break
            fi
            sleep 0.1
        done
        [ "$state" = up ] && break
        if [ "$state" = wait ]; then
            echo "qa-session: Xvfb :$display did not come up (see $work/xvfb.log)" >&2
            exit 1
        fi
        wait "$xvfb_pid" 2> /dev/null || true
        xvfb_pid=""
        if ! grep -qE 'already active|Cannot establish any listening sockets' "$work/xvfb.log"; then
            echo "qa-session: Xvfb did not start (see $work/xvfb.log)" >&2
            exit 1
        fi
    fi
    display=$((display + 1))
    if [ "$display" -gt 199 ]; then
        echo "qa-session: no free display :99 to :199" >&2
        exit 1
    fi
done
procs=("$xvfb_pid:$(pstart "$xvfb_pid")")

# The session's own home: every config, cache and data folder lies inside the workdir.
home="$work/home"
mkdir -p "$home/.config" "$home/.local/share" "$home/.local/state" "$home/.cache" \
    "$home/Documents" "$home/Downloads" "$home/Desktop"
cat > "$home/.config/user-dirs.dirs" <<DIRS
XDG_DESKTOP_DIR="$home/Desktop"
XDG_DOCUMENTS_DIR="$home/Documents"
XDG_DOWNLOAD_DIR="$home/Downloads"
DIRS
# ALSA: only a null device, so no sound card is opened.
cat > "$work/asound.conf" <<'ALSA'
pcm.!default { type null }
ctl.!default { type hw card 99 }
ALSA

# The environment is built from nothing (env -i) before anything starts, the buses too: what
# the caller has set must not reach the app (KAIWA_PROFILE would open a real profile,
# KAIWA_PROVIDER a real tutor, a desktop bus a portal). Only PATH and the locale pass. Started
# in the session's Documents folder: a file dialog opens in the working directory (the
# repository otherwise).
allowed=(PATH="$PATH")
for var in LANG LANGUAGE LC_ALL $(compgen -v LC_ || true); do
    [ -z "${!var:-}" ] || allowed+=("$var=${!var}")
done
clean=(env -i --chdir="$home/Documents" "${allowed[@]}"
    QT_QPA_PLATFORM=xcb DISPLAY=":$display" XDG_RUNTIME_DIR="$work/runtime"
    HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_DATA_HOME="$home/.local/share"
    XDG_CACHE_HOME="$home/.cache" XDG_STATE_HOME="$home/.local/state" TMPDIR="$work/tmp"
    SDL_AUDIODRIVER=dummy ALSA_CONFIG_PATH="$work/asound.conf"
    QT_SCALE_FACTOR=1 QT_AUTO_SCREEN_SCALE_FACTOR=0 QT_ENABLE_HIGHDPI_SCALING=0
    KAIWA_DEMO=1 KAIWA_LANG="$lang" KAIWA_DATA="$work/data" KAIWA_MODELS="$work/models"
    KAIWA_DICT="$work/dict/kaiwa-dict-excerpt.sqlite")

# A session bus, the accessibility bus beside it and the AT-SPI registry on it, all started
# here (not by activation: that would reach the desktop's systemd). Qt and qactl find the
# accessibility bus by AT_SPI_BUS_ADDRESS.
A11Y_CONF=/usr/share/defaults/at-spi2/accessibility.conf
REGISTRY=/usr/lib/at-spi2-registryd
bus() {
    local name="$1"
    shift
    setsid "${clean[@]}" dbus-daemon "$@" --nofork --print-address=3 3> "$work/$name" \
        > "$work/$name.log" 2>&1 &
    bus_pids+=("$!")
    procs+=("$!:$(pstart "$!")")
    for _ in $(seq 50); do
        [ -s "$work/$name" ] && return
        sleep 0.1
    done
    echo "qa-session: bus $name did not start (see $work/$name.log)" >&2
    exit 1
}
bus session --session --address="unix:dir=$work/runtime"
bus a11y --config-file="$A11Y_CONF" --address="unix:dir=$work/runtime"
clean+=(DBUS_SESSION_BUS_ADDRESS="$(head -1 "$work/session")"
    AT_SPI_BUS_ADDRESS="$(head -1 "$work/a11y")" QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1)
setsid "${clean[@]}" "$REGISTRY" > "$work/registry.log" 2>&1 &
bus_pids+=("$!")
procs+=("$!:$(pstart "$!")")

setsid "${clean[@]}" "$app" "$@" > "$work/kaiwa.log" 2>&1 &
app_pid=$!
procs+=("$app_pid:$(pstart "$app_pid")")

# Wait for the window (xdotool), at most 60 s. The X server is Kaiwa's alone.
window=""
for _ in $(seq 600); do
    window="$(DISPLAY=":$display" xdotool search --onlyvisible --name . 2> /dev/null | head -1 || true)"
    [ -n "$window" ] && break
    if ! kill -0 "$app_pid" 2> /dev/null; then
        echo "qa-session: Kaiwa ended before its window appeared (see $work/kaiwa.log)" >&2
        exit 1
    fi
    sleep 0.1
done
if [ -z "$window" ]; then
    echo "qa-session: no window after 60 s (see $work/kaiwa.log)" >&2
    exit 1
fi
# The window exists before it is painted: the first shot would be black. Wait for a pixel
# that is not (at most 20 s).
for _ in $(seq 200); do
    peak="$(DISPLAY=":$display" import -window root -format '%[fx:maxima]' info: 2> /dev/null || true)"
    [ -n "$peak" ] && [ "$peak" != 0 ] && break
    sleep 0.1
done

# Session file (sourceable) and the wrapper that runs qactl.py inside the session.
{
    printf '%s=%q\n' DISPLAY ":$display" XDG_RUNTIME_DIR "$work/runtime" \
        KAIWA_DATA "$work/data" KAIWA_MODELS "$work/models" TMPDIR "$work/tmp" \
        QA_WORKDIR "$work" QA_WINDOW "$window" XVFB_PID "$xvfb_pid" APP_PID "$app_pid" \
        BUS_PIDS "${bus_pids[*]}" PROCS "${procs[*]}" BOOT_ID "$(boot_id)" HOME_DIR "$home" \
        DBUS_SESSION_BUS_ADDRESS "$(head -1 "$work/session")" \
        AT_SPI_BUS_ADDRESS "$(head -1 "$work/a11y")" QT_LINUX_ACCESSIBILITY_ALWAYS_ON 1
} > "$work/session.env"
{
    echo '#!/usr/bin/env bash'
    echo '# qactl.py inside this session (written by qa-session.sh start); "stop" ends it.'
    echo 'set -euo pipefail'
    echo 'here="$(cd "$(dirname "$0")" && pwd)"'
    printf 'if [ "${1:-}" = stop ]; then exec %q stop "$here"; fi\n' "$repo/tools/qa-session.sh"
    echo '[ ! -e "$here/stopped" ] || { echo "qa: session stopped" >&2; exit 1; }'
    echo 'set -a'
    echo '. "$here/session.env"'
    echo 'set +a'
    printf 'exec env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE QT_QPA_PLATFORM=xcb python3 -W ignore::DeprecationWarning %q "$@"\n' \
        "$repo/tools/qactl.py"
} > "$work/qa"
chmod +x "$work/qa"
trap - EXIT INT TERM
echo "qa-session: DISPLAY=:$display window $window"
echo "qa-session: started, use $work/qa"
