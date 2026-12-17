#!/usr/bin/env python3
"""Package source and complete deliverables without caches, SDKs or signing keys."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import hashlib

ROOT = Path(__file__).resolve().parents[1]
EXCLUDED = {"target", "build", ".gradle", ".git", "jniLibs", "__pycache__"}

def files():
    return sorted(p for p in ROOT.rglob("*") if p.is_file()
                  and not any(x in EXCLUDED for x in p.relative_to(ROOT).parts)
                  and p.name != "local.properties"
                  and p.suffix not in {".jks", ".keystore", ".p12", ".pfx"}
                  and not p.is_symlink())

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def is_source(path):
    rel = path.relative_to(ROOT)
    return rel.parts[0] not in {"artifacts", "reports"} and path.name not in {"SHA256SUMS", "START_HERE.html"}

items = [p for p in files() if p.name not in {"SHA256SUMS", "SOURCE_SHA256SUMS"}]
(ROOT / "SOURCE_SHA256SUMS").write_text("".join(f"{digest(p)}  {p.relative_to(ROOT).as_posix()}\n" for p in items if is_source(p)))
items = [p for p in files() if p.name != "SHA256SUMS"]
(ROOT / "SHA256SUMS").write_text("".join(f"{digest(p)}  {p.relative_to(ROOT).as_posix()}\n" for p in items))
for suffix, source_only in [("source", True), ("complete", False)]:
    output = ROOT.parent / f"EMBERFIELD-0.22.0-{suffix}.zip"
    with ZipFile(output, "w", ZIP_DEFLATED, compresslevel=6) as archive:
        for path in files():
            if source_only and not is_source(path):
                continue
            archive.write(path, "emberfield/" + path.relative_to(ROOT).as_posix())
    with ZipFile(output) as archive:
        bad = archive.testzip()
        if bad:
            raise RuntimeError(f"Archive CRC error: {bad}")
    print(f"{output.name}: {output.stat().st_size:,} bytes; SHA256 {digest(output)}")
