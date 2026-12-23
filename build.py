"""Builds docs/index.html: the page, the city list and the Rust engine in one file.

Needs Rust and the target wasm32-unknown-unknown.
"""
import base64
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
TARGET = "wasm32-unknown-unknown"
subprocess.run(["cargo", "rustc", "--release", "--lib", "--target", TARGET,
                "--crate-type", "cdylib"], cwd=ROOT / "engine", check=True)
wasm = (ROOT / "engine/target" / TARGET / "release/moon_core.wasm").read_bytes()
page = (ROOT / "template.html").read_text()
page = page.replace("@@WASM@@", base64.b64encode(wasm).decode())
page = page.replace("@@ZONES@@", (ROOT / "zones.json").read_text())
(ROOT / "docs/index.html").write_text(page)
print("Built docs/index.html,", len(page) // 1024, "KB")
