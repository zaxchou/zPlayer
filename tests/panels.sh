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
# Open the picker before first paint, preview without persisting, commit,
# and cancel without leaking arrows or wheel events to playback.
xdotool key F4 Tab Return Down Down Down Return
expect language=ja
xdotool key Return Up Escape
expect language=ja
xdotool key Return shift+Tab space
expect language=en
xdotool key Return Up Return
expect language=zh-TW
xdotool key Return Up Return Escape
expect language=zh-CN
sleep .2
click 1025 34
expect theme=dark
click 757 593
expect resume=true
click 94 598
click 970 163
# Dismiss on an outside click without toggling the theme underneath.
click 1025 34
expect theme=dark
click 970 163
click 655 294
expect language=en
click 990 284
expect font_size=large
click 671 345
expect density=compact
# Switching density moves the controls immediately.
click 927 286
expect density=comfortable
click 805 284
expect font_size=normal
click 867 406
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
