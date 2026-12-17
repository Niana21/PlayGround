#!/usr/bin/env python3
"""After APK verification, make a ZIP download fallback without duplicating the raw APK in artifacts."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v23';APK=R.parent/'EMBERFIELD-0.23.0.apk'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
report=json.loads((A/'apk-integrity.json').read_text())
assert report['signature_valid'] and report['version_code']==24 and report['total_tests']==522
assert sha(APK)==report['apk_sha256']
text='''EMBERFIELD 0.23.0 — APK Android

В ZIP находится тот же APK, что передаётся отдельно. Распакуйте и откройте
EMBERFIELD-0.23.0.apk на телефоне. Нужны Android8+, ARM64 и Vulkan1.1.
Если Android спросит, разрешите установку приложений из используемого источника.

При наличии версии0.22 устанавливайте поверх неё, не удаляя приложение.
ID и development-сертификат прежние, versionCode повышен до24. Формат профиляv4
не менялся. Реальное обновление на физическом устройстве ещё не испытано.

Включены последние исправления движения снарядов, сохранение сундуков при лимите,
видимые стопки и исправленная справка всех шести эволюций.

Это development/debug APK, не магазинная публикация. Подпись/CRC/ABI/ELF/
16Kzipalign/текущие встроенные ресурсы и отсутствие тестовых стендов проверены.
522 теста:443sim+79game. Телефон/эмулятор, touch/lifecycle/FPS/PSS/нагрев не проверены.
'''
ZIP=R.parent/'EMBERFIELD-0.23.0-APK.zip'
with ZipFile(ZIP,'w',ZIP_DEFLATED,compresslevel=6) as z:
 z.write(APK,APK.name);z.writestr('INSTALL.txt',text)
 z.writestr('SHA256SUMS',report['apk_sha256']+'  '+APK.name+'\n')
with ZipFile(ZIP) as z:
 assert z.testzip() is None
 assert hashlib.sha256(z.read(APK.name)).hexdigest()==report['apk_sha256']
 assert len(z.namelist())==3
report.update(zip_fallback=ZIP.name,zip_bytes=ZIP.stat().st_size,zip_sha256=sha(ZIP),zip_contains_identical_apk=True)
(A/'apk-integrity.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.23.0-SHA256.txt').write_text(report['apk_sha256']+'  '+APK.name+'\n'+report['zip_sha256']+'  '+ZIP.name+'\n')
(R/'docs/ANDROID_0_23_RU.md').write_text(text+'\nAPK SHA256: '+report['apk_sha256']+'\nZIP SHA256: '+report['zip_sha256']+'\n')
p=R/'README_RU.md';s=p.read_text();i=s.index('# EMBERFIELD 0.22.0')
p.write_text('''# EMBERFIELD 0.23.0 — APK со всеми последними изменениями

**Установочный файл:** `../EMBERFIELD-0.23.0.apk`.
Если загрузка `.apk` блокируется: `../EMBERFIELD-0.23.0-APK.zip` содержит тот же APK.

Версия0.23.0 / versionCode24. Android8+ / ARM64 / Vulkan1.1. Прежние ID,
development-сертификат и profilev4. Устанавливать поверх старой версии без удаления.
Включены motion- и rewards-патчи, стопки сундуков и единая справка шести эволюций.

522теста PASS (443sim+79game), Clippy/fmt/assets; фактический APK проверен по подписи,
CRC/16Kzipalign/ELF/DEX/JNI/ресурсам/отсутствию smoke-стендов и точным inputSHA.
APK debug. Физический телефон/эмулятор, обновление, touch/lifecycle/FPS/PSS/нагрев
не проверены. См. `docs/ANDROID_0_23_RU.md`, `artifacts/v23/apk-integrity.json`.

**Ниже история0.22. Старые числа и ссылки не относятся к сборке0.23.**

---

'''+s[i:])
# This staging copy is ~50MB and is not a second deliverable. Keep only requested files persisted.
jni=R/'android/app/src/main/jniLibs'
if jni.exists():
 dest=Path('/var/tmp/ember-v23-native-staging')
 assert not dest.exists(),dest
 shutil.move(str(jni),str(dest))
print('PASS APK ready',APK.name,APK.stat().st_size,'bytes SHA256',report['apk_sha256'])
print('PASS ZIP fallback',ZIP.name,ZIP.stat().st_size,'bytes SHA256',report['zip_sha256'])
