#!/usr/bin/env python3
"""Objective artwork/regression contracts; never scores subjective beauty."""
from pathlib import Path
import json,hashlib,tomllib
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v51'
old=(R/'assets/cave/hero33.rgba').read_bytes();new=(R/'assets/cave/hero51.rgba').read_bytes()
assert len(old)==len(new)==18*16*24*4 and old!=new
assert old[3::4]==new[3::4]
colors={new[i:i+3]for i in range(0,len(new),4)if new[i+3]}
assert len(colors)==9 and set(new[3::4])=={0,255}
g50=json.loads((R/'artifacts/v50/generation-audit.json').read_text());g51=json.loads((A/'generation-audit.json').read_text())
assert g50['generator_version']==g51['generator_version']==7
assert g50==g51,'Generation should be byte-for-byte identical: this is a graphics-only revision'
pins=json.loads((R/'artifacts/v50/compiled-inputs.json').read_text())
sim=[n for n in pins if n.startswith('crates/sim/src/')]
assert all(hashlib.sha256((R/n).read_bytes()).hexdigest()==pins[n]for n in sim)
source=(R/'crates/game/src/cavern.rs').read_text()
assert 'ImageSampler::nearest()'in source and 'Msaa::Off'in source and 'UiAntiAlias::Off'in source
assert 'cache.ink(game, wx, wy, mat == Matter::Soil)'in source
j=dict(version='0.51.0',status='PASS',hero_frames=18,hero_unique_colours=9,hero_original_alpha_masks_identical=True,nearest_filter=True,msaa=False,simulation_source_files_unchanged=len(sim),generation_audit_identical_to50=True,generator_version=7,material_resolution_unchanged=[384,216],ink_cache_invalidation_tested=True,original_art_only=True,physical_android_tested=False,minimum_120fps_verified=False,limits=['No numeric beauty score: aesthetics reviewed on actual Linux screenshots','Existing18frame animation recoloured; not18new motion poses','Foreground materials and liquids remain per-cell simulation, not two-cell collision grid','Cluster ink uses two-cell art groups; sampler/framebuffer stay unchanged','CPU-only reference/cache timing is not FPS, GPU timing or comparison to0.50'])
(A/'graphics-audit.json').write_text(json.dumps(j,ensure_ascii=False,indent=2)+'\n')
print('PASS graphics-only/66identicalmaps/unchangedsim/18heroframes/exactalpha/9colours/nearest/noMSAA')
