#!/bin/sh
set -eu
bin=${1:-target/release/zplayer}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
ffmpeg -loglevel error -f lavfi -i testsrc2=size=640x360:rate=24 -f lavfi -i anullsrc=r=48000 \
  -t 3 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -c:a aac -movflags +faststart "$tmp/测试 movie.mp4"
printf '1\n00:00:00,000 --> 00:00:02,900\n中文字幕\n' >"$tmp/测试 movie.zh.srt"
ffmpeg -loglevel error -i "$tmp/测试 movie.mp4" -i "$tmp/测试 movie.zh.srt" -map 0 -map 1 \
  -metadata:s:s:0 language=chi -c copy "$tmp/muxed.mkv"
probe() {
    output=$("$bin" --probe --headless "$@")
    echo "$output"
    echo "$output" | grep -q 'video=640x360 .*sid=1 audio=aac'
}
probe "$tmp/测试 movie.mp4" --speed 1.5
echo "$output" | grep -q 'speed=1.500000'
probe "$tmp/muxed.mkv"
mkdir "$tmp/Subtitles"
mv "$tmp/测试 movie.zh.srt" "$tmp/Subtitles/测试 movie.zh.srt"
probe "$tmp/测试 movie.mp4"
mv "$tmp/Subtitles/测试 movie.zh.srt" "$tmp/测试 movie2.zh.srt"
output=$("$bin" --probe --headless "$tmp/测试 movie.mp4")
echo "$output" | grep -q 'sid=no '
mv "$tmp/测试 movie2.zh.srt" "$tmp/other.srt"
probe "$tmp/测试 movie.mp4" --sub "$tmp/other.srt"
iconv -f UTF-8 -t GB18030 "$tmp/other.srt" > "$tmp/legacy.srt"
probe "$tmp/测试 movie.mp4" --sub "$tmp/legacy.srt" --sub-codepage GB18030
printf 'bad video' >"$tmp/broken.mp4"
if "$bin" --probe --headless "$tmp/broken.mp4"; then exit 1; fi
