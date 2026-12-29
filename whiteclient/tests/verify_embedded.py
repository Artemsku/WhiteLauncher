"""Verify the exact client payloads before copying a local WhiteLauncher build."""
import mmap
import re
import sys
import zipfile
from pathlib import Path


def verify(executable):
    root = Path(__file__).resolve().parents[1]
    source = root.parent / "packages/oneclient_core/src/game/whiteclient.rs"
    names = set(re.findall(r'include_bytes!\(\s*"[^"]*/(whiteclient-[\d.]+\.jar)"', source.read_text("utf8")))
    if not names:
        raise SystemExit("No embedded WhiteClient versions found in Rust source")
    missing = []
    with executable.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as image:
        for name in sorted(names):
            jar = root / name
            with zipfile.ZipFile(jar) as archive:
                if archive.testzip() is not None:
                    raise SystemExit(f"Corrupt client: {name}")
            data = jar.read_bytes()
            # Search a short prefix first, then compare the entire payload.
            offset = image.find(data[:512])
            while offset >= 0 and image[offset:offset + len(data)] != data:
                offset = image.find(data[:512], offset + 1)
            if offset < 0:
                missing.append(name)
    if missing:
        raise SystemExit("Stale or missing payloads: " + ", ".join(missing))
    print(f"Verified {len(names)} embedded WhiteClient JARs")


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
