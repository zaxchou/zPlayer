#!/usr/bin/env bash
# Run on an isolated X11 desktop with a window manager at 100% scaling.
set -euo pipefail
tmp=$(mktemp -d)
pid=
finish(){
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap finish EXIT
export XDG_CONFIG_HOME="$tmp" LIBGL_ALWAYS_SOFTWARE=1
mkdir -p "$tmp/zPlayer"
ffmpeg -v error -f lavfi -i color=s=640x360:r=10 -t 15 -c:v libx264 -preset ultrafast "$tmp/source.mp4"
for i in {01..18};do
    clip="$tmp/Episode $i.mp4"
    ln "$tmp/source.mp4" "$clip"
    echo "$clip"
done >"$tmp/zPlayer/playlist.txt"
printf 'language=zh-CN\nclear_playlist=false\nauto_update=false\n' >"$tmp/zPlayer/settings.ini"
"${1:-target/release/zplayer}" --software & pid=$!
win=$(timeout 12 xdotool search --sync --onlyvisible --pid "$pid" | head -1)
xdotool windowactivate --sync "$win" windowmove "$win" 90 100 windowsize "$win" 680 300
sleep .9
# The shortest layout shows a single row. Drag the thumb to the end.
xdotool mousemove --window "$win" 648 149 mousedown 1
sleep .25
xdotool mousemove --window "$win" 648 189
sleep .25
xdotool mouseup 1
sleep .35
xdotool getwindowname "$win" |grep -x zPlayer
xdotool mousemove --window "$win" 128 162 click 1
sleep 1
xdotool getwindowname "$win" |grep -F 'Episode 18.mp4'
xdotool key q
wait "$pid"
pid=
