#!/usr/bin/env python3
"""Exact physics/render/resources/base-world preservation against published64."""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v65';sha=lambda b:hashlib.sha256(b).hexdigest()
pins=json.loads((R/'artifacts/v64/compiled-inputs.json').read_text());new=json.loads((A/'compiled-inputs.json').read_text())
allowed={'Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json','crates/game/src/cavern.rs','crates/sim/src/cave_world.rs','crates/sim/src/cave_seams64.rs','crates/sim/src/cave_seams64_tests.rs'}
changed={n for n,h in pins.items()if sha((R/n).read_bytes())!=h};assert changed==allowed,changed^allowed
added=set(new)-set(pins);expected={'crates/sim/src/cave_seam_access65.rs','crates/sim/src/cave_seam_access65_tests.rs','crates/sim/examples/seam_audit65.rs','crates/sim/examples/seam_route65.rs','crates/sim/examples/seam_explore65.rs','crates/game/src/cavern_access_lab65.rs'};assert added==expected,added^expected;assert not set(pins)-set(new)
base=R.parent/'EMBERFIELD-0.64.0-source.zip'
if not base.exists():base=R.parent/'.cache/ember-v48-history/rotation65'/base.name
with ZipFile(base)as z:old=z.read('crates/game/src/cavern.rs').decode();oldworld=z.read('crates/sim/src/cave_world.rs').decode();oldnature=z.read('crates/sim/src/cave_nature.rs')
s=(R/'crates/game/src/cavern.rs').read_text();stripped=s
for debug in ['#[cfg(all(debug_assertions, not(target_os = "android")))]\n#[path = "cavern_access_lab65.rs"]\nmod access_lab65;\n','        if std::env::var_os("EMBERFIELD_ACCESS_LAB65").is_some() {\n            access_lab65::prepare(&mut g);\n        }\n','        app.add_systems(PostUpdate, access_lab65::audit);\n']:
 assert stripped.count(debug)==1;stripped=stripped.replace(debug,'')
assert stripped==old,'Only3explicitdesktopdebugadditionsallowed'
assert (R/'crates/sim/src/cave_world.rs').read_text().replace('GENERATOR_VERSION: u32 = 13','GENERATOR_VERSION: u32 = 12')==oldworld
assert (R/'crates/sim/src/cave_nature.rs').read_bytes()==oldnature
sim=[n for n in pins if n.startswith('crates/sim/')and n not in allowed];assets=[n for n in pins if n.startswith('assets/')and n not in allowed];assert all(new[n]==pins[n]for n in sim+assets)
sa=json.loads((A/'seam-access-audit.json').read_text());gen=json.loads((A/'generation-audit.json').read_text());oldgen=json.loads((R/'artifacts/v64/generation-audit.json').read_text());base64=json.loads((R/'artifacts/v64/seam-audit.json').read_text());assert len(gen['maps'])==len(sa['worlds'])==66 and gen['generator_version']==13
oldby={r['seed']:r for r in oldgen['maps']};newby={r['seed']:r for r in gen['maps']};baseby={r['seed']:r for r in base64['worlds']}
for r in sa['worlds']:
 o=oldby[r['seed']];n=newby[r['seed']];assert r['base_material_fnv64']==baseby[r['seed']]['base_material_fnv64'];assert r['final_material_fnv64']==n['material_fnv64']
 for key in ['seed','edges','cycles','caches','enemies','actor_samples','spawn','seals','exit']:assert o[key]==n[key],key
 for key in ['initial_collision_exact','unmodified_cell_state_exact','both_dry_rock_landings_and_empty_approach_rectangles','supports_survive_generation_and_virtual_seam_excavation','excavated_swept_body_clear']:assert r[key],key
routes=lambda p:re.findall(r'OUTCOME .*',p.read_text());before=routes(R/'artifacts/v64/routes.log');after=routes(A/'routes.log');assert len(after)==8 and all('Escaped'in s for s in after)
r=dict(version='0.65.0',status='PASS',baseline='published0.64.0',changed_existing_production_inputs=sorted(changed),added_production_inputs=sorted(added),unchanged_sim_files=len(sim),unchanged_resource_files=len(assets),base_world_raster_graph_goals_rewards_enemies_exact=True,full_render_drawcache_controls_camera_hud_and_physics_exact=True,base_generation_fields_exact=66,initial_collision_masks_exact=66,final_fields_match_access_audit=66,all_current_seams_have_two_native_landings=True,main_routes_escaped=8,main_route_terminal_rows_exactly_equal=before==after,limits='Gen12to13changesoptionalSoilplacements,includingrestoringoldseamstonativerock;notfinalmaterialmapidentity. Basegeometry/resources/goalsstockexact. Landingcontractnotallfuel/AI/approachesproof.',physical_android_tested=False)
(A/'source-preservation.json').write_text(json.dumps(r,indent=2)+'\n');print('PASS65 preservation',len(sim),'sim',len(assets),'resources;66basefields/collisionmasks;8routes terminalequality',before==after)
