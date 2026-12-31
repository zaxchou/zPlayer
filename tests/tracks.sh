#!/bin/bash
# Exercise the real mpv cycle, including the disabled subtitle position.
set -euo pipefail
tmp=$(mktemp -d)
pid=
finish() {
  if [[ -n $pid ]]; then kill "$pid" 2>/dev/null || true; fi
  if [[ -f $ZPLAYER_LOG ]]; then grep -E 'command: cycle,|Set property: (aid|file-local-options)' "$ZPLAYER_LOG" |tail -15 || true; fi
  rm -rf "$tmp"
}
trap finish EXIT
export XDG_CONFIG_HOME="$tmp/conf" ALSA_CONFIG_PATH="$tmp/alsa.conf" ZPLAYER_LOG="$tmp/mpv.log"
mkdir -p "$XDG_CONFIG_HOME/zPlayer"
printf 'pcm.!default { type null }\n' > "$ALSA_CONFIG_PATH"
printf 'language=en\nresume=false\nauto_update=false\n' > "$XDG_CONFIG_HOME/zPlayer/settings.ini"
printf '1\n00:00:00,000 --> 00:00:29,000\nTest\n' > "$tmp/in.srt"
ffmpeg -loglevel error -f lavfi -i color=s=640x360:r=24 -f lavfi -i anullsrc=r=48000 \
  -i "$tmp/in.srt" -map 0:v -map 1:a -map 1:a -map 2:s -map 2:s -t 30 \
  -c:v libx264 -preset ultrafast -c:a aac -c:s srt \
  -metadata:s:s:0 language=chi -metadata:s:s:1 language=eng \
  -metadata:s:a:0 language=eng -metadata:s:a:1 language=fra "$tmp/multi.mkv"
cp "$tmp/multi.mkv" "$tmp/second.mkv"
"${1:-target/release/zplayer}" "$tmp/multi.mkv" "$tmp/second.mkv" &
pid=$!
win=$(timeout 10s xdotool search --sync --onlyvisible --pid "$pid" |head -1)
xdotool windowfocus "$win"
sleep .5
xdotool key --delay 230 space v v j j v j shift+j a shift+a
xdotool key --delay 220 ctrl+j v v ctrl+b ctrl+b ctrl+shift+Left ctrl+shift+Right ctrl+shift+Right ctrl+0 ctrl+j
# Leave both a backdrop and a second subtitle active. Both must start
# disabled on the next file so the first keystrokes turn them back on.
xdotool key --delay 210 ctrl+b ctrl+j Next
for _ in {1..90}; do
    if grep -qF "Playing: $tmp/second.mkv" "$ZPLAYER_LOG"; then break; fi
    sleep .1
done
grep -qF "Playing: $tmp/second.mkv" "$ZPLAYER_LOG"
sleep .65
xdotool key --delay 210 ctrl+b ctrl+j
sleep .4
xdotool key q
wait "$pid"
pid=
# V twice must hide and restore. J twice reaches sid=no, V reselects a track.
test "$(grep -c 'command: cycle,.*name="sub-visibility"' "$ZPLAYER_LOG")" = 4
if grep -Eq 'mpv v?0\.3[5-7]\.' "$ZPLAYER_LOG"; then
  ! grep -q 'Set property: file-local-options/secondary-sub-delay=' "$ZPLAYER_LOG" || exit 1
else
  for delay in -0.1 0.1 0; do
    grep -Fq "Set property: file-local-options/secondary-sub-delay=$delay -> 1" "$ZPLAYER_LOG"
  done
fi
for option in secondary-sid=2 secondary-sid=no secondary-sub-visibility=no secondary-sub-visibility=yes sub-back-color=#99000000 sub-back-color=#00000000; do
  grep -Fq "Set property: file-local-options/$option -> 1" "$ZPLAYER_LOG"
done
test "$(grep -c 'command: cycle,.*name="sid"' "$ZPLAYER_LOG")" = 5
grep -q 'Set property: sub-visibility=yes -> 1' "$ZPLAYER_LOG"
grep -q 'command: cycle,.*name="aid"' "$ZPLAYER_LOG"
test "$(grep -c 'Set property: aid -> 1' "$ZPLAYER_LOG")" = 2
grep -q 'command: cycle,.*name="aid".*-1' "$ZPLAYER_LOG"
grep -q 'command: cycle,.*name="sid".*-1' "$ZPLAYER_LOG"
sed -n '/Playing: .*second.mkv/,$p' "$ZPLAYER_LOG" > "$tmp/next.log"
grep -Fq 'Set property: file-local-options/secondary-sid=2 -> 1' "$tmp/next.log"
grep -Fq 'Set property: file-local-options/sub-back-color=#99000000 -> 1' "$tmp/next.log"
echo 'Subtitle visibility, dual tracks and per-file style reset passed'
