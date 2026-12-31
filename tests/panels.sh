#!/bin/bash
# Exercise painted controls in a real mpv window. Verify settings on disk so
# a misplaced button cannot pass just by producing an overlay.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
export XDG_CONFIG_HOME="$tmp"
mkdir -p "$tmp/zPlayer"
prefs="$tmp/zPlayer/settings.ini"
printf 'theme=light\nresume=false\nauto_update=false\n' > "$prefs"
"$bin" &
pid=$!
cleanup() {
    if kill -0 "$pid" 2>/dev/null; then kill "$pid" || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
win=$(timeout 12s xdotool search --sync --onlyvisible --pid "$pid" | head -1)
xdotool windowfocus "$win" windowsize "$win" 1100 680
sleep .6
click() {
    xdotool mousemove --window "$win" "$1" "$2"
    sleep .12
    xdotool click 1
    sleep .18
}
expect() {
    for _ in {1..35}; do
        if grep -qxF "$1" "$prefs"; then return; fi
        sleep .08
    done
    echo "Expected $1 after click"
    cat "$prefs"
    exit 1
}
# Queue an immediate keyboard change, then reverse through the same row.
xdotool key F4 Tab Tab Tab Return
expect language=en
xdotool key shift+Tab space
expect language=zh-TW
xdotool key shift+Tab Return Escape
expect language=zh-CN
sleep .2
click 1025 34
expect theme=dark
click 757 593
expect resume=true
click 94 598
click 970 169
expect language=en
click 867 316
expect jump=10
# Active navigation items dismiss the current page. Verify the home row
# can now be used, including after closing a different page.
click 94 598
click 1031 593
expect keyboard_toolbar=true
click 90 544
click 90 544
click 1031 593
expect keyboard_toolbar=false
click 90 154
click 90 154
click 757 593
expect resume=false
# Reflow the same controls into a single column without restarting.
xdotool windowsize "$win" 660 760
sleep .45
click 590 625
expect resume=true
click 590 677
expect keyboard_toolbar=true
xdotool windowsize "$win" 1100 680
sleep .45
click 757 593
expect resume=false
xdotool key q
wait "$pid"
