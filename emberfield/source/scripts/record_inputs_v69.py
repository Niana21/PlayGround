#!/usr/bin/env python3
"""Pin actual production source/assets/build inputs, excluding generated files/secrets."""
from pathlib import Path
import hashlib,json
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v69'
files=[]
for tree in ['crates','assets','android/app/src/main/java','android/app/src/main/res','android/gradle']:
 files += [p for p in (R/tree).rglob('*') if p.is_file() and '__pycache__'not in p.parts]
for n in ['Cargo.toml','Cargo.lock','.cargo/config.toml','android/app/src/main/AndroidManifest.xml','android/app/build.gradle','android/build.gradle','android/settings.gradle','android/gradle.properties','android/gradlew','android/gradlew.bat']:
 files.append(R/n)
pins={str(p.relative_to(R)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(files))}
assert not any(n.endswith(('.p12','.key','.pem','.so')) for n in pins)
(A/'compiled-inputs.json').write_text(json.dumps(pins,indent=2)+'\n')
print('PASS recorded compilation inputs',len(pins))
