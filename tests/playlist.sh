#!/bin/bash
# Drive the actual player on Xvfb. Only the native file chooser is stubbed.
set -euo pipefail
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
export XDG_CONFIG_HOME="$tmp/config" PATH="$tmp:$PATH" QUEUE="$tmp"
mkdir -p "$XDG_CONFIG_HOME/zPlayer"
printf 'resume=false\n' > "$XDG_CONFIG_HOME/zPlayer/settings.ini"
pid=
cleanup() {
    if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
cat > "$tmp/zenity" <<'PICK'
#!/bin/sh
case "$*" in
    *--save*) echo "$QUEUE/播放列表.m3u8";;
    *) printf '%s\n' "$QUEUE/B 2.mp4" "$QUEUE/C 中文.mp4";;
esac
PICK
chmod +x "$tmp/zenity"
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -t 2 -c:v libx264 -preset ultrafast "$tmp/A.mp4"
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -t 30 -c:v libx264 -preset ultrafast "$tmp/B 2.mp4"
cp "$tmp/B 2.mp4" "$tmp/C 中文.mp4"
wait_for() {
    for _ in {1..120}; do
        if grep -qF "$1" "${2:-$log}" 2>/dev/null; then return; fi
        kill -0 "$pid" || break
        sleep 0.1
    done
    echo "Timed out waiting for $1"
    grep -E 'Playing:|Run command:|error|failed' "$log" | cut -c1-150 | tail -20
    exit 1
}
start() {
    log="$tmp/$1.log"
    shift
    ZPLAYER_LOG="$log" "$bin" "$@" &
    pid=$!
    wait_for 'playback restart complete'
    win=$(timeout 8s xdotool search --sync --onlyvisible --name 'zPlayer' | head -1)
    xdotool windowfocus "$win"
}
stop() {
    xdotool key q
    wait "$pid"
    pid=
}

start first "$tmp/A.mp4" "$tmp/B 2.mp4"
wait_for "Playing: $tmp/B 2.mp4"
sleep 0.3
xdotool key space l
wait_for 'drag-and-drop=append'
xdotool key ctrl+l
wait_for 'C 中文.mp4'
xdotool key ctrl+shift+s
list="$tmp/播放列表.m3u8"
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/A.mp4" "$tmp/B 2.mp4" "$tmp/B 2.mp4" "$tmp/C 中文.mp4" | diff - "$list"
# Move the final item up and remove the duplicate without touching playback.
eval "$(xdotool getwindowgeometry --shell "$win")"
# Native DPI under Xvfb, bounded by the minimum control footprint.
scale=1000
if (( scale > WIDTH * 1000 / 660 )); then scale=$(( WIDTH * 1000 / 660 )); fi
if (( scale > HEIGHT * 1000 / 360 )); then scale=$(( HEIGHT * 1000 / 360 )); fi
# The floating list is pinned 20 logical pixels from the top right.
pitch=$(( (HEIGHT * 1000 / scale - 152) / 4 ))
if (( pitch < 52 )); then pitch=52; elif (( pitch > 56 )); then pitch=56; fi
row=$(( (20 + 66 + 3 * pitch + (pitch - 4) / 2) * scale / 1000 ))
click() {
    xdotool mousemove --window "$win" "$((WIDTH - $1 * scale / 1000))" "$row"
    sleep 0.15
    xdotool click 1
}
click 137
wait_for 'Run command: playlist-move'
click 59
wait_for 'Run command: playlist-remove'
mv "$list" "$list.old"
xdotool key ctrl+shift+s
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/A.mp4" "$tmp/B 2.mp4" "$tmp/C 中文.mp4" | diff - "$list"
xdotool key Escape
wait_for 'drag-and-drop=replace'
# Closing a paused decoder leaves the selected file in the live queue.
xdotool key ctrl+w
wait_for 'Run command: stop'
sleep .5
test "$(grep -Fc "Playing: $tmp/B 2.mp4" "$log")" -eq 1
xdotool key space
wait_for 'Run command: playlist-play-index'
for _ in {1..80}; do
    if [[ $(grep -Fc "Playing: $tmp/B 2.mp4" "$log") == 2 ]]; then break; fi
    sleep .1
done
test "$(grep -Fc "Playing: $tmp/B 2.mp4" "$log")" -eq 2
stop
start second "$list"
xdotool key Next
wait_for "Playing: $tmp/B 2.mp4"
xdotool key Prior
wait_for 'Run command: playlist-prev'
stop

# Startup only submits the first two paths before releasing the decoder.
# The remaining arguments must be appended exactly once and in order.
start many "$tmp/B 2.mp4" "$tmp/C 中文.mp4" "$tmp/A.mp4" "$tmp/B 2.mp4"
mv "$list" "$list.before-many"
xdotool key ctrl+shift+s
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/B 2.mp4" "$tmp/C 中文.mp4" "$tmp/A.mp4" "$tmp/B 2.mp4" | diff - "$list"
stop

# List persistence is opt-in and independent of manual exports and resume.
session="$XDG_CONFIG_HOME/zPlayer/playlist.txt"
test ! -e "$session"
printf 'resume=false\nclear_playlist=false\n' > "$XDG_CONFIG_HOME/zPlayer/settings.ini"
ffmpeg -loglevel error -f lavfi -i anullsrc=r=44100 -t 8 "$tmp/Music 1.flac"
start mixed "$tmp/B 2.mp4" "$tmp/Music 1.flac" "$tmp/C 中文.mp4"
stop
printf '%s\n' "$tmp/B 2.mp4" "$tmp/Music 1.flac" "$tmp/C 中文.mp4" | diff - "$session"
mv "$tmp/C 中文.mp4" "$tmp/missing.mp4"
log="$tmp/restore.log"
ZPLAYER_LOG="$log" "$bin" &
pid=$!
wait_for 'drag-and-drop=append'
win=$(timeout 8s xdotool search --sync --onlyvisible --name 'zPlayer' | head -1)
xdotool windowfocus "$win"
sleep .4
if grep -q 'Playing:' "$log"; then echo 'Unexpected autoplay'; exit 1; fi
mv "$list" "$list.before-restore"
xdotool key ctrl+shift+s
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/B 2.mp4" "$tmp/Music 1.flac" | diff - "$list"
xdotool key space
wait_for "Playing: $tmp/B 2.mp4"
wait_for 'playback restart complete'
xdotool key Next
wait_for "Playing: $tmp/Music 1.flac"
stop
# Select a real video for persistence. CI hosts can lack audio devices and
# consequently unload an audio-only file immediately after opening it.
start select "$tmp/B 2.mp4" "$tmp/missing.mp4"
xdotool key Next
wait_for "Playing: $tmp/missing.mp4"
stop
# Reopening twice without playing must retain the last active item. No autoplay.
printf '%s\n' "$tmp/B 2.mp4" '#zPlayer-current' "$tmp/missing.mp4" | diff - "$session"
for round in idle idle_again button continue; do
    log="$tmp/$round.log"
    ZPLAYER_LOG="$log" "$bin" &
    pid=$!
    wait_for 'drag-and-drop=append'
    win=$(timeout 8s xdotool search --sync --onlyvisible --name 'zPlayer' | head -1)
    xdotool windowfocus "$win"
    sleep .3
    if grep -q 'Playing:' "$log"; then echo 'Unexpected autoplay'; exit 1; fi
    if [[ "$round" == button ]]; then
        # At 1100x680 the logical scale is 1 and the restored list has 7 rows.
        xdotool windowsize --sync "$win" 1100 680
        sleep .3
        xdotool mousemove --window "$win" 110 562 click 1
        wait_for "Playing: $tmp/missing.mp4"
        wait_for 'playback restart complete'
    elif [[ "$round" == continue ]]; then
        xdotool key space
        wait_for "Playing: $tmp/missing.mp4"
    fi
    stop
    printf '%s\n' "$tmp/B 2.mp4" '#zPlayer-current' "$tmp/missing.mp4" | diff - "$session"
done
start explicit "$tmp/A.mp4"
stop
printf '%s\n' "$tmp/A.mp4" | diff - "$session"

# Play next moves an item from either side of the active file without a reload.
mv "$tmp/missing.mp4" "$tmp/C 中文.mp4"
start enqueue "$tmp/B 2.mp4" "$tmp/A.mp4" "$tmp/C 中文.mp4"
xdotool windowsize --sync "$win" 1100 680 key space l
wait_for 'drag-and-drop=append'
sleep .4
scale=1000
WIDTH=1100
row=224
click 208
wait_for 'Run command: playlist-move'
mv "$list" "$list.before-first-move"
xdotool key ctrl+shift+s
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/B 2.mp4" "$tmp/C 中文.mp4" "$tmp/A.mp4" | diff - "$list"
test "$(grep -c 'playback restart complete' "$log")" = 1
xdotool key Next
wait_for "Playing: $tmp/C 中文.mp4"
sleep .4
row=112
click 208
mv "$list" "$list.before-second-move"
xdotool key ctrl+shift+s
wait_for '#EXTM3U' "$list"
printf '%s\n' '#EXTM3U' "$tmp/C 中文.mp4" "$tmp/B 2.mp4" "$tmp/A.mp4" | diff - "$list"
stop

# A direct open stays a single item until the user requests the following files.
dir="$tmp/Season 1"
mkdir -p "$dir/nested"
for file in 'Episode 1.mp4' 'Episode 2.mp4' 'Episode 10.mp4' 'nested/11.mp4' '.preview.mp4'; do
    cp "$tmp/B 2.mp4" "$dir/$file"
done
cp "$tmp/Music 1.flac" "$dir/Episode 12.flac"
ln -s "$tmp/A.mp4" "$dir/short.mp4"
touch "$dir/Episode 7.srt" "$dir/cover.jpg" "$dir/list.m3u"
start siblings "$dir/Episode 2.mp4"
sleep .2
xdotool key space ctrl+shift+l
wait_for 'drag-and-drop=append'
stop
printf '%s\n' "$dir/Episode 2.mp4" "$dir/Episode 10.mp4" "$dir/Episode 12.flac" | diff - "$session"
start directory --folder "$dir"
# mpv may omit the first "Playing" banner when opening before the second
# append. start already required a playback restart. Check the actual request.
wait_for "url=\"$dir/Episode 1.mp4\", flags=\"replace\""
xdotool key Next
wait_for "Playing: $dir/Episode 2.mp4"
stop
printf '%s\n' "$dir/Episode 1.mp4" '#zPlayer-current' "$dir/Episode 2.mp4" "$dir/Episode 10.mp4" "$dir/Episode 12.flac" | diff - "$session"
