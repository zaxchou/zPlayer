#!/usr/bin/env bash
# Run on an isolated X11 desktop >= 1440x960 with xfwm4 and 100% scaling.
# Drag the native bottom-right frame. windowsize alone bypasses WM constraints.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
pid=
cleanup() {
    if [[ -n $pid ]] && kill -0 "$pid" 2>/dev/null; then kill "$pid"; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
export XDG_CONFIG_HOME=$tmp LIBGL_ALWAYS_SOFTWARE=1
mkdir -p "$tmp/zPlayer"
prefs="$tmp/zPlayer/settings.ini"
printf 'theme=light\nlanguage=zh-CN\nfont_size=115\nresume=false\nauto_update=false\n' >"$prefs"
start() {
    "$bin" --software "$@" &
    pid=$!
    win=$(timeout 15 xdotool search --sync --onlyvisible --pid "$pid" | head -1)
    xdotool windowactivate --sync "$win" windowmove "$win" 90 100
    sleep .6
}
stop() {
    xdotool key q
    wait "$pid"
    pid=
}
click() {
    xdotool mousemove --window "$win" "$1" "$2" click 1
    sleep .4
}
drag() {
    local x y w h i
    read -r x y w h < <(xwininfo -id "$win" | awk '/Absolute upper-left X/{x=$4}/Absolute upper-left Y/{y=$4}/Width:/{w=$2}/Height:/{print x,y,w,$2;exit}')
    xdotool mousemove "$((x+w+2))" "$((y+h+2))" mousedown 1
    sleep .2
    for i in {1..12}; do
        xdotool mousemove "$((x+w+2+($1-w)*i/12))" "$((y+h+2+($2-h)*i/12))"
        sleep .05
    done
    xdotool mouseup 1 mousemove 15 50
    sleep .55
    xdotool getwindowgeometry "$win" | grep -F "Geometry: ${1}x${2}"
}
start
xdotool getwindowgeometry "$win" | grep -F "Geometry: 800x440"
xdotool windowsize --sync "$win" 1100 680
sleep .4
click 546 34
click 834 105
click 978 34
grep -qx full_view=true "$prefs"
drag 460 806
# The same mouse editor is now a single column. Disable single-click.
click 308 180
click 110 175
grep '^mouse=0,2,1,3,4,5,6,0,2$' "$prefs"
drag 1150 556
grep -qx full_view=true "$prefs"
# The full sidebar reappears. Switch back without closing the editor.
click 1020 34
if grep -qx full_view=true "$prefs"; then exit 1; fi
# Resize each axis separately. A short page scrolls instead of forcing
# the window back to its original height.
drag 1150 330
drag 905 330
xdotool key Escape F4
sleep .4
xdotool mousemove --window "$win" 420 200 click --repeat 6 5
sleep .5
click 406 248
grep -qx clear_playlist=false "$prefs"
stop
ffmpeg -v error -f lavfi -i color=white:s=640x360:r=10 -t 40 -c:v libx264 -preset ultrafast "$tmp/white.mp4"
# A file association may launch the player before it has ever shown Home.
saved_config=$XDG_CONFIG_HOME
export XDG_CONFIG_HOME="$tmp/direct"
mkdir -p "$XDG_CONFIG_HOME/zPlayer"
cp "$prefs" "$XDG_CONFIG_HOME/zPlayer/settings.ini"
start "$tmp/white.mp4"
xdotool key ctrl+w
sleep .8
xdotool getwindowgeometry "$win" | grep -F "Geometry: 800x440"
stop
export XDG_CONFIG_HOME=$saved_config
# Give the native file picker a deterministic answer.
printf '#!/bin/sh\necho "$XDG_CONFIG_HOME/white.mp4"\n' > "$tmp/zenity"
chmod +x "$tmp/zenity"
export PATH="$tmp:$PATH"
start
xdotool getwindowgeometry "$win" | grep -F "Geometry: 905x330"
xdotool key ctrl+o
sleep 1.5
eval "$(xdotool getwindowgeometry --shell "$win")"
(( 9*WIDTH-16*HEIGHT < 20 && 16*HEIGHT-9*WIDTH < 20 ))
xdotool key space
for dims in '460 806' '1016 319' '760 515'; do
    read -r w h <<<"$dims"
    drag "$w" "$h"
    sleep 1.8
    # Read the brightest span of the paused frame and exclude letterboxing.
    import -window "$win" -depth 8 "$tmp/frame.png"
    read -r a b < <(convert "$tmp/frame.png" -threshold 85% -trim -format '%w %h\n' info:)
    printf 'Video %sx%s\n' "$a" "$b"
    (( a > 0 && b > 0 && 9*a-16*b < 40 && 16*b-9*a < 40 ))
    (( a >= w-2 || b >= h-2 ))
done
xdotool key ctrl+w
sleep .8
xdotool getwindowgeometry "$win" | grep -F "Geometry: 905x330"
stop
