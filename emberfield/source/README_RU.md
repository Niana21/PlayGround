# Emberfield 0.77.0 — «Факт и следствие»

**30 содержательных изменений рабочего кода** относительно поставленной 0.76.0. Android code78, генератор 14. Это комплексный этап по связям симуляции/изображения, не заявление, что найдены все возможные ошибки. Тесты, документация, версия и прежние 32 пункта не входят в 30.

## Файлы и доказательства

- `EMBERFIELD-0.77.0.apk` — отдельный APK, Android8+/ARM64/Vulkan1.1, development/debug.
- `emberfield77-source.zip` — исходники/assets/тесты/проверки, **без копии APK внутри**.
- `START_HERE.html` — автономный обзор с настоящими кадрами и контролируемым renderer comparison.
- `docs/RELEASE-0.77-RU.md` — все 30 причин/изменений/проверок, CPU и ограничения.
- `docs/CROSS-SYSTEM-SOURCE-AUDIT-77-RU.md` — пять прочитанных документов Noita и матрица «декларация→наш код→граница достоверности».
- `artifacts/v77/feature-ledger.json`, `release-audit.json`, `apk-integrity.json`, `compiled-inputs.json` — машинные доказательства. `delivery.json` создаётся рядом с пакетом после ZIP-проверки, не внутри архива.

## Главное

Исправлены wet/oil status, flash при stagger, recovery sleeping-врагов, последний реальный thrust tick, резерв воды при смешанном сливе, расходящиеся cast/spawn origins, закрытые диагональные углы, клип колбы и glyphs неподвижного shot.

Событие теперь хранит материал и скорость контакта, важные cues защищены от вытеснения пылью. Пыль, всплеск и Land читают записанные физические факты; motes и cosmetic branches проверяют стену, не добавляя массу/тепло/урон. Новые оригинальные Rise/Fall позы, согласованное вращение payload heads, отдельные Cast/Hit/Damage/Cache/Seal/Rest формы и полное lifetime исчезновение.

**1416 пройдено / 0 ошибок**,19 специальных тестов ignored по умолчанию; light CPU/sequence и новый objects benchmark запускаются отдельно.330 SHA-входов сборки.14 первичных контрактов на старой 0.76:13 FAIL/1 PASS; прошедший death-контроль не объявлен багом. Ошибка изоляции Quiet/Land теста и ложный baseline cache-run обнаружены, исправлены/отброшены и описаны, не засчитаны улучшениями.

Frozen0.60 terrain oracle и допуски не переписаны.66 generation maps совпадают с 0.76;8/8 основных input-маршрутов Escaped. Все прежние successful natural/seam cases сохранены по seed/точной геометрии. Расширенный 3000-тиковый пилот прежний, его результаты не выдаются за новое улучшение. Симуляционные исходники намеренно изменены.

41 реальный кадр Linux-клиента и дополнительные подготовленные renderer fixtures — не physicalAndroid доказательство. UI-target assertions проверяют соответствующие кнопки малых viewport, не все возможные экраны/устройства. CPU:3 чередующиеся пары объектного слоя и 9 пар Cave.step. Это не полный кадр/GPU/телефон/FPS; все числа, включая удорожание, в RELEASE-0.77.

## Управление

A/D — шаг; Space/W — тяга; мышь — прицел/действие;1–3/Q/E — жезл;G/F — набор/слив;B — сосуд;K — толчок;T — локальная проба;V — собственная метка;J — летопись;Tab — руны;M — атлас;Esc — пауза/назад. Z/X/C — быстрый выбор рун у верстака. Телефон: два стика и экранные действия; физические касания не проверены.

## Установка и ограничения

APK development/debug, не магазинная production-сборка. Прежние applicationID и development certificate; подпись, CRC, 16 KBZIP/ELF и compile+strip соответствие проверены. **Установка/обновление на physicalAndroid или эмуляторе не проверены.** Не удаляйте старую установку лишь ради попытки обновления без понимания потери данных.

Забег/журнал/настройки **не сохраняются на диск**. Меню замораживает текущий мир в памяти; перенос этажа существует только в текущем процессе. Нет нового аудиобэкенда, whole-world material solver, неограниченного overworld, полной истории каждого projectile bounce или Noita animation stack.

**Точная Noita-parity не доказана**: публичные декларации не раскрывают закрытый native engine. Наши assets/банки/коэффициенты оригинальные. Косметические события не создают реальные клетки или урон. Нет Android FPS/thermal/PSS/multitouch/lifecycle доказательства.

Проблема скачивания прежних сборок не объявлена решённой: локальная целостность APK не доказывает получение пользователем.

## Воспроизведение

Rust workspace: `cargo test --locked --workspace --all-targets`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`.

Полный прогон: `scripts/validate_v77.sh`; использованы offline dependency caches. Android: JDK/SDK/NDK/Gradle dependencies и development-keystore; `scripts/build_apk_v77.sh` читает `ANDROID_HOME`, `JAVA_HOME`, `EMBERFIELD_DEBUG_KEYSTORE`. Ключ, SDK/NDK, caches и промежуточные.so не включены. Другой ключ не воспроизводит сертификат приложенного APK.

`check_apk_v77.py` — подписанный APK; `audit_release_v77.py` — evidence gate; `finish_v77.py` — source-only ZIP, CRC/manifest/pins/snapshotbudget. В ZIP есть SOURCE_SHA256 SUMS и APK_SHA256 SUMS. Скрипты используют рабочие `/var/tmp/ember-v33-target`, SDK/NDK и Xvfb; на другой машине требуется настройка путей/зависимостей.

`artifacts/v77/baseline76-source.zip` сохраняет все 326 производственных входов 0.76, проверенные до правок. Для `scripts/bench_v77.py` распаковать в `/var/tmp/ember77-baseline`, скопировать общий `cavern_object77_bench.rs` и подключить его только под cfg(test) — точная проверяемая добавка указана в скрипте. Не переиспользуйте same-version Cargo binary без подтверждения пересборки: исходные SHA и executable SHA важнее надписи Fresh. Производительность измеряется после завершения сборок и клиентов.

Исторические логи обратимо сжаты, индексы находятся в artifacts. Старые скрипты могут требовать извлечения архивных доказательств и кадров старых пакетов. Предыдущие выпуски описаны в RELEASE-0.75/0.76, не зачтены повторно.


Подробные ранние логи: `artifacts/v77/audit-verbose-logs.zip`; SHA/восстановление: `artifacts/v77/audit-log-index.json`. Сжатие обратимо, исходные FAIL-доказательства не удалены.
