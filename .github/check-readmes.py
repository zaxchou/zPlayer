"""Catch stale relative links, including versioned benchmarks, before release."""
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit

from language_buttons import generate

generate(check=True)
root = Path(__file__).resolve().parents[1]
pages = [root / 'README.md', *root.glob('docs/README.*.md')]
missing = []
for page in pages:
    content = page.read_text(encoding='utf-8')
    hrefs = re.findall(r'\]\(([^ )]+)', content)
    hrefs.extend(re.findall(r'(?:href|src|srcset)="([^"]+)"', content))
    for href in hrefs:
        url = urlsplit(href)
        if url.scheme or url.netloc or not url.path:
            continue
        target = (page.parent / unquote(url.path)).resolve()
        if not target.is_relative_to(root) or not target.is_file():
            missing.append(f'{page.name} -> {href}')
if missing or len(pages) != 13:
    raise SystemExit(f'Found {len(pages)} READMEs. Broken links: {missing}')
print(f'Checked local links in {len(pages)} READMEs')
