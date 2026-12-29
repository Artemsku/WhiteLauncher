from pathlib import Path
import hashlib, json, sys, zipfile

packs = Path(__file__).resolve().parents[1] / "packages/oneclient_content/src/bundles/whiteclient189"
mods = Path(sys.argv[1]) / "mods"
files = {}
for pack in sorted(packs.glob("*.mrpack")):
    with zipfile.ZipFile(pack) as archive:
        assert archive.testzip() is None
        index = json.loads(archive.read("modrinth.index.json"))
        for f in index["files"]:
            if not f["path"].startswith("mods/"):
                continue
            name = Path(f["path"]).name
            if name in files and files[name]["hashes"] != f["hashes"]:
                raise ValueError(f"Conflicting release for {name}")
            files[name] = f

expected = {n for n, f in files.items() if f["enabled"]}
actual = {p.name for p in mods.glob("*.jar")}
errors = []
for name in sorted(expected - actual):
    errors.append("missing " + name)
for name in sorted(actual - files.keys()):
    errors.append("extra " + name)
for name in sorted(actual & files.keys()):
    file = mods / name
    for algo, digest in files[name]["hashes"].items():
        with file.open("rb") as stream:
            if hashlib.file_digest(stream, algo).hexdigest() != digest:
                errors.append(f"{name} {algo} mismatch")
print(f"{len(expected)} default, {len(files)-len(expected)} optional, {len(actual)} installed")
if errors:
    sys.exit("\n".join(errors))
print("All installed JARs match the pinned manifests.")

