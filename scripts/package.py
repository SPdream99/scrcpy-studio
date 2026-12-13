import os
import re
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parent.parent
artifacts = root / "artifacts"
artifacts.mkdir(exist_ok=True)

cargo = (root / "Cargo.toml").read_text(encoding="utf-8")
version = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE).group(1)

exe = root / "target" / "x86_64-pc-windows-gnu" / "release" / "ScrcpyStudio.exe"
win = artifacts / f"ScrcpyStudio_v{version}_Win64.zip"
with zipfile.ZipFile(win, "w", zipfile.ZIP_DEFLATED) as z:
    z.write(exe, "ScrcpyStudio.exe")
    z.write(root / "README.md", "README.md")
    z.write(root / "LICENSE", "LICENSE")
    z.write(root / "mcp" / "scrcpy-studio.mjs", "mcp/scrcpy-studio.mjs")

src = artifacts / f"ScrcpyStudio_v{version}_src.zip"
skip_dirs = {"target", "artifacts", ".git"}
with zipfile.ZipFile(src, "w", zipfile.ZIP_DEFLATED) as z:
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in skip_dirs]
        for f in files:
            p = Path(base) / f
            z.write(p, p.relative_to(root))

print(f"version {version}")
for p in (win, src):
    print(p.name, p.stat().st_size, "bytes")
    with zipfile.ZipFile(p) as z:
        print("  entries:", len(z.namelist()))
