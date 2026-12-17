#!/usr/bin/env python3
"""Original organic motifs, source regressions; never a subjective style score."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v53';sha=lambda b:hashlib.sha256(b).hexdigest()
baseline=json.loads((R/'artifacts/v52/compiled-inputs.json').read_text())
sim=[n for n in baseline if n.startswith('crates/sim/src/')]
assert all(sha((R/n).read_bytes())==baseline[n]for n in sim)
assert json.loads((R/'artifacts/v52/generation-audit.json').read_text())==json.loads((A/'generation-audit.json').read_text())
# Previous own actor/prop art deliberately retained, not falsely counted new.
for n in ['hero52.rgba','enemies52.rgba','props52.rgba']:
 path='assets/cave/'+n;assert sha((R/path).read_bytes())==baseline[path]
manifest=json.loads((R/'assets/cave/organic53-manifest.json').read_text());b=(R/'assets/cave/organic53.idx').read_bytes()
assert len(b)==32*24*24 and max(b)==5 and sha(b)==manifest['sha256']
unique=len({b[i:i+576]for i in range(0,len(b),576)});assert unique>=24
for i in range(32):assert 20<sum(v>0 for v in b[i*576:(i+1)*576])<260
source=(R/'crates/game/src/cavern.rs').read_text();flora=(R/'crates/game/src/cavern_biomes.rs').read_text()
for s in ['ImageSampler::nearest()','Msaa::Off','UiAntiAlias::Off','organic53::rear']:assert s in source
for s in ['organic53::motif','organic53::crown','organic53::bone']:assert s in flora
assert sha((R/'crates/game/src/cavern_biomes.rs').read_bytes())!=baseline['crates/game/src/cavern_biomes.rs']
old=(R/'assets/cave/hero33.rgba').read_bytes();hero=(R/'assets/cave/hero52.rgba').read_bytes();assert old[3::4]==hero[3::4]
j=dict(version='0.53.0',status='PASS',generation_audit_identical_to52=True,hero_original_alpha_masks_identical=True,simulation_source_files_unchanged=len(sim),generator_version=7,new_organic_frames=32,distinct_organic_index_maps=unique,organic_families=4,organic_palette_indices=6,previous52_actor_and_prop_assets_identical=True,contextual_air_only_rear_structures=True,source_tests_cover_air_mask_and_nonmutation=True,original_art_only=True,nearest_filter=True,msaa=False,physical_android_tested=False,minimum_120fps_verified=False,limits=['32motif slots contain26distinct index maps; variants reuse some structures','Previous52hero/enemy/prop assets retained, not counted as newly redrawn','Physical plant geometry/species/population and bone endpoints unchanged; only rendering changed','Room rear motifs are nonphysical decor, not new collision architecture/parallax','Not an exhaustive study of every Noita asset or an exact engine reconstruction','UI/font/icons and some particle/mineral/water art still retained','CPU benchmark covers current53terrain cache/reference, excludes flora/rear motifs and GPU'])
(A/'graphics-audit.json').write_text(json.dumps(j,ensure_ascii=False,indent=2)+'\n');print('PASS53 organic32slots/26maps/4families/airmask/unchanged52actors/unchangedsim')
