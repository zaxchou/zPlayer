"""Protect the stable 1.0.1–1.1.0 series against missing rounds or releases."""
from pathlib import Path
import re
import sys

ORDER = ["1.0.0", *(f"1.0.{i}" for i in range(1, 10)), "1.1.0"]


def check(version, previous, roadmap):
    if version not in ORDER[1:]:
        return
    expected = "v" + ORDER[ORDER.index(version) - 1]
    if previous != expected:
        raise ValueError(f"Expected latest stable {expected}, found {previous}")
    section = roadmap.partition(f"\n### {version}\n")[2].partition("\n##")[0]
    if re.findall(r"^(\d+)\. \*\*[^*]+\*\*\s*\S.+$", section, re.M) != ["1", "2", "3"]:
        raise ValueError(f"Missing or unordered review rounds for {version}")


if __name__ == "__main__":
    check(sys.argv[1], sys.argv[2], Path("docs/roadmap.md").read_text(encoding="utf-8"))
