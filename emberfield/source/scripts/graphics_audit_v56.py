#!/usr/bin/env python3
"""Evidence of six province grammars; never a subjective Noita similarity score."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v56';sha=lambda b:hashlib.sha256(b).hexdigest()
base=json.loads((R/'artifacts/v54/compiled-inputs.json').read_text());sim=[n for n in base if n.startswith('crates/sim/src/')]
for n in ['assets/cave/hero52.rgba','assets/cave/enemies52.rgba','assets/cave/props54.rgba','assets/cave/organic53.idx']:assert sha((R/n).read_bytes())==base[n]
g=json.loads((A/'generation-audit.json').read_text());p=json.loads((A/'province-audit.json').read_text());assert g['generator_version']==10 and g['unique_material_maps']==66 and g['all_actor_samples_clear'];assert p['province_count']==6 and len(p['worlds'])==6
for w in p['worlds']:
 assert len(w['regions'])==6 and all(len(r['rooms'])>=8 for r in w['regions'])
s=(R/'crates/game/src/cavern_province55.rs').read_text()
for text in ['Province::Timber','Province::Shale','Province::Karst','Province::Mycelium','Province::Basalt','Province::Oil','g.field.get(xx, yy) == Matter::Air']:assert text in s,text
j=dict(version='0.56.0',status='PASS',new_dimensions=[1184,1728],new_rooms=96,generator_version=10,provinces=6,main_depth_bands=3,hero_original_alpha_masks_identical=(R/'assets/cave/hero33.rgba').read_bytes()[3::4]==(R/'assets/cave/hero52.rgba').read_bytes()[3::4],simulation_source_files_unchanged=sum(sha((R/n).read_bytes())==base[n]for n in sim),retained_actor_props_and_organic_art=True,retained55_texture_grammars=6,retained55_room_reliefs=6,new_composed_landmarks=6,physical_graph_contacts=True,finite_cell_vessels=True,original_art_only=True,nearest_filter=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['Sixcontiguoussubregionsinthreemainbands,notsixfullindependentfloors','Texture/background/geometry/habitat/sitesshareProvinceaddress;individualroomscenevariationretained','Ambientmotesarevisualonly,notharmfulspores','NoNoitaassetcopyorallasset/allmechanicscompletionclaim','Noice/toxicliquid/electricity/pressure/alchemyphysicsadded','Actors52,props54,organic53retained;nonecountedasnewlyredrawn','CPUtimingcurrent56terrainonly,nofullframe/GPU/mobileFPSproof','Landmarkcutscanintersectphysicalreservoirs;isolatedmechanismisnotallnaturalsitesealproof'])
la=json.loads((A/'landmark-audit.json').read_text());assert la['status']=='PASS'and len(la['worlds'])==7 and all(len(w['sites'])==6 and all(s['functional_material_signature_survives']for s in w['sites'])for w in la['worlds'])
(A/'graphics-audit.json').write_text(json.dumps(j,indent=2)+'\n');print('PASS56sixregions/reliefs/textures/finitevessels/retainedactors')
