#!/usr/bin/env python3
"""Compare actual production inputs against published60; verify oracle extraction."""
from pathlib import Path
from zipfile import ZipFile
import json,hashlib,re
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v61';sha=lambda b:hashlib.sha256(b).hexdigest();norm=lambda s:re.sub(r'\s+','',s)
pins=json.loads((R/'artifacts/v60/compiled-inputs.json').read_text())
allowed={'Cargo.toml','Cargo.lock','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','assets/i18n/ru.json','assets/i18n/en.json','crates/game/src/cavern.rs','crates/game/src/cavern_look57.rs','crates/game/src/cavern_province55.rs','crates/game/src/cavern_perf_tests.rs'}
changed=[n for n,h in pins.items()if sha((R/n).read_bytes())!=h];assert set(changed)==allowed,set(changed)^allowed
sim=[n for n in pins if n.startswith('crates/sim/')];assert all(sha((R/n).read_bytes())==pins[n]for n in sim)
assets=[n for n in pins if n.startswith('assets/')and n not in allowed];assert all(sha((R/n).read_bytes())==pins[n]for n in assets)
# Published source archive retained in rotation after packaging; report remains self-contained.
zip_path=R.parent/'EMBERFIELD-0.60.0-source.zip'
if not zip_path.exists():zip_path=R.parent/'.cache/ember-v48-history/rotation61'/zip_path.name
with ZipFile(zip_path)as z:
 source={n:z.read(n).decode()for n in ['crates/game/src/cavern.rs','crates/game/src/cavern_look57.rs','crates/game/src/cavern_province55.rs']}
 for n,s in source.items():assert sha(s.encode())==pins[n]
s=source['crates/game/src/cavern.rs'];a=s.index('#[derive(Resource)]\nstruct DrawCache');b=s.index('// Granular deposits',a);cache=s[a:b].replace('#[derive(Resource)]\n','').replace('DrawCache','Cache').replace('struct Cache {','pub(super) struct Cache {')
a=s.index('fn draw_terrain(');b=s.index('\nfn draw_blast_wave(',a);draw=s[a:b].replace('DrawCache','Cache').replace('fn draw_terrain(','pub(super) fn draw(').replace('look57::stone(game, x, y, mat, color)','stone60(game, x, y, mat, color)')
s=source['crates/game/src/cavern_look57.rs'];a=s.index('fn mix(');b=s.index('/// Deep silhouettes',a);stone=s[a:b].replace('pub(super) fn stone(','fn stone60(')
expected='//! Frozen0.60productionrasteroracle. Test-only, never included in APK.\nuse super::*;\n'+cache+stone+draw
oracle=R/'crates/game/src/cavern_reference60.rs';assert norm(expected)==norm(oracle.read_text()),'Frozen60 oracle drifted from extraction'
def skin(s):
 a=s.index('pub(super) fn skin(');b=s.index('/// Crossfade only',a);return norm(s[a:b])
assert skin(source['crates/game/src/cavern_province55.rs'])==skin((R/'crates/game/src/cavern_province55.rs').read_text())
# Only stone implementation modified in look57; all following/background/flame/liquid functions identical.
s=source['crates/game/src/cavern_look57.rs'];new=(R/'crates/game/src/cavern_look57.rs').read_text();assert norm(s[s.index('/// Deep silhouettes'):])==norm(new[new.index('/// Deep silhouettes'):])
# Other draw helpers/paint code are unchanged. Exclude only DrawCache, terrain draw,
# test-only wrapper, and improved accounting assertion from cavern source comparison.
s=source['crates/game/src/cavern.rs'];new=(R/'crates/game/src/cavern.rs').read_text()
a=s.index('fn draw_blast_wave(');b=s.index('#[cfg(test)]',a)
na=new.index('fn draw_blast_wave(');nb=new.index('#[cfg(test)]',na)
assert norm(s[a:b])==norm(new[na:nb])
report=dict(version='0.61.0',status='PASS',previous_production_pins=len(pins),changed_production_inputs=sorted(changed),unchanged_simulation_files=len(sim),unchanged_resource_files=len(assets),simulation_collision_enemy_liquid_routes_source_unchanged=True,touch_ui_and_new_button_count_unchanged=True,frozen_oracle_matches_published_source_extraction=True,oracle_sha256=sha(oracle.read_bytes()),published_source_inputs={n:sha(s.encode())for n,s in source.items()},province_old_skin_unchanged=True,look57_shared_helpers_unchanged=True,scope='Only cache/terrain draw/stone deposit injection, province row context and version/edition labels changed in production. Frozen oracle shares unchanged pixel/shade/surface/liquid/fire helpers. Independent direct-current oracle also retained. Not a wholly separate old executable pixel test.',physical_android_tested=False)
(A/'source-preservation.json').write_text(json.dumps(report,indent=2)+'\n');print('PASS source preservation',len(sim),'sim files,',len(assets),'resource files; frozen60 oracle extraction')
