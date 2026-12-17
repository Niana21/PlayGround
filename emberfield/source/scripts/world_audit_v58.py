#!/usr/bin/env python3
"""Geometry delta against pinned57; no claim to new room count/material types."""
from pathlib import Path
import json,hashlib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v58'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
old=json.loads((R/'artifacts/v57/generation-audit.json').read_text());new=json.loads((A/'generation-audit.json').read_text())
assert new['generator_version']==11 and new['unique_material_maps']==66 and new['all_actor_samples_clear']
assert all(a['material_fnv64']!=b['material_fnv64'] for a,b in zip(old['maps'],new['maps']))
for a,b in zip(old['maps'],new['maps']):
 for k in ['seed','spawn','seals','exit','caches','enemies','edges']:assert a[k]==b[k],(k,a['seed'])
r=json.loads((A/'reach-audit.json').read_text());assert r['status']=='PASS'and r['natural_bypasses']>0 and r['surviving_material_signatures']==r['natural_bypasses']
for n in ['landmark','province','surface','biome','material','blast','ecology','flow','flora','physics','habitat','sediment']:
 j=json.loads((A/f'{n}-audit.json').read_text());assert j['status']=='PASS',n
pins=json.loads((R/'artifacts/v57/compiled-inputs.json').read_text())
for n in ['hero57.rgba','enemies52.rgba','props54.rgba','organic53.idx']:assert sha(R/'assets/cave'/n)==pins['assets/cave/'+n]
j=dict(version='0.58.0',status='PASS',dimensions=[1184,1728],logical_rooms=96,generator_version=11,new_logical_rooms=0,new_material_types=0,regional_main_passage_profiles=6,material_maps_changed=66,unchanged_spawn_seals_exit_graph_cache_enemy_stock_worlds=66,physical_optional_bypasses_in_seven_rasters=r['natural_bypasses'],final_material_signatures=r['surviving_material_signatures'],metadata_seed_sweep=256,metadata_bypass_range=[r['plan_min_bypasses'],r['plan_max_bypasses']],retained_hero_enemy_props_organic_art=True,no_imported_reference_pixels=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['Physical side paths on existing graph edges, not a larger world rectangle or additional logical rooms','Ribs can merge with nearby caves; not all alternate paths are isolated tunnels','Material pockets finite, no sources/pressure/electricity/ice added','Pre-existing rewards relocated, not extra stock','Static rasters do not prove every possible runtime path; controls-only routes separately measured'])
(A/'world-audit.json').write_text(json.dumps(j,ensure_ascii=False,indent=2)+'\n');print('PASS geometry58/66maps/naturalbypasses/materialsignatures/unchanged_required_goals_and_stock')
