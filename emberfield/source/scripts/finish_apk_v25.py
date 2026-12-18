#!/usr/bin/env python3
"""Publish verified0.25APK and identical ZIP fallback, without private signing material."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
import hashlib,json,shutil
R=Path(__file__).resolve().parents[1];A=R/'artifacts/v25';APK=R.parent/'EMBERFIELD-0.25.0.apk'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
r=json.loads((A/'apk-integrity.json').read_text());assert r['version_code']==26 and r['total_tests']==572 and r['signature_valid'] and r['packaged_native_matches_reproduced_compile_and_strip']
assert sha(APK)==r['apk_sha256']
review=json.loads((A/'manual-review.json').read_text());assert len(review['checked'])==32
for x in review['checked']:assert sha(R/'reports/v0.25'/x['file'])==x['sha256']
comparison=json.loads((A/'frame-comparison.json').read_text());assert len(comparison['checked'])==4
for x in comparison['checked']:assert x['after_magenta_like_pixels']<x['before_magenta_like_pixels']
text='''EMBERFIELD0.25.0 — установочный APK Android

Распакуйте ZIP и откройте EMBERFIELD-0.25.0.apk. Нужны Android8+/ARM64/Vulkan1.1.
Если Android спросит, разрешите установку из используемого источника.

Ставьте поверх0.24 без удаления игры. ID, development-сертификат и profilev4
прежние; versionCode26. Установка/обновление на реальном устройстве не испытаны.

Что изменено:
- Дружественный выстрел сталкивается с движущимся врагом в общий момент шага,
  а не с его конечной позицией. Исправлены пропуски/ложные попадания.
- Учитываются короткая жизнь снаряда, первая цель, телепорт и момент нового залпа.
- Перекрывающиеся числа врагов скрываются, а не суммируются. Настоящий урон и
  полный CombatStats от косметического отбора не меняются.
- Урон по герою в приоритете; вражеские числа не закрывают его силуэт.
- Округление/размер текста учитываются; частично обрезанные краями числа не рисуются.
- Сохранены все правки0.24и ранее.23пиксельных/шрифтовых/metadataфайла прежние,
  новых текстурных страниц и зависимостей нет. Это проход читаемости, не новые спрайты.

Проверено572тест:476sim+96game, строгий Clippy, fmt/assets.6исходных регрессий
коллизий и3отбора сначала падали. Есть f64oracle,512сцен настоящего grid и5полных
fixed-tick интеграций.32кадра — настоящие подготовленные Linux-окна, не Android.
Проверены подпись APK, CRC,16Kzipalign/ELF, DEX/JNI, ресурсы и отсутствие smoke-стендов.

Development/debug APK, не магазинная публикация. Нет проверки телефона/эмулятора,
физического обновления, touch/lifecycle/FPS/PSS/нагрева. Из-за исправления коллизий
исходы отдельных боёв могут измениться; глобальная replay-parity не заявляется.
'''
TMP=Path('/var/tmp/EMBERFIELD-0.25.0-APK.zip');ZIP=R.parent/TMP.name
with ZipFile(TMP,'w',ZIP_DEFLATED,compresslevel=6) as z:
 z.write(APK,APK.name);z.writestr('INSTALL.txt',text);z.writestr('SHA256SUMS',r['apk_sha256']+'  '+APK.name+'\n')
with ZipFile(TMP) as z:
 assert z.testzip() is None and len(z.namelist())==3
 assert hashlib.sha256(z.read(APK.name)).hexdigest()==r['apk_sha256']
shutil.copy2(TMP,ZIP);assert sha(ZIP)==sha(TMP)
r.update(zip_fallback=ZIP.name,zip_bytes=ZIP.stat().st_size,zip_sha256=sha(ZIP),zip_contains_identical_apk=True,reviewed_desktop_frames=32)
(A/'apk-integrity.json').write_text(json.dumps(r,ensure_ascii=False,indent=2)+'\n')
(R.parent/'EMBERFIELD-0.25.0-SHA256.txt').write_text(r['apk_sha256']+'  '+APK.name+'\n'+r['zip_sha256']+'  '+ZIP.name+'\n')
(R/'docs/ANDROID_0_25_RU.md').write_text(text+'\nAPK SHA256: '+r['apk_sha256']+'\nZIP SHA256: '+r['zip_sha256']+'\n')
p=R/'README_RU.md';old=p.read_text();p.write_text('''# EMBERFIELD0.25.0 — общая траектория и читаемый плотный бой

**Установочный файл:** `../EMBERFIELD-0.25.0.apk`.
Если загрузка APKблокируется: `../EMBERFIELD-0.25.0-APK.zip`, внутри тот же APK.

Дружественные выстрелы учитывают движение врага за тот же живой интервал,
короткий TTL, момент нового залпа и первую цель. Исправлены6воспроизведённых
регрессий. При ничьей времени выигрывает меньший ID. Телепорт не создаёт следа.

Числа урона отбираются по свободному месту: герой → критические → обычные.
Верхняя полоса HUDи нижние подсказки защищены от перекрытия числами.
Перекрывающиеся/обрезанные краями числа врагов скрываются, не закрывая героя.
Это не суммирование и не потеря настоящего урона: CombatStatsне редактируется.
Предел96событий прежний, отбор ограничен48прямоугольниками без нового heapбуфера.

572тестPASS:476sim+96game; Clippy-Dwarnings/fmt/assets;32подготовленных Linux-кадра.
Фактический APKпроверен по подписи/CRC/16KZIP+ELF/DEX/JNI/ресурсам/smoke-стендам/
116inputSHA.23пиксельных/шрифтовых/metadataфайла прежние; новых страниц нет.
Физическое устройство/эмулятор, установка/обновление/touch/lifecycle/FPS/PSS/нагрев
не проверены. APK debug, Android8+/ARM64/Vulkan1.1.

Версия0.25.0/versionCode26, прежние ID/development-сертификат/profilev4.
Ставить поверх0.24 без удаления. Предыдущий APKсохранён в `../EMBERFIELD-0.24.0-APK.zip`,
точный предыдущий исходник — `../EMBERFIELD-0.24.0-source.zip`.
[Разработка и границы](docs/DEVELOPMENT_0_25_RU.md), [установка](docs/ANDROID_0_25_RU.md),
`artifacts/v25/apk-integrity.json`.

**Ниже история0.24и ранее. Старые пути/числа не являются проверкой0.25.**

---

'''+old)
for name in ['NEXT_MOTION_RU.md','NEXT_REWARDS_RU.md']:
 p=R/name;s=p.read_text().replace('в APK0.23 и0.24','в APK0.23–0.25').replace('сборка —0.24.0','сборка —0.25.0').replace('docs/DEVELOPMENT_0_24_RU.md','docs/DEVELOPMENT_0_25_RU.md');p.write_text(s)
# Keep current files and the immediately previous APK in ZIP; archive older duplicates.
archive=Path('/var/tmp/ember-previous-downloads');archive.mkdir(exist_ok=True)
for name in ['EMBERFIELD-0.24.0.apk','EMBERFIELD-0.23.0-APK.zip']:
 p=R.parent/name
 if p.exists():
  dest=archive/name
  if dest.exists():assert sha(dest)==sha(p);p.unlink()
  else:shutil.move(str(p),str(dest))
jni=R/'android/app/src/main/jniLibs'
if jni.exists():
 dest=Path('/var/tmp/ember-v25-native-staging');assert not dest.exists();shutil.move(str(jni),str(dest))
names=['scripts/build_apk_v25.sh','scripts/check_apk_v25.py','scripts/capture_numbers_v25.py','scripts/compare_number_frames_v25.py','scripts/finish_apk_v25.py','docs/DEVELOPMENT_0_25_RU.md','docs/ANDROID_0_25_RU.md']
(A/'delivery-inputs.json').write_text(json.dumps({n:sha(R/n) for n in names},ensure_ascii=False,indent=2)+'\n')
print('PASS APK',APK.name,APK.stat().st_size,'bytes SHA256',r['apk_sha256'])
print('PASS ZIP',ZIP.name,ZIP.stat().st_size,'bytes SHA256',r['zip_sha256'])
