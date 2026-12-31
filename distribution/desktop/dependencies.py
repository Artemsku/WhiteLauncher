"""Download exactly the two build inputs used for the Windows release."""
import hashlib
import os
from pathlib import Path
import subprocess

out = Path(os.environ["RUNNER_TEMP"]) / "white-deps"
out.mkdir(exist_ok=True)
version = Path("packages/oneclient_core/assets/oneforall-eos-agent-version.txt").read_text().strip()
assert version == "0.4.0"
jar = f"oneforall-eos-agent-{version}.jar"
inputs = [
    ("ONEFORALL_BUNDLED_EOS_JAR", jar,
     f"https://github.com/OneForAllLauncher/oneforall-helper-agent/releases/download/v{version}/{jar}",
     "680cecb71a825183c72fff6c00028eac5ce2be7eebcc39dcfd41722a67d7d1d6"),
    ("ONEFORALL_ASM_JAR", "asm.jar",
     "https://repo.maven.apache.org/maven2/org/ow2/asm/asm/9.10.1/asm-9.10.1.jar",
     "ed825d10ab1399c8c0cb669e688cf0c8c82629b4c8399b58352b68e92ca10fcb"),
]
for key, name, url, expected in inputs:
    dest = out / name
    subprocess.run(["curl", "-fsSL", "--retry", "4", "-o", str(dest), url], check=True)
    if hashlib.sha256(dest.read_bytes()).hexdigest() != expected:
        raise SystemExit(f"Unexpected digest for {name}")
    with open(os.environ["GITHUB_ENV"], "a") as env:
        print(f"{key}={dest}", file=env)
