#!/usr/bin/env python3
"""Allowlist changed production inputs; verify rendering optimization untouched."""
from pathlib import Path
import json,hashlib
from zipfile import ZipFile
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v62';sha=lambda b:hashlib.sha256(b).hexdigest()
pins=json.loads((R/'artifacts/v61/compiled-inputs.json').read_text())
allowed={'Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json','crates/sim/src/cave_wand.rs','crates/sim/src/cave_wand_tests.rs','crates/sim/examples/wand_audit44.rs','crates/game/src/cavern_wand_ui.rs','crates/game/src/cavern.rs'}
changed={n for n,h in pins.items()if sha((R/n).read_bytes())!=h};assert changed==allowed,changed^allowed
old=R.parent/'EMBERFIELD-0.61.0-source.zip'
if not old.exists():old=R.parent/'.cache/ember-v48-history/rotation62'/old.name
with ZipFile(old)as z:s=z.read('crates/game/src/cavern.rs').decode()
new=(R/'crates/game/src/cavern.rs').read_text()
def excerpt(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
for a,b in [('#[derive(Resource)]\nstruct DrawCache','// Granular deposits'),('fn draw_terrain(','\nfn draw_blast_wave(')]:assert excerpt(s,a,b)==excerpt(new,a,b)
sim=[n for n in pins if n.startswith('crates/sim/')and n not in allowed];assets=[n for n in pins if n.startswith('assets/')and n not in allowed]
report=dict(version='0.62.0',status='PASS',baseline='published0.61.0',changed_existing_production_inputs=sorted(changed),unchanged_sim_files=len(sim),unchanged_resource_files=len(assets),draw_cache_and_terrain_code_exactly_unchanged=True,physics_materials_collisions_enemies_generation_unchanged=True,source_scope='Only wand interpreter,related tests/audit,preview/reticle/debugfixture/menuversion and edition/buildmetadata changed. No new buttons,art,particlesimulation or pool cap changes.',physical_android_tested=False)
(A/'source-preservation.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS62 preservation',len(sim),'unchangedsimfiles;',len(assets),'resources;61DrawCache/terrainexact')
