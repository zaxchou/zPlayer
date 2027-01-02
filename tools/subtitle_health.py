"""One public canary per endpoint per sample. No credentials, private titles or playlists."""
import argparse
import csv
from pathlib import Path
import subprocess
import time

PROVIDERS = ("Shooter", "Cinemeta", "TVmaze", "OpenSubtitles-v3", "TheSubtitleDB", "Commons", "Anime-Kitsu", "RosettaSubs")
HEADER = ["unix_seconds", "provider", "state", "items_or_cues", "elapsed_ms"]


def sample():
    start = int(time.time())
    rows = {}
    try:
        p = subprocess.run(
            ["cargo", "test", "--locked", "public_source_health", "--", "--ignored", "--nocapture"],
            cwd=Path(__file__).resolve().parents[1], encoding="utf-8", errors="replace",
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=240,
        )
        for line in p.stdout.splitlines():
            if line.startswith("PROBE,"):
                values = line.split(",")[1:]
                if len(values) == 5 and values[1] in PROVIDERS:
                    rows[values[1]] = values
        if p.returncode:
            print("Test runner failed. Check cargo and the local environment.")
    except (OSError, subprocess.TimeoutExpired) as e:
        print("Test runner unavailable", type(e).__name__)
    # Distinguish loss of monitoring from a provider returning an error.
    return [rows.get(name, [start, name, "no_measurement", "", ""]) for name in PROVIDERS]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv", type=Path)
    parser.add_argument("--samples", type=int, default=1)
    parser.add_argument("--hours", type=int, default=24)
    args = parser.parse_args()
    if min(args.samples, args.hours) < 1:
        parser.error("Sample count and interval in hours must be positive")
    if args.csv.exists() and args.csv.stat().st_size:
        with args.csv.open(encoding="utf-8-sig", newline="") as f:
            if next(csv.reader(f), []) != HEADER:
                parser.error("Output file has a different schema")
    for index in range(args.samples):
        if index:
            time.sleep(args.hours * 3600)
        rows = sample()
        with args.csv.open("a", encoding="utf-8", newline="") as out:
            writer = csv.writer(out)
            if not out.tell():
                writer.writerow(HEADER)
            writer.writerows(rows)
        print("  ".join(str(r[1]) + "=" + r[2] for r in rows), flush=True)
        if all(row[2] == "no_measurement" for row in rows):
            raise SystemExit(1)


if __name__ == "__main__":
    main()
