#!/bin/bash
# Exercise painted controls in a real mpv window. Verify settings on disk so
# a misplaced button cannot pass just by producing an overlay.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
export XDG_CONFIG_HOME="$tmp"
mkdir -p "$tmp/zPlayer"
# Capture exact destinations without launching a real browser in CI.
export PATH="$tmp:$PATH"
cat >"$tmp/xdg-open" <<'OPEN'
#!/bin/sh
printf '%s\n' "$1" >> "$XDG_CONFIG_HOME/links"
OPEN
chmod +x "$tmp/xdg-open"
prefs="$tmp/zPlayer/settings.ini"
printf 'theme=light\nresume=false\nauto_update=false\n' > "$prefs"
echo 1.4.3 > "$tmp/zPlayer/seen-version"
"$bin" &
pid=$!
cleanup() {
    if kill -0 "$pid" 2>/dev/null; then kill "$pid" || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
win=$(timeout 12s xdotool search --sync --onlyvisible --pid "$pid" | head -1)
xdotool windowfocus "$win" windowmove "$win" 0 0 windowsize "$win" 1100 680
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
# An upgrade leaves Home interactive. Switch out of the notes without
# dismissing anything, then use navigation to return to About.
click 960 657
click 676 34
click 786 34
xdotool key Tab Return
sleep .2
xdotool key Escape
sleep .2
click 720 260
click 720 363
click 720 466
click 930 570
# Use the narrow navigation while the shortcuts page is still open.
xdotool key F1
xdotool windowsize --sync "$win" 700 500
sleep .35
click 581 34
xdotool windowsize --sync "$win" 1100 680
sleep .35
click 720 466
printf '%s\n' 'https://github.com/zaxchou/zPlayer' 'https://github.com/zaxchou/zPlayer/releases' 'https://github.com/zaxchou/zPlayer/issues' 'https://github.com/zaxchou/zPlayer' 'https://github.com/zaxchou/zPlayer/issues' | diff - "$tmp/links"
click 315 34
# Open the picker before first paint, preview without persisting, commit,
# and cancel without leaking arrows or wheel events to playback.
xdotool key F4 Tab Return Down Down Down Down Return
expect language=ja
xdotool key Return Up Escape
expect language=ja
xdotool key Return shift+Tab space
expect language=en
xdotool key Return Up Return
expect language=zh-TW
xdotool key Return Up Return
expect language=zh-CN
xdotool key Return Up Return Escape
expect language=system
sleep .2
click 1056 34
expect theme=dark
click 665 593
expect resume=true
click 676 34
click 970 163
# Dismiss on an outside click without toggling the theme underneath.
click 1056 34
expect theme=dark
click 970 163
click 655 334
expect language=en
click 990 284
xdotool key Up Escape
expect font_size=small
xdotool key Return Down Down Down Down Down Down Down Down Down Down Return
expect font_size=large
click 675 345
expect density=compact
# Switching density moves the controls immediately.
click 950 263
expect density=comfortable
click 805 284
xdotool key Up Up Up Up Up Up Return
expect font_size=normal
click 867 406
expect jump=10
# Active navigation items dismiss the current page. Verify the home row
# can now be used, including after closing a different page.
click 676 34
click 1031 593
expect keyboard_toolbar=true
click 537 34
click 537 34
click 1031 593
expect keyboard_toolbar=false
click 413 34
click 413 34
click 665 593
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
click 665 593
expect resume=false
xdotool key q
wait "$pid"
