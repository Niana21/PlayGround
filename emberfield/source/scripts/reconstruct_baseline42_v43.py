#!/usr/bin/env python3
"""Reconstruct pinned0.42sim/Cargo/assets from delivered0.43source+textoverrides.
Does not build, download, run, overwrite existing directories or copy credentials.
"""
from pathlib import Path
import json,hashlib,shutil,sys
R=Path(__file__).resolve().parents[1];D=Path(sys.argv[1]).resolve();assert not D.exists(),'Choose a new empty destination path'
D.mkdir(parents=True);report=json.loads((R/'artifacts/v43/baseline42-pins.json').read_text());overrides=json.loads((R/'artifacts/v43/baseline42-overrides.json').read_text())
for n,h in report['pins'].items():
 assert n.startswith(('crates/sim/','assets/'))or n in ['Cargo.toml','Cargo.lock'];p=D/n;p.parent.mkdir(parents=True,exist_ok=True)
 if n in overrides:p.write_text(overrides[n])
 else:shutil.copyfile(R/n,p)
 assert hashlib.sha256(p.read_bytes()).hexdigest()==h,n
# Cargo must load the second workspace member's manifest, but we only build sim.
for n in ['crates/game/Cargo.toml','crates/game/src/lib.rs','crates/game/src/main.rs']:
 p=D/n;p.parent.mkdir(parents=True,exist_ok=True)
 if n.endswith('Cargo.toml'):shutil.copyfile(R/n,p)
 else:p.write_text('fn main() {}\n'if n.endswith('main.rs')else'')
n='crates/sim/examples/tempo_audit43.rs';p=D/n;shutil.copyfile(R/n,p);assert hashlib.sha256(p.read_bytes()).hexdigest()==report['audit_source_sha256']
print('PASS reconstructed',report['sim_cargo_assets_pins_verified'],'pinned0.42inputs + same measurement source; build sim example only:',D)
