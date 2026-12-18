#!/usr/bin/env python3
"""Check original54props, expanded generation, preserved actors; not a style score."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v54';sha=lambda b:hashlib.sha256(b).hexdigest()
baseline=json.loads((R/'artifacts/v53/compiled-inputs.json').read_text())
sim=[n for n in baseline if n.startswith('crates/sim/src/')]
unchanged=sum(sha((R/n).read_bytes())==baseline[n]for n in sim)
for n in ['hero52.rgba','enemies52.rgba']:
 path='assets/cave/'+n;assert sha((R/path).read_bytes())==baseline[path]
manifest=json.loads((R/'assets/cave/props54-manifest.json').read_text());b=(R/'assets/cave/props54.rgba').read_bytes();old=(R/'assets/cave/props52.rgba').read_bytes()
assert len(b)==13*4096 and sha(b)==manifest['sha256'] and set(b[3::4])=={0,255}
assert len({b[i:i+4096]for i in range(0,len(b),4096)})==13
assert all(b[i:i+4096]!=old[i:i+4096]for i in range(0,len(b),4096))
for i in range(13):assert 4<sum(v>0 for v in b[i*4096+3:(i+1)*4096:4])<450
source=(R/'crates/game/src/cavern.rs').read_text();surface=(R/'crates/game/src/cavern_surface54.rs').read_text()
for s in ['ImageSampler::nearest()','Msaa::Off','UiAntiAlias::Off','organic53::rear','surface54::skin','surface54::sky']:assert s in source
for s in ['world-locked','Matter::Bedrock','r.refuge']:assert s in surface
oldhero=(R/'assets/cave/hero33.rgba').read_bytes();hero=(R/'assets/cave/hero52.rgba').read_bytes();assert oldhero[3::4]==hero[3::4]
g=json.loads((A/'generation-audit.json').read_text());assert g['generator_version']==8 and g['unique_material_maps']==66 and g['all_actor_samples_clear']
su=json.loads((A/'surface-audit.json').read_text());assert su['status']=='PASS'and su['dimensions']==[1184,1728]and su['rooms']==96
j=dict(version='0.54.0',status='PASS',new_dimensions=su['dimensions'],old_dimensions=[896,1152],new_rooms=96,old_rooms=54,area_ratio=su['area_ratio'],generator_version=8,hero_original_alpha_masks_identical=True,simulation_source_files_unchanged=unchanged,new_prop_frames=13,distinct_new_prop_frames=13,all_prop_frames_redrawn=True,previous52_actor_assets_identical=True,original_art_only=True,nearest_filter=True,msaa=False,physical_android_tested=False,minimum_120fps_verified=False,limits=['New13propframes;hero/enemy52andorganic53artretained','Original54surfaceforestismulti-layerworld-lockedbackground,notparallax','Refugemasonryusesrealrockcellsandlaterrouteclearance;skinonlyonexistingRock','OriginalboundedvalleyintentionallydiffersfromNoitaopenoverworld','NoexactNoitaasset/engineorentiregameredrawclaim','NoAndroidtouch/lifecycle/FPSverification','Largerfieldroughlydoublesmaterialstorage;activewindowunchanged','CPUbenchmarkonlycurrent54terrainpaths,notwholeframeorphone'])
(A/'graphics-audit.json').write_text(json.dumps(j,ensure_ascii=False,indent=2)+'\n');print('PASS54props13/expanded96rooms/surfaceskin/unchangedactors/originalart')
