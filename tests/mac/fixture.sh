#!/bin/sh
# A tiny silent H.264/AAC clip for smoke tests on both macOS runner types.
set -eu
cd "$(dirname "$0")"
ffmpeg -nostdin -loglevel error -f lavfi -i 'color=c=0x233344:s=640x360:r=24' -f lavfi -i anullsrc=r=48000 \
  -t 8 -c:v libx264 -preset fast -g 24 -pix_fmt yuv420p -c:a aac -movflags +faststart sample.mp4
printf '1\n00:00:00,000 --> 00:00:07,900\n中文字幕\n' > sample.zh.srt
