# Проверка EMBERFIELD0.8.0 · Книга уголька

Дата:2026-12-07,локальнаядата сессии. Rust1.90/Bevy0.17.3/Linuxx86_64. Это продолжение0.7,тот жеAndroidID/ключ; схема профиляv4сохранена. Исторические протоколы0.7/0.6.1/0.6 лежат отдельно, их результаты не подменяют новую проверку устройства.

## Основание изменений

`VAMPIRE_SURVIVORS_STUDY_RU.md` — подробный разбор12страниц: level-up,inventory,experience,evolution,treasure,enemies/stagepressure,Arcanas,Relics,Grimoire,Mapи различияForest/Library. Источники и выводы отделены от фактически реализованного. Чужие спрайты/музыка/карты не извлекались. Я не запускал оригинал и не декомпилировал его; субагентов в доступных инструментах нет.

## Реализация0.8

- `crates/sim/src/builds.rs`: ранги по всем14веткам; до5выборов пассива/6пассивных слотов; отдельно от hero/forge bonuses. Все6прежних оружейных систем доступны. Итоговые caps действуют до/после ранга; capped/no-op/banned варианты не предлагаются. Maxed-пул выдаёт Mend30HP/Salvage3runembers, не пустой выбор.
- На чётном уровне один eligible owned вариант гарантирован, остальные случайны без повторений. Это наша адаптация, не точная формула VS.3reroll/2banishсохранены;2skipс возвратом20%xp_neededи0,5сinvuln. Все проверки фаз/зарядов проходят до мутации.
- Сундуки дают1/3/5наград с75/20/5%через отдельный seed+номерhash. Взятые ранги повышаются, новые предметы не добавляются. При отсутствии eligible owned-рангов каждый приз даёт3уголька в runbonus.15HPсохранены, XP-уровень убран. Нет обязательной слот-анимации/магазина/паузы боя.
-4эволюции хранятся явно. Только новый сундук после готового рецепта, не более одной формы/сундук, условия проверяются до обычных рангов этого сундука. Старый сундук не открывает будущее оружие. Активная форма не теряется от последующего изменения стата. Порядок при нескольких готовых: Eclipse→Supernova→Winter→Inferno. Banishоружейной ветки блокирует её эволюцию.
- Recipe thresholds сохранены: клинкиV/магнит118;новаV/damage1,6;лёдV/regen0,5;пламяV/crit15%.Все4теперь требуют новый сундук. Прежние attack-effects сохранены.
- Runbonus выплачивается только через существующее idempotent result-settlement, не при отказе от забега. Профильv4/старые migration-тесты не изменены ради нового поля сохранения: ранги/эволюции/журнал относятся только к текущему несохраняемому забегу.
- `Screen::Build`: книга рангов/реальных статов/рецептов/статусов/последнего сундука. Pause→BuildилиB. Back→Paused, Resumeявно. Открытыйlevel-up сохраняется. Покупки/рывок в книге не работают.
- HUDкомпас:≤32lootи25районов×2кандидата; сундук приоритетнее, иначеunusedaltar,приHP<50%такжеsupply. Не pathfinding: стрелка прямого направления, не безопасный путь; сосуд не гарантирует лечение.
-16оригинальных pixel icons +12кадров green/redXP. Пороги3–9/≥10, ценный кристалл крупнее.572atlas cells2048×1728 (13,5МиБRGBA),без новой texture page. RU/EN275ключей. Pixel-grid2×2,четыреalpha уровня и bitmap-outlinefont сохранены.
- Приlootcap32 наградный сундук заменяет обычный расходник, но не другой сундук; полностью занятый32сундуками пул остаётся capped. Алтарь не расходуется при полном пуле.

## Сохранённые гарантии

Адаптивный полноэкранный nearest-конвейер0.7, Androidimmersive/cutout-safe-insets, внеэкранный спавн по фактическому обзору,8разныхбиомов/3героя,тайникирывком,RU/EN. После смерти каждого существа3–4куска плоти/костей, герой И живые враги расталкивают,768oldest-recycle/no-short-TTL. Settled-wall optimization, bounded actor/projectile/FX pools остаются.

## Автоматические проверки

Итоговые журналы текущего прогона:
- `artifacts/tests-v8.log`:workspace/all-targets/offline/locked. Добавлено35buildcraft-tests и5frontend-tests к206прежним. Старые тесты автоматических эволюций/XPсундуков осознанно обновлены под новые правила, не удалены.
- `clippy-v8.log`:строгийworkspace/all-targets `-D warnings`.
- `fmt-v8.log`:cargo fmt --check.
- `build-desktop-v8.log`:финальная debugGUIсборка.
- `assets-v8.log`:275каталоговключей/placeholder/glyphcoverage,572cells,39enemyclips,8terrain/previewpairs,16buildicons/12gemframes,2×2pixels/alpha/fontcontours.
- `art-repro-v8.log`:повторная генерация20PNG/JSON/TTFфайла,включаяAndroidlauncher. Воспроизводимость относится к установленным Pillow/fonttools, не любым версиям.

Новые тесты покрывают6slots/ranks/forge-isolation,caps/noops,owned-choices/unique-choices,mend/salvagefallback,skipcharges/XP/invuln,banishдлясундуков,tiers/determinism/ownership,порядокэволюций/до-и-после-сундука/stability,settlement,guidepriority/negative-coordinates/8biomes/exhaustion,full-loot-altar/elitechestpriority/cap. Frontend:пауза/возврат/сохранениевыбора/skipcontext/запретпокупкииdash.

## Runtime-проверка

`reports/v0.8/` — кадры реального desktop-процесса на softwareVulkan/Xvfb, не отрисованные концепты. Проверены карточкиRU,иконки/ранги/синергии,книгаRU/EN,переходыBuild→Pause→Settings/Resume,skip,notificationэволюции,компас,компактный960×540и20:9. В первом варианте книги низ обрезался: уменьшены отступы/высоты внутренних строк, повторный компактный кадр подтверждает доступность всей кнопки. Книга скрывает фоновые HUD-надписи,но сохраняет мир за затемнением.

Smoke-сцена `EMBERFIELD_SMOKE_BUILD` ускоренно выдаёт несколько допустимых рангов,1000HP,сундук на старте иXPдлявыбора; периодические спавны/босс отключены. Это проверка фактического reward/recipe/UIpath, не обычный старт и не доказательство баланса. Встроенный release-profileAndroidне содержит smoke-hooks — это проверяет checker.

## CPU stress

Финальный wide-прогон восьми карт сохраняется в `artifacts/stress-wide-v8.log`:release,5игровыхминут/биом,30Гц,1066×360half-view. Инварианты finite/caps проверяются самимsimcheck. Герой бессмертен,усиленныйарсенал/автоматическийвыбор; это не обычный баланс и **не AndroidFPS**. Не сравнивать с прошлыми таймингами как с controlledbenchmark: нагрузка общей среды менялась.

## Android/пакеты

APK/AABпроверяются `scripts/check_android.py`:подпись,CRC,version0.8.0/code9/label,ARM64/landscape/resizeable,DEXGameActivity/JNIinsets,все4ELFLOAD≥0x4000,ZIP16КБ,совпадениеnativeAPK/AAB,актуальныеPNG/font,отсутствиеdesktop-smoke. AABunsigned.

Нативная сборка: `build-android-v8-first.log`. Первый Gradle-проход768МБ/2workersв2ГБсредепопалвдавлениепамяти при одновременнойsoftwareGUIпроверке и был остановлен. Финальная упаковка выполняется безGUI,с384МБheap/256МБmaxmetaspace/1worker; это закреплено вgradle.properties. Лог финала — `build-android-v8.log`,проверка — `check-android-v8.log`/`package-integrity-v8.json`. Ошибка среды не выдаётся за доказанную проблему памяти игры на телефоне.

ID`org.emberfield.prototype.remains`,тот жеcertSHA256 `6afc39f2780cf7ef46cd89fd229d6c23b4a2df8a5044503ba54c409f0edc8c1b`. **Ставить поверх0.7или0.6.1 без удаления**,чтобы не стиратьprivateпрофиль.0.6/0.5/0.4отдельныеID/ключи,автоматическогоимпортанет. Developmentключ не архивируется. API26+/Android8+,ARM64,Vulkan1.1,target36;debugAPK,unsignedAABне магазиннаяпоставка.

ZIPsource/completeпроверяет независимый `verify_package.py`:CRC/безопасныеуникальныепути/всеSHA256противдерева/отсутствиеSDK,build,caches,ключей. Внешнийфинальныйотчёт — `EMBERFIELD-0.8.0-PACKAGE-REPORT.txt`.

## Границы утверждений

Нет физическогоAndroidтелефона/эмулятора/мультитача,аппаратноговыреза/gesture/lifecycletesting,FPS/PSS/нагрева/батареи/16КБruntime.80%покрытиене подтверждено. Нельзя считать установку успешно обновившей пользовательский профиль до проверки на его устройстве: сейчас подтверждены совместимыеID/сертификат/кодверсии.

Нет звука/музыки,восстановлениянезавершённогозабега,глобальногоnavmesh/A*,уникальнойбесконечнойкарты,физикижидкостей,аркан/реликвий/новогоminimum-populationdirector. Районыпериодические,плотныегруппымогутзадерживатьсяустен. Все35новыхправил не заменяют естественных5минпрохождений каждымгероем/картой. Планаппаратнойприёмки — QA_PLAN_RU.md;следующие системныеэтапы — VAMPIRE_SURVIVORS_STUDY_RU.md.
