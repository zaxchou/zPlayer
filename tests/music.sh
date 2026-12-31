#!/bin/bash
# Real audio decoding to a silent ALSA sink. No speakers or network required.
set -euo pipefail
tmp=$(mktemp -d)
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
export XDG_CONFIG_HOME="$tmp/conf" ALSA_CONFIG_PATH="$tmp/alsa.conf"
printf 'pcm.!default { type null }\n' > "$ALSA_CONFIG_PATH"
mkdir -p "$XDG_CONFIG_HOME/zPlayer"
printf 'resume=false\nauto_update=false\n' > "$XDG_CONFIG_HOME/zPlayer/settings.ini"
# The ALSA null plugin can consume silence much faster than real time.
ffmpeg -loglevel error -f lavfi -i anullsrc=r=44100 -t 1800 -metadata title='Test Audio' -metadata artist='zPlayer' "$tmp/music.flac"
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -t 30 -c:v libx264 -preset ultrafast "$tmp/movie.mp4"
log="$tmp/log"
ZPLAYER_LOG="$log" "${1:-target/release/zplayer}" "$tmp/music.flac" "$tmp/movie.mp4" &
pid=$!
wait_for() {
    for _ in {1..120}; do
        if [[ $(grep -Fc "$1" "$log" 2>/dev/null || true) -ge $2 ]]; then return; fi
        kill -0 "$pid" || break
        sleep .07
    done
    grep -E 'Playing:|AO:|restart complete|Run command: playlist|pause ->|Failed|error' "$log" |tail -22
    echo "Missing $1 ($2)"
    exit 1
}
wait_for 'audio=playing, video=eof' 1
# The audio window request must precede playback restart, even with a fast sink.
awk '/Set property: force-window=yes -> 1/ { requested=1 }
     /playback restart complete/ { exit !requested }' "$log"
win=$(timeout 8s xdotool search --sync --onlyvisible --pid "$pid" |head -1)
xdotool windowfocus "$win" windowsize "$win" 1100 680 key space
wait_for 'pause -> 1' 1
sleep .5
# Button on the audio card, independent of video playback controls.
xdotool mousemove --window "$win" 786 294
sleep .25
xdotool click 1
wait_for 'video=playing' 1
xdotool key Prior
wait_for 'audio=playing, video=eof' 2
xdotool key space
sleep .4
xdotool key ctrl+Home
wait_for 'drag-and-drop=append' 1
xdotool key Escape q
wait "$pid"
pid=
echo 'Audio card → video → audio → locate current passed'
