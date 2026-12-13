# Нативный интерфейс, режимы и оверлеи (K-231, Э8)

Флаг `SUNPETAL_NATIVE_UI=1` (входит в зонтик `SUNPETAL_NATIVE=1`) или список ключей через запятую для бисекции. Код: `crates/sunpetal-runtime/src/nativeui.rs`, `nativesave.rs`, `nativefont.rs`, `nativetext.rs`, `nativeov1/`, `nativeov3.rs`, `nativeov4.rs`, `nativeov5.rs`, `nativeov6.rs`.

## Э8.1 Разведка меню, чемодана, головоломок и режимов игры (2026-12-08)

Измерено по сгенерированному C (`generated/recomp/p_arm9_*.c`, `p_arm9_ov*.c`), `build/ndskit/info.txt`, `build/ndskit/arm9_seg0.bin`, инвентаризации Э1.1 (`docs/native-engine-inventory.csv`) и рантайму (`services.rs`).

### Архитектура 6 режимов и 5 оверлеев ARM9

Вся игра переключается единым диспетчером режимов (`0x0201C544`, состояние в `0x02069B64`: `[+0]` текущая задача, `[+4]` запрошенный `mode_id`, `[+8]` параметр; запрос — `0x0201C5B0(mode, param)`). Таблица режимов лежит в RODATA по адресу **`0x02061E14`** (шаг 8 байт: `i32 overlay_id`, `u32 entry_fn`). Из 8 слотов оверлеев ROM три пустые заглушки (`ov0`, `ov2`, `ov7` по `0x20` байт), а 5 живых оверлеев грузятся по общему адресу **`0x020A0520`**:

| Режим | Оверлей | Точка входа | Функций | Строк C | С HW DS | Назначение |
|--:|---|---|--:|--:|--:|---|
| `1` | `arm9_ov6` | `0x020A1184` | 15 | 1 245 | 2 | Boot, проверка картриджа/сохранения, интро-ролик → `mode 7` или `mode 2` |
| `2` | `arm9_ov4` | `0x020A1E00` | 58 | 2 700 | 1 | Игровой мир: HUD, меню ходьбы, ввод сцены (`0x020A0620`, `0x020A0788`). Единственный оверлей в 19-сценном прогоне `native_all.sh` |
| `3` | `arm9_ov1` | `0x020B0B70` | 440 | 21 206 | 74 | Чемодан, устройство Катарины, головоломки, Guide Book, Lost & Found, одежда, сохранение Эдо. Конечный автомат `0x020A089C` из 20 состояний (`0..0x13`; `0x13` → `mode 2`) |
| `5` | `arm9_ov5` | `0x020A0880` | 7 | 323 | 4 | Проигрыватель видеороликов (`movie_VIntr` `0x020205A8`/`0x02020920`) → `mode 7` |
| `7`, `8` | `arm9_ov3` | `0x020A549C`, `0x020A6324` | 142 | 7 401 | 9 | Титульный экран, главное меню, меню запросов `Request` (`0x020A1680`), загрузка сохранения |

### Общая UI-инфраструктура основного модуля ARM9

Все оверлеи опираются на общие слои в основном `arm9` (уникальные адреса `< 0x020A0520`, почти без прямых обращений к регистрам DS):

| Кластер | Диапазон адресов | Функций | Строк C | С HW DS | Назначение |
|---|---|--:|--:|--:|---|
| Диспетчер режимов | `0x0201C520..0x0201C690` | 11 | 149 | 1 | Таблица `0x02061E14`, `request_mode` (`0x0201C5B0`), тик переключения (`0x0201C544`) |
| Менеджер задач, оверлеев и фейда | `0x0202C5F0..0x0202CAE0` | 28 | 591 | 2 | `MASTER_BRIGHT` (`0x0202C5F8`/`0x0202C610`), загрузка оверлея (`0x0202C640`), очередь задач (`0x0202C84C..0x0202CA8C`) |
| Триггеры переходов из мира | `0x02024600..0x02024E00` | 22 | 1 015 | 0 | `0x020246AC`, `0x02024AE4` — открытие чемодана/Катарины (`mode 3`), титула (`mode 7`), роликов (`mode 5`) |
| Менеджер 2D UI-объектов | `0x0204BE90..0x0204C500` | 35 | 798 | 0 | Общий слой виджетов/спрайтов/анимаций для `ov1`, `ov3`, `ov4`, `ov6` |
| Глобальное состояние и сохранение | `0x0204E600..0x0204F600` | 22 | 1 939 | 2 | `GameState`, прогресс глав, флаги, шагомер, одежда, Lost & Found, слоты `.sav` |
| Текстовый контроллер и шрифт | `0x02021380..0x02022400`, `0x02033180..0x02034450` | 63 | 3 477 | 1 | Разкладка строк, окно диалога, поиск глифов и тайловая карта (продолжение `nativedraw.rs`) |
| Нижний 2D-слой `.pbg`/`.pobj`/OAM | `0x02053000..0x02054500` | 36 | 2 595 | 4 | Загрузка и вывод 2D-фонов и спрайтов |

### Важное ограничение `override_fn` для оверлеев

В `crates/sunpetal-runtime/src/services.rs` `arm_trace_enter(c, key)` различает перехваты только по `(cpu, key)`, без учёта загруженного оверлея. Поскольку все 5 оверлеев разделяют базовый адрес `0x020A0520`, перед переносом оверлейного кода (`Э8.5+`) необходимо либо добавить проверку активного `overlay_id` (`[0x0206CC54 + 4]` / состояние `Machine`), либо начинать Э8 с уникальных адресов основного модуля ARM9 (`Э8.2–Э8.4`).

### План шагов Э8

| Шаг | Состав | Строк C | КТ |
|---|---|--:|---|
| **Э8.1** | Разведка (этот документ) | — | Авто: таблица режимов, оверлеев и кластеров записана |
| **Э8.2** | Диспетчер режимов и менеджер задач/оверлеев/фейда (`0x0201C520..C690`, `0x0202C5F0..CAE0`) в `nativeui.rs` (`SUNPETAL_NATIVE_UI=1`, под `SUNPETAL_NATIVE=1`) | ~740 | Авто: юнит-тесты; 19 сцен × 30 000 кадров (`UI` и `NATIVE=1`) — 19/19 равны ARM; `verify.sh` |
| **Э8.3** | Менеджер 2D UI-объектов (`0x0204BE90..0x0204C500`, 35 ф., 0 HW) в `nativeui.rs` | ~798 | Авто: юнит-тесты; 19 сцен × 30 000 кадров — 19/19 равны ARM |
| **Э8.4** | Текстовый контроллер и шрифт/тайловая карта (`0x02021380..2400`, `0x02033180..4450`) + сохранение `GameState` (`0x0204E600..F600`) | ~5 416 | Авто: юнит-тесты; 19 сцен × 30 000 кадров — 19/19 равны ARM |
| **Э8.5** | Поддержка `overlay_id` в `override_fn` + оверлей `ov4` (HUD мира, меню ходьбы, ввод сцены — 58 ф., 1 HW) | ~2 700 | Авто: юнит-тесты; 19 сцен × 30 000 + меню ходьбы |
| **Э8.6** | Оверлеи `ov3` (титул, Request, загрузка — 142 ф.) и `ov5`/`ov6` (ролики, Boot — 22 ф.) | ~8 969 | Авто: сценарии `title`, `goto`, ролики |
| **Э8.7** | Оверлей `ov1` (чемодан, Катарина, головоломки, Guide Book, Lost & Found — 440 ф., по 20 состояниям `0x020A089C`) | ~21 206 | Авто: сценарии `device`, чемодан, головоломки |
| **Э8.8** | Ручная проверка автора в окне с `SUNPETAL_NATIVE_UI=1` | — | Ручная: титул, меню ходьбы, чемодан, Катарина, головоломка |

## Э8.2 Диспетчер режимов, менеджер задач/оверлеев и яркость экранов (2026-12-08)

Создан `crates/sunpetal-runtime/src/nativeui.rs` (865 строк, 34 перехвата, флаг `SUNPETAL_NATIVE_UI=1`, входит в `SUNPETAL_NATIVE=1`; бисекция по списку ключей через запятую):
- **Диспетчер 6 режимов и корневая задача (9 функций, `0x0201C52C..0x0201C68C`):** `mode_mgr_init` (`0x0201C52C`), `mode_mgr_tick` (`0x0201C544`), `request_mode` (`0x0201C5B0`), `set_vblank_flag` (`0x0201C61C`), `game_root_init` (`0x0201C628`), `game_root_fini` (`0x0201C654`), `game_root_tick` (`0x0201C660`), `lock_dec` (`0x0201C670`), `lock_inc` (`0x0201C684`). Таблица режимов `GAME_MODES` (`mode_entry`) повторяет `0x02061E14`.
- **Контроллер `MASTER_BRIGHT` (4 функции, `0x0202C5F8..0x0202C63C`):** `set_bright_main`/`sub`, `get_bright_main`/`sub`.
- **Асинхронный загрузчик оверлеев и планировщик задач с 64 бакетами приоритетов (21 функция, `0x0202C640..0x0202CA5C`):** `ovl_task_start`/`poll`/`unload`, `task_insert`/`unlink`, `task_mgr_init`/`tick`, `task_create`/`init`/`destroy`/`destroy_wrap`, `task_set_flags`/`set_update`/`force_update`/`stop_self`/`poll_done`, `task_current`/`current_work`/`set_user`/`get_user`/`mgr_flag`. Добавлен геттер `active_overlay()` (`[0x0206CC54] == 2 -> [0x0206CC58]`) для будущего фильтра оверлеев в Э8.5.

**КТ (авто, 2026-12-08):**
- Юнит-тесты `nativeui::tests`: 2/2 (`mode_table_matches_known_overlays`, `hook_table_has_unique_keys_and_addresses`).
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 183 + 155 юнит-тестов, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).

## Э8.3 Менеджер 2D UI-объектов (2026-12-09)

В `crates/sunpetal-runtime/src/nativeui.rs` (1600 строк, 69 перехватов, +35 функций `0x0204BE94..0x0204C4E8`, 0 HW DS) перенесён слой 2D-виджетов, тач-ввода и кнопок, общий для `ov1`, `ov3`, `ov4` и `ov6`:
- **`TouchPad` (`vtable 0x02065C40`, 4 функции, `0x0204BE94..0x0204BECC`):** `touch_pad_ctor`/`dtor`/`del_dtor`/`update` — вычитывание очереди касаний `0x0202CAAC` с пороговым фильтром дребезга (`touch_axis_step`, `±2` пикс.).
- **`TouchDrag` (`vtable 0x02065C30`, 4 функции, `0x0204BF6C..0x0204C008`):** `touch_drag_ctor`/`update`/`del_dtor`/`dtor` — смещение касания относительно центра `(128, 96)` через `0x0204CBF0`.
- **`UiButton` (`vtable 0x02065C50`, 15 функций, `0x0204C00C..0x0204C334`):** `ui_btn_ctor`/`ctor2`/`dtor`/`del_dtor`/`dtor2`, `ui_btn_init` (разбор дескриптора и слотов анимаций), `ui_btn_update` (автомат состояний `1` idle → `2` trigger → `3` held → `1`), `ui_btn_set_state_0..3`, `ui_btn_set_pos`/`get_pos`, `ui_btn_set_visible`, `ui_btn_hit_test` (`hit_rect_contains`), `ui_btn_is_anim_playing`.
- **`UiButtonGroup` и `UiButtonElem` (`vtable 0x02065C60`/`0x02065C70`, 12 функций, `0x0204C35C..0x0204C4E8`):** `ui_group_ctor`/`dtor`/`del_dtor`/`create`/`clear`/`update`/`set_pos`/`sync_pos`/`get`, `ui_elem_ctor`/`dtor`. Циклы выровнены по `ARM_POLL` (`spend(c, 1)` на обратных переходах), `ui_group_set_pos` делает хвостовой переход `bx r3` без лишнего `spend`.

**КТ (авто, 2026-12-09):**
- Юнит-тесты `nativeui::tests`: 4/4 (`mode_table_matches_known_overlays`, `hook_table_has_unique_keys_and_addresses` — 69 ключей, `touch_jitter_filter_respects_threshold`, `button_hit_rect_is_inclusive_on_edges`).
- Прицельные UI-сценарии (титул + меню Request, меню ходьбы `C02_01`, чемодан с тапами по кнопкам) — `SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` бит-в-бит равны ARM.
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 185 + 155 юнит-тестов, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).


## Э8.4 Текстовый контроллер, шрифт/тайловая карта и сохранение `GameState` (2026-12-09)

Добавлены три модуля под общим флагом `SUNPETAL_NATIVE_UI=1` (подключаются через `nativeui::install()`, итого 5 214 строк, 154 перехвата: 130 Thumb + 24 ARM; `timelog` E8.4: 1,02 ч):
- **`crates/sunpetal-runtime/src/nativesave.rs`** (1 019 строк, 22 Thumb-функции `0x0204E620..0x0204F574`): `GameState` (`game_state_init`, `game_state_reset_world`, `game_state_set_map`, `game_state_ctor_chars`), слоты состояния персонажей и анимаций карты (`char_slot_alloc/find/reset/save/restore`, `map_anim_save/restore`), упаковка/распаковка и применение сохранения `.sav` (`save_card_finish`, `save_pack_state`, `save_unpack_state`, `save_apply_load`, `save_set_buffer`), конфигурация 2D-регистров дисплеев `DISPCNT`/`BGxCNT` (`disp_cfg_main/sub/both_idx/main_idx/sub_idx`) и конструктор текстового холста (`text_canvas_ctor`).
- **`crates/sunpetal-runtime/src/nativefont.rs`** (1 199 строк, 24 ARM-функции `0x02033184..0x020343F4`): библиотека шрифтов и `CharCanvas` NNS_G2d (`g2d_set_alloc_cb`, `font_cmap_find`, `font_init`, `font_find_glyph`, `font_char_widths`, `font_calc_line_width`, `font_calc_text_rect`, `obj_canvas_tile_index`, `obj_shape_attr`, `canvas_clear_tile`, `canvas_blit_tile`, `canvas_draw_glyph_bg` с переиспользованием `nativedraw::draw_glyph`, `canvas_draw_glyph_obj`, `canvas_clear_all/rows/area_bg/area_obj`, `canvas_init_core/bg/obj`, `canvas_draw_char`, `canvas_make_text_scr`, `canvas_fill_scr_rect`, `canvas_make_obj_oam`).
- **`crates/sunpetal-runtime/src/nativetext.rs`** (1 391 строка, 39 Thumb-функций `0x02021394..0x020223EC`): текстовый контроллер и окна диалога (`text_reconfig_task`, `text_open/clear/close_window`, `text_append_str`, `text_newline`, `text_handle_ctrl`, `text_next_char`, `text_measure_line`, `text_align_line`, `text_draw_one_char`, `text_step_typewriter`, `text_has_more`, `text_update_typing/wait/choice`), обёртки шрифта и VRAM-холста (`font_load/unload_file`, `bg_get_scr_ptr`, `font_get_bpp`, `font_gen_palette`, `text_win_init_canvas/free_buf/upload_vram/clear_canvas/draw_str/draw_char/font_height/get_glyph/scroll_up`), кодеки `utf16_to_utf8`/`utf8_to_utf16`, таблица шрифтов по языку (`lang_to_font_id`), уровни прогресса (`progress_tier_a/b`), слот портрета (`portrait_load_slot`) и задачи текстовых окон (`text_spawn/reconfig/destroy_window`).

**КТ (авто, 2026-12-09):**
- Юнит-тесты (10/10): `nativeui::tests` (4, включая проверку уникальности всех 154 ключей и адресов), `nativesave::tests` (2), `nativefont::tests` (2), `nativetext::tests` (2).
- Прицельные прогоны (`C01_01` × 3 000 кадров, титул + меню `Request`, чемодан `C02_01` с тапами) — `SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` бит-в-бит равны ARM.
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 191 + 155 юнит-тестов, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).

## Э8.5 Поддержка `overlay_id` в `override_fn` и оверлей `arm9_ov4` (2026-12-11)

- **Оверлейные перехваты (`crates/sunpetal-runtime/src/machine.rs`, `services.rs`):** кэш оверлеев `Overlays::cache` хранит `(overlay_id, ArmFunc)` по проверке CRC байтов в памяти (`overlay_entry`), добавлен `Machine::override_overlay_fn(cpu, overlay, key, f)` и таблица `ovl_overrides: HashMap<(i32, i32, u32), ArmFunc>`; `lookup` и `override_at` различают оверлеи, разделяющие базовый адрес `0x020A0520`, без влияния на другие оверлеи (`ov1`, `ov3`, `ov5`, `ov6`).
- **Оверлей `arm9_ov4` (`crates/sunpetal-runtime/src/nativeov4.rs`, 1 982 строки, 58 Thumb-функций `0x020A0520..0x020A1D28`, подключается в `nativeui::install()` через `override_overlay_fn(9, 4, ...)`):**
  - Корневая задача игрового мира (`ov4_world_init`/`fini`/`tick`: 3D-тик мира, `GX_SetClearColor`, переключение sub-screen, открытие паузы/меню).
  - Нижний HUD (`ov4_hud_send_cmd`/`init`/`fini`/`tick`/`process_cmd`/`load_bg`, деструкторы): виртуальный стик (`ov4_stick_update`/`get_dir`/`calc_delta`), два круга действия (`ov4_ring_a_*`, `ov4_ring_b_*`), значок/счётчик (`ov4_badge_*`), шагомер и аниматор подпалитры (`ov4_pal_fade_*`, `ov4_pal_elem_*` — единственный HW-доступ `ov4` в `0x05000400`, чистый `lerp_rgb555`).
  - Экран ожидания/продолжения (`ov4_wait_init`/`fini`/`tick`/`step_idle`/`step_fade`/`step_done`) и диспетчер подзадач (`ov4_subtask_init`/`fini`).
- Итого под `SUNPETAL_NATIVE_UI=1`: 7 205 строк, **212 перехватов** (154 в основном `arm9` + 58 в `arm9_ov4`).

**КТ (авто, 2026-12-11):**
- Юнит-тесты `nativeov4::tests` (2/2: `ov4_hook_table_has_58_unique_thumb_entries`, `lerp_rgb555_matches_endpoints_and_midpoint`) и `nativeui::tests` (4/4, уникальность всех 212 ключей).
- Прицельные прогоны (`C01_01` × 3 000 кадров; титул + меню `Request` `ov6→ov3`; свободная ходьба `C02_01` с тапами по стику и чемоданом `ov4→ov1`) — `SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` бит-в-бит равны ARM (проверяет и `ov4`, и изоляцию от `ov1`/`ov3`).
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, юнит-тесты, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).

## Э8.6 Оверлеи `arm9_ov5`, `arm9_ov6` и `arm9_ov3` (2026-12-12)

Добавлены три оверлейных модуля под общим флагом `SUNPETAL_NATIVE_UI=1` (подключаются в `nativeui::install()` через `Machine::override_overlay_fn(9, ov_id, ...)`, итого 34 587 строк, **376 перехватов**: 154 в основном `arm9` + 222 в оверлеях `ov3`/`ov4`/`ov5`/`ov6`):
- **`crates/sunpetal-runtime/src/nativeov5.rs`** (316 строк, 7 Thumb-функций `0x020A0520..0x020A0864`, `mode 5`): инициализация HW/VRAM/3D/sub-экрана и цикл проигрывателя видеороликов (`ov5_hw_init`, `ov5_vram_clear`, `ov5_gfx_setup`, `ov5_sub_setup`, `ov5_movie_init`, `ov5_movie_fini`, `ov5_movie_tick` → `request_mode(7, 1)`).
- **`crates/sunpetal-runtime/src/nativeov6.rs`** (870 строк, 15 Thumb-функций `0x020A0520..0x020A1050`, `mode 1`): Boot, выделение 3 буферов сохранения и проверка картриджа/слотов (`ov6_step_check_save`), загрузка 13 BG-файлов (`ov6_step_load_res`), логотипы с пропуском (`ov6_step_logos`), интро-ролик (`ov6_step_movie`), заставка (`ov6_step_splash`), плавные фейды (`ov6_fade_in`/`ov6_fade_out`) и переход в `mode 7` (титул) или `mode 2` (мир).
- **`crates/sunpetal-runtime/src/nativeov3.rs`** (26 168 строк, 142 Thumb-функции `0x020A0520..0x020A4778`, `modes 7, 8`): титульный экран, главное меню, меню запросов `Request`, экраны загрузки/копирования/удаления сохранений, опции и сообщения об ошибках картриджа.

**КТ (авто, 2026-12-12):**
- Юнит-тесты `nativeov3::tests` (1/1, 142 записи), `nativeov5::tests` (1/1, 7 записей), `nativeov6::tests` (1/1, 15 записей) и `nativeui::tests` (4/4, уникальность всех 376 ключей).
- Прицельные прогоны (`boot_title_req`: Boot `ov6` → титул `ov3` → главное меню → `Request` `ov3`, 7 сегментов; `goto C01_01` × 3 000 кадров; `C02_01` ходьба + тапы + чемодан `ov4`→`ov1`) — `SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` бит-в-бит равны ARM.
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`, включает `goto` через `ov6`→`ov3`→`ov4`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 155 + 196 юнит-тестов, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).

## Э8.7 Оверлей `arm9_ov1` (2026-12-13)

Добавлен последний оверлейный модуль ARM9 под флагом `SUNPETAL_NATIVE_UI=1` (подключается в `nativeui::install()` через `Machine::override_overlay_fn(9, 1, ...)`, итого 104 986 строк, **816 перехватов**: 154 в основном `arm9` + 662 во всех 5 оверлеях `ov1`/`ov3`/`ov4`/`ov5`/`ov6`):
- **`crates/sunpetal-runtime/src/nativeov1/`** (`mod.rs` + `part0.rs`..`part2.rs`, 70 386 строк, 440 Thumb-функций `0x020A0520..=0x020B0B18`, `mode 3`, точка входа `0x020B0B70`): чемодан, устройство Катарины, головоломки, Guide Book, Lost & Found, одежда и сохранение Эдо (конечный автомат `0x020A089C` из 20 состояний `0..=0x13`). Добавлены точные сдвиги с переносом (`arm_lsl_c`/`arm_lsr_c`/`arm_asr_c`).

**КТ (авто, 2026-12-13):**
- Юнит-тесты `nativeov1::tests` (2/2: 440 уникальных Thumb-ключей, семантика `arm_*_c`) и `nativeui::tests` (4/4, уникальность всех 816 ключей).
- Прицельные прогоны (`suitcase_ov1`, `suitcase_touch_ov1`, `suitcase_submenus` — вход из `ov4` в чемодан `ov1`, вкладки/подменю/тапы и возврат в мир; `boot_title_req` `ov6`→`ov3`; `goto C01_01` × 3 000 кадров) — `SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` бит-в-бит равны ARM.
- Полный слепой прогон 19 сцен × 30 000 кадров (`SUNPETAL_NATIVE_UI=1` и `SUNPETAL_NATIVE=1` против эталонов `build/nat_all/*.arm.tsv`): **19/19 равны ARM** в обоих прогонах (570 000 кадров × 2, 0 расхождений).
- `tools/verify.sh` зелёный (сборка workspace, 155 + 198 юнит-тестов, `gpu`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`).

Все автономные шаги **Э8.1–Э8.7** закрыты; осталась ручная проверка **Э8.8**.
