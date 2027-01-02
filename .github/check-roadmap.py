"""Protect the stable 1.0.1–1.5.3 series against missing rounds or releases."""
from pathlib import Path
import re
import sys

ORDER = ["1.0.0", *(f"1.0.{i}" for i in range(1, 10)), "1.1.0",
         *(f"1.1.{i}" for i in range(1, 10)), "1.2.0",
         *(f"1.2.{i}" for i in range(1, 10)), "1.3.0", "1.4.0", "1.4.1", "1.4.2", "1.4.3", "1.4.4", "1.5.0", "1.5.1", "1.5.2", "1.5.3"]


def check(version, previous, roadmap):
    if version not in ORDER[1:]:
        return
    expected = "v" + ORDER[ORDER.index(version) - 1]
    if previous != expected:
        raise ValueError(f"Expected latest stable {expected}, found {previous}")
    required = ORDER[1:ORDER.index(version) + 1]
    headings = re.findall(r"^### (\d+\.\d+\.\d+)$", roadmap, re.M)
    if [v for v in headings if v in required] != required:
        raise ValueError("Missing, repeated or reordered release records")
    for item in required:
        section = roadmap.partition(f"\n### {item}\n")[2].partition("\n##")[0]
        rounds = re.findall(r"^(\d+)\. \*\*[^*\n]+\*\*[^\S\n]*\S.+$", section, re.M)
        if rounds != ["1", "2", "3"]:
            raise ValueError(f"Missing or unordered review rounds for {item}")


if __name__ == "__main__":
    check(sys.argv[1], sys.argv[2], Path("docs/roadmap.md").read_text(encoding="utf-8"))
