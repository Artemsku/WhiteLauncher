from pathlib import Path
import re
import sys
import tomllib
import zipfile

sys.path.insert(0, 'distribution')
from release_notes import release_notes

def read(path):
    return Path(path).read_text(encoding='utf8')

version = tomllib.loads(read('Cargo.toml'))['workspace']['package']['version']
assert re.fullmatch(r'\d+\.\d+\.\d+', version)
notes = []
for lang in ['', '.ru']:
    for name in ['README', 'FAQ', 'BUILD', 'SECURITY', 'CHANGELOG']:
        source = read(name + lang + '.md')
        for link in re.findall(r'\]\(([^)]+)\)', source):
            if '://' not in link and not link.startswith('#'):
                assert Path(link.split('#')[0]).exists(), link
    notes.append(release_notes(read('CHANGELOG' + lang + '.md'), version))
files = set(re.findall(r'include_bytes!\(\s*"[^"]*/(whiteclient-[\d.]+\.jar)"', read('packages/oneclient_core/src/game/whiteclient.rs')))
assert files and files == {p.name for p in Path('whiteclient').glob('whiteclient-*.jar')}
for filename in files:
    with zipfile.ZipFile(Path('whiteclient') / filename) as jar:
        assert jar.testzip() is None, filename
print(version, len(files), 'clients')
if '--notes' in sys.argv:
    Path('release.md').write_text('### English\n\n' + notes[0].split('\n',1)[1] + '\n### Русский\n\n' + notes[1].split('\n',1)[1], encoding='utf8')
