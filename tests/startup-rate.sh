#!/bin/bash
# Direct-open speed is known before the decoder is released. Subsequent
# loads with --speed must observe the live speed instead of saved defaults.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
export XDG_CONFIG_HOME="$tmp" ZPLAYER_LOG="$tmp/log"
mkdir -p "$tmp/zPlayer"
printf 'resume=false\nauto_update=false\ndefault_speed=1.5\n' >"$tmp/zPlayer/settings.ini"
ffmpeg -loglevel error -f lavfi -i color=s=1920x1080:r=30 -t 20 -c:v libx264 -preset ultrafast "$tmp/first.mp4"
cp "$tmp/first.mp4" "$tmp/second.mp4"
"$bin" --speed 2 "$tmp/first.mp4" "$tmp/second.mp4" &
pid=$!
cleanup() {
    if kill -0 "$pid" 2>/dev/null; then kill "$pid" || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
win=$(timeout 12s xdotool search --sync --onlyvisible --pid "$pid" | head -1)
wait_for() {
    for _ in {1..100}; do
        if grep -Fq "$1" "$ZPLAYER_LOG"; then return; fi
        sleep .08
    done
    grep -E 'vd-lavc-threads|speed|Opening done:|restart complete' "$ZPLAYER_LOG" |tail -20
    exit 1
}
wait_for 'playback restart complete'
wait_for 'Set property: vd-lavc-threads=4'
xdotool windowfocus "$win" key z Next
wait_for 'second.mp4'
wait_for 'Set property: vd-lavc-threads=1'
xdotool key q
wait "$pid"

# On a regular launch the saved speed applies on every file. A one-off
# reset to 1× must not leak into the next file or its decoder budget.
export ZPLAYER_LOG="$tmp/regular.log"
"$bin" "$tmp/first.mp4" "$tmp/second.mp4" &
pid=$!
win=$(timeout 12s xdotool search --sync --onlyvisible --pid "$pid" | head -1)
wait_for 'playback restart complete'
wait_for 'Set property: speed=1.5'
xdotool windowfocus "$win" key z
wait_for 'Set property: speed=1 ->'
xdotool key Next
wait_for 'second.mp4'
for _ in {1..100}; do
    if [[ $(grep -Fc 'Set property: vd-lavc-threads=4' "$ZPLAYER_LOG") -ge 2 ]]; then break; fi
    sleep .08
done
[[ $(grep -Fc 'Set property: speed=1.5' "$ZPLAYER_LOG") -eq 2 ]]
[[ $(grep -Fc 'Set property: vd-lavc-threads=4' "$ZPLAYER_LOG") -eq 2 ]]
xdotool key q
wait "$pid"
