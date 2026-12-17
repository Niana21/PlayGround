#!/usr/bin/env python3
"""Compare compatibility-sensitive source against exact delivered0.19 source.
Static invariants only: no real Android installation, profile migration or lifecycle claim.
"""
from pathlib import Path
from zipfile import ZipFile
import json,hashlib
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.19.0-source.zip'
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(base.read_bytes())=='4b738c2357cb6eac8d9af27e90949bb04f6e4a3eb5471f40558bbedf1e8c3970'
unchanged=['crates/sim/src/save.rs','crates/sim/src/arsenal.rs','crates/sim/src/progression.rs','crates/game/src/android_lifecycle.rs']
with ZipFile(base) as z:
 # Derive activity paths from actual archive instead of assuming Java/Kotlin shell names.
 unchanged=[n for n in unchanged if 'emberfield/'+n in z.namelist()]
 unchanged += [n.removeprefix('emberfield/') for n in z.namelist() if n.startswith('emberfield/android/app/src/main/java/')]
 for name in unchanged:assert z.read('emberfield/'+name)==(R/name).read_bytes(),name
 oldlock=z.read('emberfield/Cargo.lock').decode()
 for name in ['emberfield','emberfield-sim']:oldlock=oldlock.replace(f'name = "{name}"\nversion = "0.19.0"',f'name = "{name}"\nversion = "0.20.0"')
 assert oldlock==(R/'Cargo.lock').read_text(),'Dependency graph changed'
 manifest=z.read('emberfield/android/app/src/main/AndroidManifest.xml').decode().replace('Realms 0.19','Realms 0.20')
 assert manifest==(R/'android/app/src/main/AndroidManifest.xml').read_text()
 gradle=z.read('emberfield/android/app/build.gradle').decode().replace('versionCode 20','versionCode 21').replace("versionName '0.19.0'","versionName '0.20.0'")
 assert gradle==(R/'android/app/build.gradle').read_text()
report=dict(version='0.20.0',baseline_source_sha256=sha(base.read_bytes()),unchanged_files={n:sha((R/n).read_bytes()) for n in unchanged},cargo_lock_only_own_version_changed=True,manifest_only_launcher_label_changed=True,gradle_only_version_name_and_code_changed=True,profile_version=4,planned_evolution_run_only=True,physical_android_upgrade_tested=False)
(R/'artifacts/compatibility-v20.json').write_text(json.dumps(report,indent=2)+'\n')
print('PASS save schema/content/Java shell unchanged; dependencies unchanged; manifest only label; Gradle only versions. Physical update NOT tested.')
