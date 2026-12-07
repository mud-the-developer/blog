"""Export the article canvases using their local fonts and the reader's two palettes."""
import argparse
import base64
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / 'static/media/project-plates'
FONTS = ROOT / '.claude/skills/canvas-design/canvas-fonts'
SVG = 'http://www.w3.org/2000/svg'
XLINK = '{http://www.w3.org/1999/xlink}href'
DARK = {
    '#f5f5f5': '#141416', '#ffffff': '#1e1e22', '#1c1c1e': '#f4f4f6',
    '#505054': '#b2b5be', '#c6c8cd': '#4a4d55', '#24408a': '#a4bbff',
    '#125d4e': '#49d9b9', '#e0e7f6': '#273249', '#d9eee7': '#193931',
}
COLOUR = re.compile(r'#[0-9a-f]{6}\b', re.I)


def prepare(source):
    root = ET.parse(source).getroot()
    for image in root.iter(f'{{{SVG}}}image'):
        key = XLINK if XLINK in image.attrib else 'href'
        path = (source.parent / image.attrib[key]).resolve()
        path.relative_to(ROOT)
        if path.suffix != '.png':
            raise ValueError(f'Expected a local print PNG: {path}')
        image.set(key, 'data:image/png;base64,' + base64.b64encode(path.read_bytes()).decode('ascii'))
    return ET.tostring(root, encoding='unicode')


def main():
    sources = {p.stem: p for p in sorted(HERE.glob('*.svg'))}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('slug', nargs='?', choices=sources, help='default: render every plate')
    args = parser.parse_args()
    if not (FONTS / 'InstrumentSans-Regular.ttf').is_file():
        parser.exit(1, 'Install the project-local canvas-design skill first (see README.md).\n')
    OUT.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory() as scratch:
        config = Path(scratch) / 'fonts.conf'
        config.write_text(f'<fontconfig><dir>{escape(str(FONTS))}</dir><cachedir>{escape(scratch)}</cachedir></fontconfig>')
        env = {**os.environ, 'FONTCONFIG_FILE': str(config)}
        for src in ([sources[args.slug]] if args.slug else sources.values()):
            light = prepare(src)
            dark = COLOUR.sub(lambda m: DARK.get(m[0].lower(), m[0]), light)
            for suffix, drawing in [('', light), ('-dark', dark)]:
                target = OUT / (src.stem + suffix + '.png')
                subprocess.run(['rsvg-convert', '--width', '1280', '--output', target],
                               input=drawing.encode(), env=env, check=True)
                print(target.relative_to(ROOT))


if __name__ == '__main__':
    main()
