#!/usr/bin/env python3
"""Package the verified installable APK plus an identical ZIP fallback."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v24';APK=R.parent/'EMBERFIELD-0.24.0.apk'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
report=json.loads((A/'apk-integrity.json').read_text())
assert report['signature_valid'] and report['version_code']==25 and report['total_tests']==540
assert report['packaged_native_matches_reproduced_compile_and_strip']
assert sha(APK)==report['apk_sha256']
review=json.loads((A/'manual-review.json').read_text());assert len(review['checked'])==24
for x in review['checked']:assert sha(R/'reports/v0.24'/x['file'])==x['sha256']
text='''EMBERFIELD0.24.0 — установочный APK Android

Распакуйте ZIP и откройте EMBERFIELD-0.24.0.apk на телефоне.
Нужны Android8+, ARM64 и Vulkan1.1.
Если Android спросит, разрешите установку из используемого источника.

Ставьте поверх0.23, не удаляя игру. ID, development-сертификат и профильv4
прежние, versionCode повышен до25. Реальное обновление на телефоне не испытано.

Изменения:
- Безопасный рывок и неуязвимость кузницы больше не выглядят как ранение.
- Реальное попадание получает отдельные4пиксельных кадра и короткий мягкий tint.
- В reduced_flashes анимация сколов отключена; нет периодического мигания.
- Тихие бирюзовые уголки у ног показывают существующую неуязвимость.
- Урон по герою не теряет число при заполнении96мест событиями врагов.
- Число героя поднято над головой, выше вражеских чисел и с пиксельной тенью.
- Сохранены все исправления снарядов, сундуков и справки из0.23.

540тестов PASS:456sim+84game. Clippy/fmt/assets PASS. Подпись, APK CRC,
16Kzipalign, ELF, DEX/JNI, встроенные ресурсы и отсутствие smoke-стендов проверены.
24подготовленных Linux-кадра проверены; это не кадры с телефона.
112старых action-регионов попиксельно прежние,5новых в пустых местах прежней страницы.
Нет дополнительных текстурных страниц, но AndroidFPS/PSS/нагрев не измерялись.

Development/debug APK, не магазинная публикация. Нет проверки установки,
обновления, touch/lifecycle на телефоне/эмуляторе; без гарантии на любой аппарат.
'''
TMP=Path('/var/tmp/EMBERFIELD-0.24.0-APK.zip');ZIP=R.parent/TMP.name
with ZipFile(TMP,'w',ZIP_DEFLATED,compresslevel=6) as z:
 z.write(APK,APK.name);z.writestr('INSTALL.txt',text)
 z.writestr('SHA256SUMS',report['apk_sha256']+'  '+APK.name+'\n')
with ZipFile(TMP) as z:
 assert z.testzip() is None and len(z.namelist())==3
 assert hashlib.sha256(z.read(APK.name)).hexdigest()==report['apk_sha256']
shutil.copy2(TMP,ZIP)
assert sha(TMP)==sha(ZIP)
report.update(zip_fallback=ZIP.name,zip_bytes=ZIP.stat().st_size,zip_sha256=sha(ZIP),zip_contains_identical_apk=True,reviewed_desktop_frames=24)
(A/'apk-integrity.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.24.0-SHA256.txt').write_text(report['apk_sha256']+'  '+APK.name+'\n'+report['zip_sha256']+'  '+ZIP.name+'\n')
(R/'docs/ANDROID_0_24_RU.md').write_text(text+'\nAPK SHA256: '+report['apk_sha256']+'\nZIP SHA256: '+report['zip_sha256']+'\n')
p=R/'README_RU.md';s=p.read_text()
p.write_text('''# EMBERFIELD0.24.0 — попадание не равно неуязвимости

**APK:** `../EMBERFIELD-0.24.0.apk`; запасное скачивание:
`../EMBERFIELD-0.24.0-APK.zip` (внутри тот же APK).

Рывок/неуязвимость кузницы не запускают красное ранение. Настоящий урон получает
короткий приглушённый tint и4новых пиксельных кадра; reduced_flashes отключает
сколы и не использует мигание. Событие попадания по герою не теряется при полном
буфере96чисел, поднято над головой и выше прочих чисел, с пиксельной тенью.
При неуязвимости у ног спокойные бирюзовые уголки.

540тестов (456sim+84game), строгий Clippy, fmt/assets, фактический APK по подписи,
16Kzipalign/ELF/DEX/JNI/текущим встроенным ресурсам/smoke-стендам/inputSHA.
24подготовленных Linux-кадра проверены.5новых маленьких регионов в прежнем атласе,
112старых попиксельно прежние, текстурных страниц не добавлено.

Версия0.24.0/versionCode25; Android8+/ARM64/Vulkan1.1; прежние ID, development-ключ
и profilev4. Ставить поверх0.23 без удаления игры. APK debug. Физическое устройство,
эмулятор, обновление/touch/lifecycle/FPS/PSS/нагрев не проверены.
[Подробности](docs/DEVELOPMENT_0_24_RU.md), [установка](docs/ANDROID_0_24_RU.md),
`artifacts/v24/apk-integrity.json`. Прежний0.23APK сохранён в0.23APK.zip.

**Ниже история0.23 и ранее. Старые пути/числа — не проверка0.24.**

---

'''+s)
for name in ['NEXT_MOTION_RU.md','NEXT_REWARDS_RU.md']:
 p=R/name;s=p.read_text();p.write_text('> Историческая запись патча: изменения ниже уже вошли в APK0.23 и0.24.\n> Нынешняя сборка —0.24.0; см. README_RU.md и docs/DEVELOPMENT_0_24_RU.md.\n\n'+s)
# Keep persistent workspace under its128MB limit.0.23ZIP retains exactly its old APK;
# 0.22source ZIP remains. Older duplicate large downloads are retained in this sandbox.
archive=Path('/var/tmp/ember-previous-downloads');archive.mkdir(exist_ok=True)
for name in ['EMBERFIELD-0.23.0.apk','EMBERFIELD-0.22.0-complete.zip']:
 p=R.parent/name
 if p.exists():
  dest=archive/name
  if dest.exists():assert sha(dest)==sha(p);p.unlink()
  else:shutil.move(str(p),str(dest))
jni=R/'android/app/src/main/jniLibs'
if jni.exists():
 dest=Path('/var/tmp/ember-v24-native-staging');assert not dest.exists();shutil.move(str(jni),str(dest))
# Audit exact helper/authoring scripts as well as build inputs; never include signing material.
names=['scripts/art_hit_feedback.py','scripts/art_actions.py','scripts/check_assets.py','scripts/check_apk_v24.py','scripts/build_apk_v24.sh','scripts/capture_hit_feedback_v24.py','scripts/finish_apk_v24.py','docs/DEVELOPMENT_0_24_RU.md','docs/ANDROID_0_24_RU.md']
(A/'delivery-inputs.json').write_text(json.dumps({n:sha(R/n) for n in names},ensure_ascii=False,indent=2)+'\n')
print('PASS APK',APK.name,APK.stat().st_size,'bytes SHA256',report['apk_sha256'])
print('PASS ZIP',ZIP.name,ZIP.stat().st_size,'bytes SHA256',report['zip_sha256'])
