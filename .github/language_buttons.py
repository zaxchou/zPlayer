"""Run python3 .github/language_buttons.py to refresh the README language bars."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BUTTONS = ROOT / "docs/brand/languages"
# Keep the same width in both states so the rows stay aligned across pages.
LANGUAGES = [
    ("zh-CN", "简体中文", 85),
    ("zh-TW", "繁體中文", 85),
    ("en", "English", 74),
    ("es", "Español", 80),
    ("de", "Deutsch", 82),
    ("ja", "日本語", 69),
    ("ko", "한국어", 69),
    ("fr", "Français", 83),
    ("ru", "Русский", 86),
    ("tr", "Türkçe", 73),
    ("pt-BR", "Português (Brasil)", 144),
    ("uk", "Українська", 104),
    ("ar", "العربية", 62),
]
START = "<!-- languages:start -->"
END = "<!-- languages:end -->"


def button(code, label, width, active, dark):
    if active:
        text, line, dots = ("#bde4ff", "#58aeff", "#68beff") if dark else ("#00549d", "#409aeb", "#0075cf")
        fill = "#102d47" if dark else "#e8f4ff"
        surface = f'<rect x=".5" y=".5" width="{width-1}" height="31" rx="7" fill="{fill}" stroke="{line}"/>'
        underline = f'<rect x="{width/2-8:g}" y="27.5" width="16" height="3" rx="1.5" fill="{dots}"/>'
    else:
        text, line, dots = ("#c9d5e3", "#324153", "#91a0b5") if dark else ("#394b60", "#e3eaf1", "#8999ab")
        surface = ""
        underline = f'<path d="M6 30.5H{width-6}" stroke="{line}"/>'
    direction = "rtl" if code == "ar" else "ltr"
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="32" viewBox="0 0 {width} 32" lang="{code}">
  <title>{label}</title>
  {surface}{underline}
  <g fill="{dots}">
    <circle cx="11" cy="11" r="1.75" opacity="{'1' if active else '.24'}"/>
    <circle cx="11" cy="16" r="1.75" opacity="{'1' if active else '.5'}"/>
    <circle cx="11" cy="21" r="1.75"/>
  </g>
  <text x="{width/2+5:g}" y="20" direction="{direction}" text-anchor="middle" font-family="Segoe UI,system-ui,sans-serif" font-size="13" font-weight="{700 if active else 400}" fill="{text}">{label}</text>
</svg>
'''


def readme(code):
    return ROOT / ("README.md" if code == "zh-CN" else f"docs/README.{code}.md")


def bar(current):
    page = readme(current)
    images = BUTTONS.relative_to(page.parent).as_posix()
    lines = [START, '<p align="center" dir="ltr">']
    for i, (code, label, width) in enumerate(LANGUAGES):
        if i == 7:
            lines.append("  <br>")
        base = f"{images}/{code}" + ("-active" if code == current else "")
        picture = (f'<picture><source media="(prefers-color-scheme: dark)" srcset="{base}-dark.svg">'
                   f'<img src="{base}-light.svg" alt="{label}" width="{width}" height="32"></picture>')
        if current != code:
            href = "../README.md" if code == "zh-CN" else readme(code).relative_to(page.parent).as_posix()
            picture = f'<a href="{href}">{picture}</a>'
        lines.append("  " + picture)
    return "\n".join([*lines, "</p>", END])


def generate(check=False):
    if not check:
        BUTTONS.mkdir(exist_ok=True)
    for code, label, width in LANGUAGES:
        for active in (False, True):
            for dark in (False, True):
                name = code + ("-active" if active else "") + ("-dark" if dark else "-light")
                path = BUTTONS / (name + ".svg")
                svg = button(code, label, width, active, dark)
                if check:
                    if path.read_text(encoding="utf-8") != svg:
                        raise SystemExit(f"Stale language button: {path.name}")
                else:
                    path.write_text(svg, encoding="utf-8")
        page = readme(code)
        original = page.read_text(encoding="utf-8")
        content, count = re.subn(START + ".*?" + END, bar(code), original, flags=re.S)
        if count != 1 or (check and original != content):
            raise SystemExit(f"Check language bar in {page.name}")
        if not check:
            page.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    generate()
