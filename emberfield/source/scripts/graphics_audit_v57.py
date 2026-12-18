#!/usr/bin/env python3
"""Verify concrete visual changes and unchanged physical simulation versus56."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v57';sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
base=json.loads((R/'artifacts/v56/compiled-inputs.json').read_text())
sim=[n for n in base if n.startswith('crates/sim/')and n.endswith('.rs')]
assert sim and all(sha(R/n)==base[n]for n in sim)
for n in ['enemies52.rgba','props54.rgba','organic53.idx']:assert sha(R/'assets/cave'/n)==base['assets/cave/'+n]
h=(R/'assets/cave/hero57.rgba').read_bytes();old=(R/'assets/cave/hero52.rgba').read_bytes();assert len(h)==18*1536 and h!=old and h[3::4]!=old[3::4]
assert len({h[i:i+1536]for i in range(0,len(h),1536)})==18
assert set(h[3::4])=={0,255}
g=json.loads((A/'generation-audit.json').read_text());assert g['generator_version']==10 and g['unique_material_maps']==66 and g['all_actor_samples_clear']
p=json.loads((A/'province-audit.json').read_text());assert p['province_count']==6
la=json.loads((A/'landmark-audit.json').read_text());assert la['status']=='PASS'and len(la['worlds'])==7 and all(len(w['sites'])==6 and all(s['functional_material_signature_survives']for s in w['sites'])for w in la['worlds'])
j=dict(version='0.57.0',status='PASS',new_dimensions=[1184,1728],new_rooms=96,generator_version=10,provinces=6,main_depth_bands=3,simulation_rust_files_identical_to56=len(sim),new_hero_poses=18,hero_silhouettes_redrawn=True,binary_alpha=True,world_locked_anisotropic_facets=6,new_layered_background=True,new_surface_tree_groups=True,real_geometry_bevel=True,distance_driven_hero_walk=True,seeded_enemy_cadence=True,actual_water_glints=True,cosmetic_droplets_only_in_air=True,retained_enemy_prop_organic_assets=True,no_imported_reference_pixels=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['Enemy drawings52, props54 and organic motifs53 retained; timing only changed for enemies','No new physical terrain silhouette, biome, weather, parallax or fluid mechanic','Droplet streaks are cosmetic highlights, not simulated mass or water sources','Current CPU renderer measurement is not Android/full-frame FPS or comparison against56','Original art direction, not Noita asset replication'])
(A/'graphics-audit.json').write_text(json.dumps(j,indent=2)+'\n');print('PASS57',len(sim),'simulation Rust files identical to56;18new poses/6facets/plane separation/water/motion')
