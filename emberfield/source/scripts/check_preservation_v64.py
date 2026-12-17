#!/usr/bin/env python3
"""Exact baseline shell/stock/physics and bounded gen12 material-only changes."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v64';sha=lambda b:hashlib.sha256(b).hexdigest()
pins=json.loads((R/'artifacts/v63/compiled-inputs.json').read_text());new=json.loads((A/'compiled-inputs.json').read_text())
allowed={'Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json','crates/game/src/cavern.rs','crates/sim/src/cave_world.rs','crates/sim/src/cave_nature.rs'}
changed={n for n,h in pins.items()if sha((R/n).read_bytes())!=h};assert changed==allowed,changed^allowed
added=set(new)-set(pins);assert added=={'crates/sim/src/cave_seams64.rs','crates/sim/src/cave_seams64_tests.rs','crates/sim/examples/seam_audit64.rs','crates/sim/examples/seam_route64.rs','crates/game/src/cavern_seam_lab64.rs'},added
assert not set(pins)-set(new)
base=R.parent/'EMBERFIELD-0.63.0-source.zip'
if not base.exists():base=R.parent/'.cache/ember-v48-history/rotation64'/base.name
with ZipFile(base)as z:
 old=z.read('crates/game/src/cavern.rs').decode();oldworld=z.read('crates/sim/src/cave_world.rs').decode();oldnature=z.read('crates/sim/src/cave_nature.rs').decode()
s=(R/'crates/game/src/cavern.rs').read_text()
stripped=s
for debug_only in ['#[cfg(all(debug_assertions, not(target_os = "android")))]\n#[path = "cavern_seam_lab64.rs"]\nmod seam_lab64;\n','        if std::env::var_os("EMBERFIELD_SEAM_LAB64").is_some() {\n            seam_lab64::prepare(&mut g);\n        }\n','        app.add_systems(PostUpdate, seam_lab64::audit);\n']:
 assert stripped.count(debug_only)==1;stripped=stripped.replace(debug_only,'')
assert stripped==old,'Onlythreeexplicitdesktopdebugadditionsallowedincavern'

def part(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
for a,b in [('#[derive(Resource)]\nstruct DrawCache','// Granular deposits'),('fn draw_terrain(','\nfn draw_blast_wave('),('fn render(','\nfn text('),('fn controls(','\nfn palette('),('fn interface(','\n#[cfg(test)]')]:assert part(old,a,b)==part(s,a,b),(a,b)
world=(R/'crates/sim/src/cave_world.rs').read_text();assert world[world.index('impl World {'):]==oldworld[oldworld.index('impl World {'):]
nature=(R/'crates/sim/src/cave_nature.rs').read_text();a=nature.index('pub fn rasterize(w:');b=nature.index('pub fn rasterize_base(',a);rebuilt=nature[:a]+nature[b:].replace('pub fn rasterize_base(','pub fn rasterize(',1);assert rebuilt==oldnature
sim=[n for n in pins if n.startswith('crates/sim/')and n not in allowed];assets=[n for n in pins if n.startswith('assets/')and n not in allowed];assert all(new[n]==pins[n]for n in sim+assets)
seam=json.loads((A/'seam-audit.json').read_text());gen=json.loads((A/'generation-audit.json').read_text());oldgen=json.loads((R/'artifacts/v63/generation-audit.json').read_text());assert len(gen['maps'])==len(seam['worlds'])==66 and gen['generator_version']==12
oldby={r['seed']:r for r in oldgen['maps']};newby={r['seed']:r for r in gen['maps']}
for row in seam['worlds']:
 old=oldby[row['seed']];n=newby[row['seed']];assert row['base_material_fnv64']==old['material_fnv64'];assert row['final_material_fnv64']==n['material_fnv64']
 for key in ['seed','edges','cycles','caches','enemies','actor_samples','spawn','seals','exit']:assert old[key]==n[key],key
 assert row['initial_collision_exact']and row['unmodified_cell_state_exact']and row['after_excavation_swept_body_clear']
routes=lambda p:re.findall(r'OUTCOME .*',p.read_text());before=routes(R/'artifacts/v63/routes.log');after=routes(A/'routes.log');assert len(after)==8 and all('Escaped'in s for s in after)
r= dict(version='0.64.0',status='PASS',baseline='published0.63.0',changed_existing_production_inputs=sorted(changed),added_production_inputs=sorted(added),unchanged_sim_files=len(sim),unchanged_resource_files=len(assets),all_world_plan_topology_cache_enemy_and_goal_code_exact=True,base_raster_code_exact=True,full_render_drawcache_controls_camera_hud_and_physics_exact=True,base_generation_maps_exact=66,final_generation_maps_match_bounded_seam_audit=66,initial_collision_masks_exact=66,main_routes_escaped=8,main_route_terminal_rows_exactly_equal=before==after,limits='Generator bumped11to12; final material maps intentionally differ onlyRocktoSoil at audited seams; existing route geometry and stock unchanged. Selected routes, not all player approaches.',physical_android_tested=False)
(A/'source-preservation.json').write_text(json.dumps(r,indent=2)+'\n');print('PASS64 preservation',len(sim),'simfiles;',len(assets),'resources;66basefields/collisionmasks exact; route terminal equality',before==after)
