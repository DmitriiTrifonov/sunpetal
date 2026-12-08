# Нативный звук (K-231, Э7)

Флаг `SUNPETAL_NATIVE_SOUND=1` (входит в зонтик `SUNPETAL_NATIVE=1`) или список ключей через запятую для бисекции. Код: `crates/sunpetal-runtime/src/nativesound.rs`.

## Э7.1 Разведка подсистемы звука (2026-12-07)

Измерено по сгенерированному C (`generated/recomp/p_arm9_006/007/012/013/015.c`), `build/ndskit/arm9_seg0.bin`, инвентаризации Э1.1 (`docs/native-engine-inventory.csv`) и рантайму (`nds/sound.rs`, `sunpetal-app/src/audio.rs`).

### Четыре слоя звука DS

1. **Команды сценария (5 оставшихся в ARM, 224 строки C + 2 тонкие в `nativethin.rs`):**
   - `<PLAYSE>` (`0x020481A4`, 35 стр.): слот 1..3 (`0x02075B6C`, шаг 12; сохраняемые ID в `0x02075A40` и `0x020994C2`) или общий слот (`0x02075A90`); вызывает `0x020569E0` (стоп) и `0x02056774` (старт SE).
   - `<PLAYBGM>` (`0x02048200`, 35 стр.): `id >= 0` → `0x02025C18(id)`; `id == -1` → `0x02025BA8(0, 15)` (стоп с фейдом 15 кадров); `id == -2` → `0x02025C04()` (восстановить BGM карты); `id == -3` → `0x02025BA8(0, 0)` + `0x0204DC50(0)` (мгновенный стоп + сброс звуковой кучи BGM).
   - `<LOAD_POEM_SE>` (`0x0204A544`, 44 стр.): выгрузка/загрузка группы SE (`0x0204DC34`, `0x0204DC6C`, `0x0204DC04`, таблица групп `0x020657D4`) + сброс 6 слотов (`0x02075B38`, `0x02056CE8`).
   - `<STOPSE>` (`0x0204A7E8`, 73 стр.): `slot == 0` → стоп всех 3 слотов и общего слота; `1..3` → стоп слота `slot - 1` с фейдом; `-1` → сброс 6 слотов `0x02075B38`.
   - `<CHAPTER_BGM>` (`0x0204AC80`, 37 стр.): выбор BGM по текущей главе (`0x02024A0C`) из 4 пар `(max_ch, bgm_id)` в аргументах команды (`< -1` → `0x02025C04`, `-1` → `0x02025BA8(0, 15)`, `>= 0` → `0x02025C18`).
   - Уже нативные в `nativethin.rs`: `<BGM_PAUSE>` (`0x0204ACCC` → `0x02025BA8(1, 15)`) и `<SE_PAUSE>` (`0x0204ACE4` → `0x020569E0`).
   - После переноса этих 5 команд нативными станут **116 из 116** реальных команд сценария.

2. **Игровой звуковой менеджер ARM9 (18 функций, ~1015 строк C):**
   - **BGM-контроллер карт и глав (4 функции, 346 строк C):**
     - `0x02023514` (268 стр.): выбор BGM и фонового ambient-SE при смене карты по `map_id`, главе и флагам событий.
     - `0x02025BA8` (45 стр.): остановка/пауза BGM (`0x02056A20`), сброс текущего BGM `[0x020994C8] = -1` (при `pause == 0`), остановка ambient-SE на спец-картах (`0x18`, `0x4E`, `0x4F`, `0x1D`, `0x09`).
     - `0x02025C04` (10 стр.): переход в `0x02023514(current_map_id)`.
     - `0x02025C18` (23 стр.): запуск BGM `id` (если `id != [0x020994C8]` и `id != -1`: сброс кучи `0x0204DC50(0)`, загрузка банка `0x02056A50(id)`, старт `0x020569E8(id, 0)`, запись `[0x020994C8] = id`).
   - **Менеджер SE/BGM/3D-звука (14 функций, ~670 строк C):**
     - `0x0205641C`, `0x020564A8`, `0x020564C8` (206 стр., пул SE), `0x02056734`/`0x02056754`/`0x02056A64`/`0x02056A7C` (таблицы игровых ID → SDAT ID и тип SSEQ/STRM), `0x02056774` (274 стр., запуск SE с 3D-панорамированием и затуханием от камеры), `0x020569E0` (стоп SE), `0x020569E8` (старт BGM SSEQ/STRM), `0x02056A20` (стоп BGM), `0x02056A34`, `0x02056A40`, `0x02056A50`, `0x02056A8C`, `0x02056A98`, `0x02056CB8`..`0x02056CF8`.

3. **Обёртки NitroSystem `NNS_Snd*` (`0x0204DC04`..`0x0204DE70`, ~280 строк C):**
   - Единый архив звука ROM: `/sound/MR_Sound_YM.sdat` (`0x02065CE8` в RODATA; 71 SSEQ, 136 SBNK, 64 SWAR, 23 STRM).
   - Узкое горлышко вызовов в NitroSystem: `0x0204DC8C`/`0x0204DD1C` (старт BGM SSEQ/STRM), `0x0204DCB8`/`0x0204DD38` (стоп/фейд BGM), `0x0204DCD4` (старт SE), `0x0204DD00` (стоп SE), `0x0204DC04`/`DC34`/`DC50`/`DC6C`/`DC7C` (куча и загрузка групп SDAT).
   - **Шов для У7 (подмена звука PS2, K-216 / K-146):** именно на границе игрового менеджера (`0x02025C18`/`0x02025BA8`/`0x02056774`/`0x020569E0`) известны игровые ID BGM/SE, а на границе `0x0204DC8C..DD38` — точные номера SDAT SSEQ/STRM. Это закрывает вопрос У7.8 о точке перехвата без вмешательства в ARM7.

4. **ARM7 + NitroSDK PXI + SPU (`nds/sound.rs`, `sunpetal-app/src/audio.rs`):**
   - ARM7 (124 функции, 6189 строк C) исполняет NitroSDK sound driver (секвенсор SSEQ/STRM, огибающие, LFO, запись в регистры SPU `0x04000400..0x0400051C`) и опрос тача/RTC.
   - `nds/sound.rs` уже нативно микширует 16 каналов SPU и 2 канала захвата в виртуальном времени; `sunpetal-app/src/audio.rs` выводит кольцо в `cpal`.
   - **Решение по границам Э7:** в Э7 переносим на нативный Rust весь игровой звуковой слой ARM9 (команды сценария, BGM-контроллер с таблицей данных, менеджер SE/3D-звука и шов событий `SoundEvent` / `SUNPETAL_SOUND_LOG`), сохраняя ARM7 NitroSDK-секвенсор эталоном воспроизведения DS-звука (подмена PS2-звука в У7 подключается к шву `SoundEvent`, а полная замена ARM7 SSEQ-движка нужна лишь в Э-финал при отказе от ARM7 в режиме «Стандартный DS»).

### Кластеры переноса Э7

| Шаг | Функции ARM9 | Строк C | Назначение |
|---|---|--:|---|
| **Э7.2** | `0x020481A4`, `0x02048200`, `0x0204A544`, `0x0204A7E8`, `0x0204AC80` (5 ф.) | 224 | 5 оставшихся звуковых команд сценария (`PLAYSE`, `PLAYBGM`, `LOAD_POEM_SE`, `STOPSE`, `CHAPTER_BGM`) → 116/116 команд нативные |
| **Э7.3** | `0x02023514`, `0x02025BA8`, `0x02025C04`, `0x02025C18` (4 ф.) | 346 | BGM-контроллер карт/глав и таблица BGM по картам как данные (`data/ult/ds_bgm.tsv`) |
| **Э7.4** | `0x0205641C`..`0x02056A98`, `0x02056CB8`..`0x02056CF8` (14 ф.) | ~670 | Менеджер SE/BGM/3D-звука ARM9 (пул SE, таблицы ID, 3D-затухание от камеры) |
| **Э7.5** | Шов `SoundEvent` + `SUNPETAL_SOUND_LOG=1` | — | Журнал и подписка на старт/стоп/паузу BGM и SE поверх `nativesound.rs` (мост в У7.8 / K-146) |
| **Э7.6** | Ручная проверка | — | Прослушивание в окне с `SUNPETAL_NATIVE_SOUND=1` |

## Э7.2 Пять звуковых команд сценария (2026-12-07)

Создан `crates/sunpetal-runtime/src/nativesound.rs` (295 строк, 5 перехватов, флаг `SUNPETAL_NATIVE_SOUND=1`, входит в `SUNPETAL_NATIVE=1`; ключи для бисекции: `playse`, `playbgm`, `load_poem_se`, `stopse`, `chapter_bgm`):
- `<PLAYSE>` (`0x020481A4`), `<PLAYBGM>` (`0x02048200`), `<LOAD_POEM_SE>` (`0x0204A544`), `<STOPSE>` (`0x0204A7E8`), `<CHAPTER_BGM>` (`0x0204AC80`).
- **Веха:** нативными стали **116 из 116** реальных команд сценарного диспетчера (100 %).

**КТ (авто, 2026-12-07):**
- Юнит-тесты `nativesound::tests`: 2/2 (`decode_playbgm`, `pick_chapter_bgm`).
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_SOUND=1` и `SUNPETAL_NATIVE=1`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, все тесты, `gpu`, `cargo fmt`, `cargo clippy -D warnings`).

## Э7.3 BGM-контроллер карт и глав и таблица `data/ult/ds_bgm.tsv` (2026-12-07)

Перенесены 4 функции BGM-контроллера ARM9 (346 строк C) в `crates/sunpetal-runtime/src/nativesound.rs` (651 строка, 9 перехватов, флаг `SUNPETAL_NATIVE_SOUND=1`, под `SUNPETAL_NATIVE=1`; новые ключи бисекции: `bgm_map_update`, `bgm_stop`, `bgm_restore_map`, `bgm_play`):
- `0x02023514` (`bgm_map_update`): остановка ambient-SE, проверка правил глав/прогресса и выбор BGM/ambient-SE карты по таблице `data/ult/ds_bgm.tsv` (`resolve_map_bgm`).
- `0x02025BA8` (`bgm_stop`): остановка/пауза BGM, сброс `[0x020994C8] = -1` при `pause == 0`, остановка ambient-SE на картах из `stop_ambient` (`9, 24, 29, 78, 79`, на карте 9 — сброс флага `[0x0206B47C]`).
- `0x02025C04` (`bgm_restore_map`): хвостовой переход в `0x02023514(current_map_id)` без лишнего `ARM_POLL`.
- `0x02025C18` (`bgm_play`): запуск BGM при `id != current && id != -1` (сброс кучи `0x0204DC50(0)`, загрузка банка `0x02056A50`, старт `0x020569E8`, запись `[0x020994C8]`).
- Таблица данных `data/ult/ds_bgm.tsv` (19 правил глав/прогресса, 12 карт по умолчанию, 5 карт `stop_ambient`), вшитая через `include_str!` и разобранная в `DsBgmTable` (`OnceLock`).

**КТ (авто, 2026-12-07):**
- Юнит-тесты `nativesound::tests`: 4/4 (`decode_playbgm`, `pick_chapter_bgm`, `ds_bgm_tsv_parses_and_resolves_map_defaults`, `ds_bgm_tsv_resolves_chapter_overrides`).
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_SOUND=1` и `SUNPETAL_NATIVE=1`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, все тесты, `gpu`, `cargo fmt`, `cargo clippy -D warnings`).

## Э7.4 Менеджер SE/BGM/3D-звука и слотов SE-объектов (2026-12-08)

Перенесены 20 функций менеджера SE/BGM/3D-звука и слотов SE-объектов ARM9 (`0x0205641C`..`0x02056A98`, `0x02056CB8`..`0x02056CF8`, ~670 строк C; `0x02056A9C` — 3D-рендер GX, оставлен вне звукового слоя) в `crates/sunpetal-runtime/src/nativesound.rs` (1170 строк, 29 перехватов, флаг `SUNPETAL_NATIVE_SOUND=1`, под `SUNPETAL_NATIVE=1`):
- Пул голосовых SE и разрешение ID: `0x020564A8` (`se_pool_pick`), `0x020564C8` (`se_resolve_id` — 35 голосовых пулов `-9999..=-9965` и таблица `0x02060D1C` для `0..0x464`), `0x02056A64` (`se_id_valid`), `0x02056A7C` (`bgm_id_valid`), `0x02056734` (`bgm_sdat_id`), `0x02056754` (`bgm_bank_id`).
- Запуск/остановка SE и 3D-затухание/панорамирование от камеры: `0x02056774` (`se_play` — маршрутизация `0x800..=0x81C` в SSEQ/STRM/SE через `classify_se_sdat`, расстояние до слушателя `0x020712FC`, матрица камеры `0x02071108`, панорама `finish_3d_pan`), `0x020569E0` (`se_stop` — хвостовой переход в `0x0204DD00`).
- Управление BGM и звуковой кучей: `0x020569E8` (`bgm_start_raw` — SSEQ или STRM при `bank == -2`), `0x02056A20` (`bgm_stop_raw`), `0x02056A34` (`se_load_group_off` — `group + 3`), `0x02056A40` (`snd_heap_load_both`), `0x02056A50` (`bgm_load_bank`).
- Вспомогательные объекты: `0x0205641C` (`se_wave_init` — LCG-инициализация 3 дорожек портрета/волны), `0x02056A8C`/`0x02056A98`/`0x02056CB8`/`0x02056CD0`/`0x02056CE8`/`0x02056CF8` (конструктор/деструктор/позиция/сброс/стоп/статус 6 слотов SE-объектов `0x02075B38`).

**КТ (авто, 2026-12-08):**
- Юнит-тесты `nativesound::tests`: 7/7 (добавлены `se_and_bgm_id_ranges_and_voice_pools`, `classify_se_sdat_routes_sseq_strm_and_se`, `finish_3d_pan_matches_fx32_rounding`).
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_SOUND=1` и `SUNPETAL_NATIVE=1`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, все тесты, `gpu`, `cargo fmt`, `cargo clippy -D warnings`).

## Э7.5 Шов событий `SoundEvent` и `SUNPETAL_SOUND_LOG=1` (2026-12-08)

Поверх нативного менеджера `crates/sunpetal-runtime/src/nativesound.rs` (1341 строка, 29 перехватов) добавлен наблюдаемый шов событий для У7.8 / K-146:
- Типы `SoundEvent` (`BgmStart`, `BgmStop`, `BgmPause`, `SePlay`, `SeStop`), `SeKind` (`Se`, `Sseq(u32)`, `Strm(u32)`), `Se3d` (`volume`, `pan`, `dist`), подписка `set_sink(Option<SoundSink>)` (нулевой накладной расход при отсутствии подписчика и лога — `AtomicBool` + `OnceLock<bool>`) и форматтер `format_event`.
- Испускание из `bgm_start_raw`, `bgm_stop` (`BgmPause`/`BgmStop` с флагом `IN_BGM_STOP` без дубля от `bgm_stop_raw`), `bgm_stop_raw` (прямые вызовы оверлеев), `se_play` (с 3D-параметрами при `pos_ptr != 0`) и `se_stop`.
- Журнал `SUNPETAL_SOUND_LOG=1` пишет строки `sound-event vb=... BGM <id> start|stop|pause ...` и `sound-event vb=... SE ...` в `stderr` (закрывает также **У7.8** в `docs/ULTIMATE-IMPORT.md`).

**КТ (авто, 2026-12-08):**
- Юнит-тесты `nativesound::tests`: 9/9 (добавлены `format_event_covers_all_variants`, `sound_sink_receives_and_clears_events`).
- Проверка `SUNPETAL_NATIVE_SOUND=1 SUNPETAL_SOUND_LOG=1` на 19 сценах (`dialogref 4000`): 112 событий BGM (17 различных ID) и 3150 событий SE; **19/19 переходов `<PLAYBGM>`** в скриптах ROM (`C01_01`, `C06_05`, `C07_36`, `C12_09`, `C15_02`, `C16_01`) совпали с логом.
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_SOUND=1` и `SUNPETAL_NATIVE=1`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 181+155 тестов, `gpu`, `cargo fmt`, `cargo clippy -D warnings`).
