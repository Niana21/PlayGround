# Release scaffolding, no blanket substitutions across dependency versions.
from pathlib import Path
R=Path(__file__).resolve().parents[1]
for file in ['Cargo.toml','android/app/build.gradle','android/app/src/main/AndroidManifest.xml','scripts/android.sh','scripts/generate_art.py','scripts/capture_maps.py','scripts/capture_combat.py','scripts/capture_effects.py','scripts/capture_treasure.py','scripts/capture_heroes.py','scripts/check_map_captures.py']:
 p=R/file
 if not p.exists():continue
 s=p.read_text().replace('0.18.0','0.19.0').replace('v0.18','v0.19')
 if file.endswith('build.gradle'):s=s.replace('versionCode 19','versionCode 20')
 if file.endswith('AndroidManifest.xml'):s=s.replace('Realms 0.18','Realms 0.19')
 if '/capture_' in file:s=s.replace('v18','v19')
 p.write_text(s)
p=R/'Cargo.lock';s=p.read_text()
for n in ['emberfield','emberfield-sim']:
 s=s.replace(f'name = "{n}"\nversion = "0.18.0"',f'name = "{n}"\nversion = "0.19.0"')
p.write_text(s)
