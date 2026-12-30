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
