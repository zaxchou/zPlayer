#!/bin/sh
# Deterministic moving pattern with a silent AAC track. Run outside the source tree.
set -eu
dir=${1:?pass an output directory}
mkdir -p "$dir"
make_clip() {
    name=$1; size=$2; rate=$3
    shift 3
    test ! -e "$dir/$name.mp4" || return 0
    ffmpeg -v error -f lavfi -i "testsrc2=size=$size:rate=$rate" -f lavfi -i anullsrc=r=48000 \
        -t "${CLIP_SECONDS:-6}" "$@" -c:a aac -movflags +faststart "$dir/$name.part.mp4"
    mv "$dir/$name.part.mp4" "$dir/$name.mp4"
    ffprobe -v error -select_streams v:0 -show_entries stream=codec_name,width,height,pix_fmt,nb_frames,bit_rate -of csv "$dir/$name.mp4"
}
for res in 1920x1080 3840x2160 7680x4320; do
    make_clip "avc-$res" "$res" 30 -c:v libx264 -threads 4 -preset ultrafast -crf 23 -pix_fmt yuv420p
done
for res in 3840x2160 7680x4320; do
    make_clip "hevc-$res" "$res" 24 -c:v libx265 -preset ultrafast -crf 26 -pix_fmt yuv420p10le -tag:v hvc1 -x265-params pools=4:frame-threads=2:log-level=error
done
