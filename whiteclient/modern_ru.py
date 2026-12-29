"""Russian strings for the modern client builds only."""
import json
from pathlib import Path

catalog = json.loads(Path(__file__).with_name("modern-ru.json").read_text(encoding="utf8"))

def settings(original):
    lines = []
    native = json.loads(Path(__file__).with_name("modern-native-ru.json").read_text(encoding="utf8"))
    entries = {"native." + k: v for k, v in native.items()}
    entries.update(catalog["settings"])
    for key, value in entries.items():
        escaped = "".join("\\" + c if c in " =:#!\\" else c for c in key)
        lines.append(escaped.replace("\n", "\\n") + "=" + value.replace("\\", "\\\\").replace("\n", "\\n"))
    return original.rstrip(b"\r\n") + b"\n" + ("\n".join(lines)+"\n").encode("utf8")

def resources(archive):
    for namespace, entries in catalog["resources"].items():
        path = f"assets/{namespace}/lang/ru_ru.json"
        if path in archive.namelist():
            raise ValueError(f"Duplicate language resource {path}")
        archive.writestr(path, json.dumps(entries, ensure_ascii=False))
