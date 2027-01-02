"""Score saved output of the two frozen title-search tests, without network access."""
import argparse
import csv
from pathlib import Path
import re
from collections import Counter


def normalize(title):
    return "".join(c.casefold() for c in title if c.isalnum())


def grade(test_set, log):
    truth = Path(__file__).resolve().parents[1] / 'tests' / 'subtitles' / (test_set + '.tsv')
    rows = {}
    for line in log.read_text(encoding='utf-8').splitlines():
        if 'Q|' not in line:
            continue
        raw, *values = line.partition('Q|')[2].split('|')
        if raw in rows:
            raise ValueError(f"Duplicate result for {raw!r}")
        rows[raw] = values
    for case in truth.read_text(encoding='utf-8').splitlines():
        category, raw, length, expected, year_episode = case.split('\t')
        query, minutes, count, first, actual, end = rows[raw]
        if length != minutes:
            raise ValueError(f"Duration changed for {raw!r}")
        year, *episode = year_episode.split()
        title, sep, _ = actual.partition(f" ({year})")
        title = re.split(r'  +', title)[-1]
        passed = bool(sep and normalize(title) == normalize(expected) and
                      (not episode or episode[0] in actual.split()))
        yield [test_set, category, raw, expected, year_episode, length, query, count,
               first, actual, end, int(passed)]


HEADER = ['set', 'category', 'input', 'expected', 'year_episode', 'minutes',
          'query', 'candidates', 'first', 'loaded', 'last_start_sec', 'strict_match']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--cohort", choices=['heldout', 'validation', 'both'], default='both')
    args = parser.parse_args()
    cohorts = ['heldout', 'validation'] if args.cohort == 'both' else [args.cohort]
    rows = [r for cohort in cohorts for r in grade(cohort, args.log)]
    with args.output.open('w', encoding='utf-8-sig', newline='') as out:
        writer = csv.writer(out)
        writer.writerow(HEADER)
        for row in rows:
            writer.writerow(["'" + s if isinstance(s, str) and s.startswith(('=', '+', '-', '@'))
                             else s for s in row])
    print(Counter((r[0], r[1], r[-1]) for r in rows))


if __name__ == "__main__":
    main()
