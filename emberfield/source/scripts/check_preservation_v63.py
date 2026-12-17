#!/usr/bin/env python3
"""Exact source preservation against published 0.62, plus generation/route equality."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v63';sha=lambda b:hashlib.sha256(b).hexdigest()
pins=json.loads((R/'artifacts/v62/compiled-inputs.json').read_text());new=json.loads((A/'compiled-inputs.json').read_text())
allowed={'Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json','crates/game/src/cavern.rs'}
changed={n for n,h in pins.items()if sha((R/n).read_bytes())!=h};assert changed==allowed,changed^allowed
added=set(new)-set(pins);assert added=={'crates/game/src/cavern_hud63.rs','crates/game/src/cavern_motion63.rs'},added
assert not set(pins)-set(new)
baseline=R.parent/'EMBERFIELD-0.62.0-source.zip'
if not baseline.exists():baseline=R.parent/'.cache/ember-v48-history/rotation63'/baseline.name
with ZipFile(baseline)as z:old=z.read('crates/game/src/cavern.rs').decode()
s=(R/'crates/game/src/cavern.rs').read_text()
def part(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
for a,b in [('#[derive(Resource)]\nstruct DrawCache','// Granular deposits'),('fn draw_terrain(','\nfn draw_blast_wave('),('fn render(','\nfn text('),('fn visual_position(','\nfn palette('),('    let wall = if *clock_active {','\n/// One fixed-tick interpolation')]:assert part(old,a,b)==part(s,a,b),(a,b)
sim=[n for n in pins if n.startswith('crates/sim/')];assert all(new[n]==pins[n]for n in sim)
assets=[n for n in pins if n.startswith('assets/')and n not in allowed];assert all(new[n]==pins[n]for n in assets)
# Compare all generation rows/maps and input routes ignoring build command/version chatter.
def deterministic(x):
 if isinstance(x,dict):return {k:deterministic(v)for k,v in x.items()if not k.endswith('_ms')}
 if isinstance(x,list):return [deterministic(v)for v in x]
 return x
norm=lambda p:deterministic(json.loads(p.read_text().replace('0.63.0','0.62.0')))
oldgen=norm(R/'artifacts/v62/generation-audit.json');gen=norm(A/'generation-audit.json');assert gen==oldgen
oldroutes=re.findall(r'OUTCOME .*',(R/'artifacts/v62/routes.log').read_text());routes=re.findall(r'OUTCOME .*',(A/'routes.log').read_text());assert len(routes)==8 and routes==oldroutes
for n in ['depth-routes.json','reach-routes.json','reach-audit.json','flow-audit.json','material-audit.json','blast-audit.json','wand-audit.json','flask-audit.json','combat-material-audit.json']:
 assert norm(A/n)==norm(R/'artifacts/v62'/n),n
report=dict(version='0.63.0',status='PASS',baseline='published0.62.0',changed_existing_production_inputs=sorted(changed),added_production_inputs=sorted(added),unchanged_sim_files=len(sim),unchanged_resource_files=len(assets),drawcache_terrain_full_raster_visual_interpolation_sim_clock_and_camera_follow_exact=True,physics_materials_collisions_enemies_wands_generation_unchanged=True,generation_report_exact_except_version=True,natural_input_routes_exact=8,depth_bypass_fluid_thermal_blast_wand_flask_enemy_audits_exact_except_cpu_timings=True,physical_android_tested=False)
(A/'source-preservation.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS63 preservation',len(sim),'unchanged sim;',len(assets),'resources; generation/routes/audits exact')
