#!/bin/bash
# Run on an isolated Xvfb display. Exercise normal playback, seeking, exit and EOF.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
export XDG_CONFIG_HOME="$tmp/config"
prefs="$XDG_CONFIG_HOME/zPlayer"
mkdir -p "$prefs"
printf 'jump=3\n' > "$prefs/settings.ini"
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -t 6 -c:v libx264 -preset ultrafast "$tmp/resume.mp4"

wait_for() {
    for _ in {1..100}; do
        if grep -qE "$1" "$log" 2>/dev/null; then return; fi
        kill -0 "$pid" || break
        sleep 0.1
    done
    tail -40 "$log"
    exit 1
}
open_file() {
    log="$tmp/$1.log"
    ZPLAYER_LOG="$log" "$bin" "$tmp/resume.mp4" &
    pid=$!
    wait_for 'playback restart complete'
    win=$(xdotool search --name 'resume.mp4.*zPlayer' | head -1)
    xdotool windowfocus "$win"
}
close_file() {
    xdotool key q
    wait "$pid"
    pid=
}
open_file first
xdotool key space
xdotool key Right
wait_for 'playback restart complete @ [34]\.'
close_file
test -s "$prefs/positions"
open_file second
grep -E 'playback restart complete @ [34]\.' "$log"
# Leave time to play the remaining three seconds and enter keep-open mode.
sleep 4
close_file
test ! -s "$prefs/positions"
open_file third
grep -E 'playback restart complete @ 0\.' "$log"
close_file

# Exercise a real button-down, pointer motion and button-up while paused.
open_file scrub
xdotool key space
eval "$(xdotool getwindowgeometry --shell "$win")"
# Scale the timeline exactly like the player at the fixture window's size.
scale=$(( WIDTH * 1000 / 1100 ))
if (( scale < 750 )); then scale=750; fi
if (( scale > WIDTH * 1000 / 660 )); then scale=$(( WIDTH * 1000 / 660 )); fi
if (( scale > HEIGHT * 1000 / 360 )); then scale=$(( HEIGHT * 1000 / 360 )); fi
y=$(( HEIGHT - 96 * scale / 1000 ))
xdotool mousemove --window "$win" "$((WIDTH / 4))" "$y"
sleep 0.4
xdotool mousedown 1
sleep 0.1
xdotool mousemove --window "$win" "$((WIDTH / 2))" "$y"
wait_for 'absolute-percent.*keyframes'
xdotool mousemove --window "$win" "$((WIDTH * 3 / 4))" "$y"
sleep 0.1
xdotool mouseup 1
wait_for 'playback restart complete @ 4\.[456789]'
close_file

# Pause on a long GOP. Repeated 3s taps must add up from the original
# position, even when intermediate previews fall on other keyframes.
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -t 60 -c:v libx264 -g 240 -preset ultrafast -y "$tmp/resume.mp4"
open_file burst
xdotool key space
sleep 0.25
xdotool key --delay 30 Right Right Right Right Right Right Right Right Right Right Right Right
wait_for 'playback restart complete @ 36\.'
xdotool key --delay 30 Left Left Left Left Left Left Left Left
wait_for 'playback restart complete @ 12\.'
close_file

# Direct, paused absolute seeks exercise the same time-pos setter on a long GOP.
report=$("$bin" --measure-seek "$tmp/resume.mp4")
echo "$report"
for target in 42 12 36; do
    grep -q "target_s=$target\.000000 landed_s=$target\.000000" <<< "$report"
done
