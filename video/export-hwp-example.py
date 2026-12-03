"""Reproduce the film's two synthetic HWPX files using the public editor's actual offline tool.

Run in a venv with the upstream requirements: python video/export-hwp-example.py <hwp-editor-public checkout>
The source revision and command used are linked from the case study. No Windows UI, account or model is used.
"""
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

SOURCE = 'e7809d46bce5214f144c8c70cd53df401c3f02f8'
DEST = Path(__file__).resolve().parents[1] / 'static/media/hwp-agent'
SECTION = 'Contents/section0.xml'
LINES = (b'FIELD VISIT REQUEST', b'Meeting point: North Gate', b'Supervisor: ____________________')


def main():
    upstream = Path(sys.argv[1]).resolve()
    revision = subprocess.check_output(['git', '-C', upstream, 'rev-parse', 'HEAD'], text=True).strip()
    if revision != SOURCE:
        raise ValueError(f'Use hwp-editor-public {SOURCE}')
    scripts = upstream / 'scripts'
    sys.path.insert(0, str(scripts))
    from hwp_blank_document import blank_document

    with TemporaryDirectory() as tmp:
        working = Path(tmp) / 'visit.hwpx'
        with ZipFile(io.BytesIO(blank_document())) as blank, ZipFile(working, 'w') as form:
            for member in blank.infolist():
                data = blank.read(member)
                if member.filename == SECTION:
                    pieces = data.split(b'<hp:t />')
                    if len(pieces) != len(LINES) + 1:
                        raise ValueError('The expected three template paragraphs are absent')
                    data = pieces[0] + b''.join(b'<hp:t>' + text + b'</hp:t>' + rest for text, rest in zip(LINES, pieces[1:], strict=True))
                elif member.filename == 'Preview/PrvText.txt':
                    data = b'\r\n'.join(LINES)
                member.date_time = (2026, 1, 1, 0, 0, 0)
                # Canonical ZIP origin and mode, including on Windows.
                member.create_system = 3
                member.external_attr = 0o600 << 16
                form.writestr(member, data)
        original = working.read_bytes()
        flags = ['--hwpx-edit', working.name, '--find', 'North Gate', '--replace', 'East Gate']
        result = subprocess.run([sys.executable, scripts / 'hwp_desktop.py', *flags],
                                cwd=tmp, check=True, capture_output=True, text=True)
        receipt = json.loads(result.stdout)
        revised = working.read_bytes()
        checksums = {'original.hwpx': hashlib.sha256(original).hexdigest(), 'revised.hwpx': hashlib.sha256(revised).hexdigest()}
        backup = Path(tmp) / '.hwpreview/originals' / (checksums['original.hwpx'] + '.hwpx')
        if (not receipt['ok'] or receipt['source_sha256'] != checksums['original.hwpx']
                or receipt['sha256'] != checksums['revised.hwpx'] or backup.read_bytes() != original):
            raise ValueError('The tool output or retained original does not match its receipt')
        with ZipFile(io.BytesIO(original)) as before, ZipFile(io.BytesIO(revised)) as after:
            if before.namelist() != after.namelist():
                raise ValueError('HWPX package membership changed')
            for name in before.namelist():
                expected = before.read(name)
                if name == SECTION:
                    if expected.count(b'North Gate') != 1:
                        raise ValueError('Expected one plain body match')
                    expected = expected.replace(b'North Gate', b'East Gate')
                if after.read(name) != expected:
                    raise ValueError(f'Unexpected content change in {name}')
            print(f'{len(before.namelist())} package entries; only {SECTION} changed; original retained.')
        DEST.mkdir(parents=True, exist_ok=True)
        (DEST / 'original.hwpx').write_bytes(original)
        (DEST / 'revised.hwpx').write_bytes(revised)
        run = {'source': f'https://github.com/mud-the-developer/hwp-editor-public/tree/{SOURCE}',
               'command': ['python', 'scripts/hwp_desktop.py', *flags], 'sha256': checksums}
        (DEST / 'checksums.json').write_bytes((json.dumps(run, indent=2) + '\n').encode('ascii'))
        print('Original', receipt['source_sha256'], '\nRevised ', receipt['sha256'])


if __name__ == '__main__':
    main()
