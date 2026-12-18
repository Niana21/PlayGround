#!/usr/bin/env python3
"""Reconstruct pinned0.44SIM for identical six-seed static shape fixture; not APK."""
from pathlib import Path
from zipfile import ZipFile
import json,hashlib,subprocess,tempfile,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v45';bp=json.loads((A/'baseline44-pins.json').read_text());archive=A/'baseline44-source.zip';sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(archive.read_bytes())==bp['archive_sha256']
fixture=R/'crates/sim/examples/terrain_shape45.rs';assert sha(fixture.read_bytes())==bp['fixture_sha256']
with tempfile.TemporaryDirectory(prefix='ember-baseline44-',dir='/var/tmp')as td,ZipFile(archive)as z:
 B=Path(td)
 for n in set(bp['pins'])|set(z.namelist())|{'crates/game/Cargo.toml','Cargo.toml','Cargo.lock'}:
  p=B/n;assert p.resolve().is_relative_to(B);data=z.read(n)if n in z.namelist()else(R/n).read_bytes()
  if n in bp['pins']:assert sha(data)==bp['pins'][n],n
  p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 n='crates/sim/examples/terrain_shape45.rs';(B/n).write_bytes(fixture.read_bytes())
 result=subprocess.run(['cargo','run','--offline','--locked','--release','--manifest-path',str(B/'Cargo.toml'),'-p','emberfield-sim','--example','terrain_shape45','--',str(A/'terrain-baseline44-reproduced.json')],cwd=R,check=True)
 assert json.loads((A/'terrain-baseline44-reproduced.json').read_text())==json.loads((A/'terrain-baseline44.json').read_text())
 print('PASS150baselinepins/identicalsix-seedoutput; fixture from current source; no oldAPK/FPS claim')
