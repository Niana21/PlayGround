#!/usr/bin/env python3
"""Static compatibility and unchanged-art audit against exact delivered0.20.
Not a real Android upgrade or lifecycle test.
"""
from pathlib import Path
from zipfile import ZipFile
import hashlib,json
R=Path(__file__).resolve().parents[1];base=R.parent/'EMBERFIELD-0.20.0-source.zip'
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(base.read_bytes())=='e6d91413c2deaa1cc660f7934e6e667153b34a826fb9e793daf7c67c558ef157'
unchanged=['crates/sim/src/save.rs','crates/sim/src/content.rs','crates/sim/src/director.rs','crates/sim/src/stage.rs','crates/sim/src/world.rs','crates/sim/src/navigation.rs','crates/sim/src/remains.rs']
with ZipFile(base) as z:
 unchanged += [n.removeprefix('emberfield/') for n in z.namelist() if n.startswith('emberfield/android/app/src/main/java/')]
 for n in unchanged:assert z.read('emberfield/'+n)==(R/n).read_bytes(),n
 art=[n.removeprefix('emberfield/') for n in z.namelist() if n.startswith('emberfield/assets/') and '/i18n/' not in n]
 art += ['android/app/src/main/res/drawable/icon.png']
 for n in art:assert z.read('emberfield/'+n)==(R/n).read_bytes(),n
 old=z.read('emberfield/Cargo.lock').decode()
 for n in ['emberfield','emberfield-sim']:old=old.replace(f'name = "{n}"\nversion = "0.20.0"',f'name = "{n}"\nversion = "0.21.0"')
 assert old==(R/'Cargo.lock').read_text()
 old=z.read('emberfield/android/app/src/main/AndroidManifest.xml').decode().replace('Realms 0.20','Realms 0.21')
 assert old==(R/'android/app/src/main/AndroidManifest.xml').read_text()
 old=z.read('emberfield/android/app/build.gradle').decode().replace('versionCode 21','versionCode 22').replace("versionName '0.20.0'","versionName '0.21.0'")
 assert old==(R/'android/app/build.gradle').read_text()
report=dict(version='0.21.0',baseline_source_sha256=sha(base.read_bytes()),unchanged_source={n:sha((R/n).read_bytes()) for n in unchanged},unchanged_art={n:sha((R/n).read_bytes()) for n in art},save_schema_unchanged=True,profile_version=4,cargo_lock_only_own_versions=True,manifest_only_label=True,gradle_only_versions=True,physical_android_upgrade_tested=False)
(R/'artifacts/compatibility-v21.json').write_text(json.dumps(report,indent=2)+'\n')
print('PASS profilev4/save/Java/maps/terrain/atlases/font unchanged; dependency graph unchanged; manifest onlylabel; Gradle onlyversions; physical update NOT tested.')
