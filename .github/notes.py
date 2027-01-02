"""Generate release copy, the changelog entry and Windows version resources."""
from pathlib import Path
import argparse
import re
import runpy
import tomllib

languages = dict(zip(
    'zh-CN en zh-TW ja ko es de fr ru tr pt-BR uk ar'.split(),
    '简体中文|English|繁體中文|日本語|한국어|Español|Deutsch|Français|Русский|Türkçe|Português (Brasil)|Українська|العربية'.split('|'),
    strict=True,
))


def section(text, version, previous, downloads):
    comparison = f'https://github.com/zaxchou/zPlayer/compare/v{previous}...v{version}'
    header = f'## zPlayer {version} · [v{previous} → v{version}]({comparison})'
    parts = [header, text['zh-CN'], '**Changes since ' + previous + '**', text['en'], downloads]
    for code, name in languages.items():
        if code in text and code not in ('zh-CN', 'en'):
            parts.append(f'<details>\n<summary>{name}</summary>\n\n{text[code]}\n\n</details>')
    return '\n\n'.join(parts) + '\n'


def generate(check):
    version = tomllib.loads(Path('Cargo.toml').read_text(encoding='utf8'))['package']['version']
    order = runpy.run_path('.github/check-roadmap.py')['ORDER']
    previous = order[order.index(version) - 1]
    header, *rows = Path('src/changes.tsv').read_text(encoding='utf8').splitlines()
    if header != f'{version}\t{previous}':
        raise ValueError('Expected current and preceding versions on the first line')
    items = {code: {} for code in languages}
    for row in rows:
        code, title, body = row.split('\t')
        if title in items[code] or not title.strip() or not body.strip():
            raise ValueError(row)
        items[code][title] = body
    if len({len(v) for v in items.values()}) != 1 or len(items['en']) < 3:
        raise ValueError('Missing translations')
    text = {k: '\n'.join(f'- **{t}** · {b}' for t, b in v.items()) for k, v in items.items()}
    downloads = Path('.github/downloads.md').read_text(encoding='utf8').strip().replace('@VERSION@', version)
    changelog = Path('CHANGELOG.md').read_text(encoding='utf8')
    prior = changelog.index(f'## {previous} ·')
    changelog = (changelog.split('## ', 1)[0] + f'## {version} · 相比 {previous}\n\n'
                 + text['zh-CN'] + '\n\n' + changelog[prior:])
    rc = Path('assets/windows.rc').read_text()
    rc = re.sub(r'(?m)^((?:FILE|PRODUCT)VERSION )[^\n]+', lambda m: m[1] + version.replace('.', ',') + ',0', rc)
    rc = re.sub(r'(VALUE "(?:File|Product)Version", ")[^"]+', lambda m: m[1] + version, rc)
    for path, content in [
        (Path(f'.github/releases/{version}.md'), section(text, version, previous, downloads)),
        (Path('CHANGELOG.md'), changelog), (Path('assets/windows.rc'), rc)
    ]:
        if check:
            if path.read_text(encoding='utf8') != content:
                raise ValueError(f'Stale {path}. Run python3 .github/notes.py')
        else:
            path.write_text(content, encoding='utf8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    generate(parser.parse_args().check)
