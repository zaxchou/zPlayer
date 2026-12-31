"""Exercise the release order guard with missing and malformed history."""
from pathlib import Path
import runpy

guard = runpy.run_path(str(Path(__file__).with_name("check-roadmap.py")))
order, check = guard["ORDER"], guard["check"]
records = [
    f"### {version}\n\n" + "".join(f"{i}. **Round** verified\n" for i in range(1, 4))
    for version in order[1:]
]


def reject(previous, text):
    try:
        check(order[-1], previous, text)
    except ValueError:
        return
    raise AssertionError(f"Accepted incomplete records for {previous}")


roadmap = "\n" + "\n".join(records)
previous = "v" + order[-2]
for i, version in enumerate(order[1:]):
    check(version, "v" + order[i], roadmap)
reject("v" + order[-3], roadmap)
reject(previous, roadmap.replace(records[2], records[2] * 2))
reject(previous, roadmap.replace(records[5] + "\n" + records[6], records[6] + "\n" + records[5]))
for record in records:
    reject(previous, roadmap.replace(record, ""))
    for i in range(1, 4):
        reject(previous, roadmap.replace(record, record.replace(f"{i}. **", "4. **")))
print("Checked release history, omissions, duplicates, round numbers and order")
