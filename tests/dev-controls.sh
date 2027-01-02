#!/usr/bin/env bash
# Run in an isolated Xvfb session. Use real input and a second launch to check
# state, not merely the existence of a preference.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
pid=
finish() {
    if [[ -n $pid ]] && kill -0 "$pid" 2>/dev/null; then kill "$pid"; fi
    rm -rf "$tmp"
}
trap finish EXIT
export XDG_CONFIG_HOME="$tmp/config" ZPLAYER_LOG="$tmp/player.log"
config="$XDG_CONFIG_HOME/zPlayer"
mkdir -p "$config" "$tmp/series"
printf '1\n00:00:00,000 --> 00:00:48,000\nSample\n' >"$tmp/sub.srt"
ffmpeg -nostdin -v error -f lavfi -i color=s=640x360:r=24 -i "$tmp/sub.srt" \
    -t 50 -map 0:v -map 1 -map 1 -c:v libx264 -preset ultrafast -c:s copy "$tmp/series/ep2.mkv"
for n in 1 3 11; do cp "$tmp/series/ep2.mkv" "$tmp/series/ep$n.mkv"; done
cat >"$config/settings.ini" <<CFG
language=en
window_mode=2
remember_tracks=true
shortcuts=---1-----
start_volume=60
remember_volume=false
feedback=2
folder_auto=true
screenshot_format=jpg
screenshot_dir=$tmp/Frame shots
CFG
wait_for() {
    for _ in {1..120}; do
        if grep -qE "$1" "$ZPLAYER_LOG" 2>/dev/null; then return; fi
        sleep .07
    done
    echo "Missing $1"
    tail -20 "$ZPLAYER_LOG"
    exit 1
}
start() {
    "$bin" --software "$tmp/series/ep2.mkv" &
    pid=$!
    win=$(timeout 12 xdotool search --sync --onlyvisible --pid "$pid" | head -1)
    xdotool windowfocus "$win" windowmove "$win" 0 0
    wait_for 'playback restart complete'
    wait_for 'ep11.mkv.*append'
}
stop() {
    xdotool key q
    wait "$pid"
    pid=
}
start
xdotool windowsize "$win" 1000 600 mousemove --window "$win" 310 184
sleep .4
xdotool click --repeat 2 --delay 95 1
wait_for 'command: cycle,.*name="fullscreen"'
sleep .5
xdotool key Escape
sleep .5
xdotool mousemove --window "$win" 310 184 mousedown 1
wait_for 'Set property: speed=2 -> 1'
xdotool mouseup 1
wait_for 'Set property: speed=1 -> 1'
sleep .4
! grep -q 'command: cycle,.*name="pause"' "$ZPLAYER_LOG" || exit 1
xdotool click 1
wait_for 'command: cycle,.*name="pause"'
xdotool key j 1
wait_for 'command: screenshot-to-file'
xdotool click 2
wait_for 'command: cycle,.*name="mute"'
xdotool click 5
wait_for 'command: add,.*name="volume", value="-5'
wait_for 'Set property: volume=60 -> 1'
stop
test "$(grep -c 'command: cycle,.*name="pause"' "$ZPLAYER_LOG")" = 1
test "$(grep 'command: loadfile.*append' "$ZPLAYER_LOG" | head -1 | grep -c ep3.mkv)" = 1
test "$(ffprobe -v error -show_entries stream=width,height -of csv=p=0 "$tmp/Frame shots/"*.jpg)" = 640,360
grep -q ',2$' "$config/tracks.ini"
grep -q ',1000,600$' "$config/window.ini"
export ZPLAYER_LOG="$tmp/next.log"
start
wait_for 'Set property: file-local-options/sid=2 -> 1'
xdotool getwindowgeometry "$win" | grep "Geometry: 1000x600"
stop
echo 'Gestures, volume, ordered folder, shortcuts, JPEG, window and subtitle history OK'
