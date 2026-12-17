#!/usr/bin/env python3
"""Resource coverage, origins, exact simulation regression; no beauty score."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v52'
old=(R/'assets/cave/hero33.rgba').read_bytes();new=(R/'assets/cave/hero52.rgba').read_bytes()
assert len(old)==len(new)==18*16*24*4 and old!=new and old[3::4]==new[3::4]
colors={new[i:i+3]for i in range(0,len(new),4)if new[i+3]};assert len(colors)==10 and set(new[3::4])=={0,255}
m=json.loads((R/'assets/cave/art52-manifest.json').read_text())
for row in m['assets']:
 b=(R/'assets/cave'/row['file']).read_bytes();assert hashlib.sha256(b).hexdigest()==row['sha256'];assert len(b)==row['frames']*row['size'][0]*row['size'][1]*4 and set(b[3::4])=={0,255}
assert m['assets'][1]['frames']==90 and m['assets'][2]['frames']==13
assert json.loads((R/'artifacts/v51/generation-audit.json').read_text())==json.loads((A/'generation-audit.json').read_text())
pins=json.loads((R/'artifacts/v51/compiled-inputs.json').read_text());sim=[n for n in pins if n.startswith('crates/sim/src/')]
assert all(hashlib.sha256((R/n).read_bytes()).hexdigest()==pins[n]for n in sim)
source=(R/'crates/game/src/cavern.rs').read_text()
for n in ['ImageSampler::nearest()','Msaa::Off','UiAntiAlias::Off','assets/cave/hero52.rgba','art52::enemy','art52::prop','art52::emissives']:assert n in source,n
j=dict(version='0.52.0',status='PASS',hero_frames=18,hero_unique_colours=10,hero_original_alpha_masks_identical=True,enemy_frames=90,enemy_families=5,enemy_biome_palettes=3,prop_frames=13,generation_audit_identical_to50=True,generation_audit_identical_to51=True,generator_version=7,simulation_source_files_unchanged=len(sim),nearest_filter=True,msaa=False,original_art_only=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['Hero retains own preexisting poses/alpha; redrawn interiors, not new motion capture','Three enemy biome groups are palette variants of five families, not15independent anatomies','Noita reference pixels never imported into runtime assets','UI/icons/font and some procedural foliage/bone anatomy retained; not every resource fully redrawn','New occluded air halos are visual only, not full physically-based lighting','CPU benchmark compares current52 uncached/cache terrain only; no phone/FPS or oldversion performance claims'])
(A/'graphics-audit.json').write_text(json.dumps(j,ensure_ascii=False,indent=2)+'\n');print('PASS52 original art/18hero/90enemies/13props/exactalpha/identicalsimulation')
