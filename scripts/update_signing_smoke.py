"""Rehearse Tauri package signing and independent offline verification."""

import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]
TAURI = ROOT / "node_modules" / "@tauri-apps" / "cli" / "tauri.js"
VERIFIER = ROOT / "scripts" / "update-verify" / "Cargo.toml"


def main(source):
    version = json.loads((ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))["version"]
    env = {key: value for key, value in os.environ.items()
           if not key.upper().startswith("TAURI_SIGNING_")}

    def tauri(*args):
        subprocess.run(["node", TAURI, "signer", *args], cwd=ROOT, env=env,
                       check=True, capture_output=True)

    with tempfile.TemporaryDirectory(prefix="aegis-test-signing-") as directory:
        work = Path(directory)
        key = work / "test.key"
        other_key = work / "other.key"
        public = key.with_suffix(".key.pub")
        artifact = work / source.name
        signature = work / (source.name + ".sig")
        tauri("generate", "--ci", "-w", key, "-p", "")
        tauri("generate", "--ci", "-w", other_key, "-p", "")
        shutil.copyfile(source, artifact)
        tauri("sign", "-f", key, "-p", "", "--app-version", version, artifact)

        def verify(path, *, expected_version=version, public_key=public, failure=None):
            command = ["cargo", "run", "--quiet", "--release", "--locked", "--manifest-path",
                       VERIFIER, "--", expected_version, public_key, path]
            result = subprocess.run(command, cwd=ROOT, env=env, text=True, capture_output=True)
            if failure is None:
                if result.returncode:
                    raise RuntimeError(result.stderr.strip())
                print(result.stdout.strip())
            else:
                if result.returncode != 1 or failure not in result.stderr:
                    raise RuntimeError(f"Expected rejection for {failure!r}: {result.stderr.strip()}")
                print(f"Rejected as expected ({failure})")

        verify(artifact)
        verify(artifact, public_key=other_key.with_suffix(".key.pub"), failure="different key")
        wrong_version = "0.0.0" if version != "0.0.0" else "0.0.1"
        verify(artifact, expected_version=wrong_version, failure="Signed version")

        renamed = artifact.with_name("renamed-" + artifact.name)
        artifact.rename(renamed)
        verify(renamed, failure="Cannot read package signature")
        renamed_signature = renamed.with_name(renamed.name + ".sig")
        signature.rename(renamed_signature)
        verify(renamed, failure="Signed filename")
        renamed.rename(artifact)
        renamed_signature.rename(signature)

        encoded = signature.read_bytes()
        trusted_comment = base64.b64decode(encoded.strip(), validate=True)
        tampered = trusted_comment.replace(b"\tversion:" + version.encode(),
                                           b"\tversion:" + wrong_version.encode(), 1)
        if tampered == trusted_comment:
            raise RuntimeError("The test signature did not contain signed version metadata")
        signature.write_bytes(base64.b64encode(tampered))
        verify(artifact, expected_version=wrong_version, failure="signature verification failed")
        signature.write_bytes(encoded)

        with artifact.open("ab") as stream:
            stream.write(b"tamper test")
        verify(artifact, failure="signature verification failed")


if __name__ == "__main__":
    if len(sys.argv) != 2 or not (source := Path(sys.argv[1])).is_file():
        sys.exit("Usage: python scripts/update_signing_smoke.py ARTIFACT")
    try:
        main(source)
    except subprocess.CalledProcessError:
        sys.exit("Tauri signing failed. Check the installed CLI and the package path.")
