//! Original menu, field journal, expedition arc and safe destructive UI.
//! Source-grounded contracts: world-state facts, no undiscovered-object locations.
use super::*;
use cave::journey73::{CHAPTERS, NOTES};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    None,
    Guide,
    Journal,
    Seeds,
    Restart,
    Retry,
    Take(usize),
    Vessel,
    Field,
    Route,
    Logistics,
    Incidents,
    Tasks,
    Settings,
    Forecast,
    Exchange,
    Samples(usize),
    Regions(usize),
    Bestiary(usize),
    Palette(usize, usize),
}
#[derive(Resource, Default)]
pub(super) struct Book {
    pub page: Page,
    pub note: usize,
    pub chapter: usize,
    pub selected: Option<u32>,
    pub was_paused: bool,
    pub quiet: bool,
    pub show_trace: bool,
}
impl Book {
    pub fn open(&mut self, page: Page, state: &mut Run) {
        state.cave.fieldwork.request_kick = false;
        state.cave.fieldwork.request_probe = false;
        state.cave.fieldwork.request_mark = false;
        if self.page == Page::None {
            self.was_paused = state.paused;
        }
        if page == Page::Journal {
            self.chapter = state.cave.journey.chapter();
        }
        self.page = page;
        state.paused = true;
        state.chart = false;
        state.editor = false;
        state.trading = false;
        state.acc = 0.;
        state.pending_jump = false;
        state.block_pointer = true;
        state.dirty = true;
    }
    pub fn close(&mut self, state: &mut Run) {
        self.page = Page::None;
        state.paused = self.was_paused;
        state.acc = 0.;
        state.pending_jump = false;
        state.block_pointer = true;
        state.dirty = true;
    }
}
pub(super) fn lesson(g: &Cave) -> &'static str {
    if g.burning > 0. {
        "Горение: вода тушит. Сосуд → ОБЛИТЬСЯ расходует только запас воды."
    } else if g.breath < 35. {
        "Мало воздуха: выйди головой из воды, дыма или пара. Полёт под водой не расходует топливо."
    } else if g.oil_coat > 0.1 {
        "Масло скользит и горит дольше. Смой его водой до контакта с огнём."
    } else if g.wands[g.wand].preview_available().count == 0 {
        "Нет снаряда: проверь ману и порядок карт. У верстака доступна перестановка."
    } else if g.fuel < 20. {
        "Мало полётного топлива: приземлись на опору и дай запасу восстановиться."
    } else if g.can_edit() {
        "Верстак рядом: осмотри прогноз 5 секунд и порядок рун. Пауза не меняет мир."
    } else {
        "Укрытие срывает подготовку врага, но не отменяет уже выпущенный снаряд."
    }
}
pub(super) fn panel(
    commands: &mut Commands,
    font: &Handle<Font>,
    state: &Run,
    book: &Book,
    window: &Window,
    touch: bool,
) -> bool {
    if !state.menu && book.page == Page::None {
        return false;
    }
    let [l, t, r, b] = safe_layout(window);
    let short = window.height() < 560.;
    let small = if short { 11. } else { 14. };
    commands.spawn((MenuRoot,GlobalZIndex(30),Node{position_type:PositionType::Absolute,width:percent(100),height:percent(100),padding:UiRect{left:px(l+16.),right:px(r+16.),top:px(t+12.),bottom:px(b+12.)},align_items:AlignItems::Center,justify_content:JustifyContent::FlexEnd,..default()},BackgroundColor(Color::srgba(0.016,0.028,0.038,if state.menu{0.25}else{0.85})))).with_children(|root|{
        if state.menu && book.page==Page::None {
            root.spawn((Node{position_type:PositionType::Absolute,left:percent(5),top:percent(18),max_width:percent(45),flex_direction:FlexDirection::Column,row_gap:px(12),..default()},bevy::ui::FocusPolicy::Pass)).with_children(|brand|{
                brand.spawn(text("EMBERFIELD",font,if short{24.}else{38.}));
                brand.spawn(text("ПЕПЕЛЬНАЯ\nГЛУБИНА",font,if short{28.}else{44.}));
                brand.spawn(text("ЭКСПЕДИЦИЯ  /  0.77\n\nВода помнит путь.\nКамень помнит смену.",font,small));
            });
        }
        root.spawn((ModalPanel,Node{width:percent(if book.page==Page::None{45.}else{86.}),max_width:px(if book.page==Page::None{530.}else{950.}),padding:UiRect::all(px(if short{12.}else{24.})),flex_direction:FlexDirection::Column,row_gap:px(if short{5.}else{10.}),border:UiRect::all(px(1)),..default()},BackgroundColor(Color::srgba(0.035,0.075,0.09,0.97)),BorderColor::all(Color::srgb(0.45,0.52,0.40)))).with_children(|p|{
            let g=&state.cave;
            if !field_ui74::page(p,font,state,book,small) {match book.page {
                Page::None=>{
                    p.spawn(text("ПОСЛЕДНЯЯ СМЕНА",font,if short{17.}else{23.}));
                    p.spawn(text(if g.tick==0 {"Найди записи трёх контуров.\nВерни водосбору течение.\n\nОдин мир · связанные законы."}else{"Экспедиция остаётся в памяти\nдо закрытия приложения."},font,small));
                    button(p,font,if g.outcome!=Outcome::Playing{"ИТОГИ ЭКСПЕДИЦИИ"}else if g.tick==0{"НАЧАТЬ / ENTER"}else{"ПРОДОЛЖИТЬ / ENTER"},Action::Start);
                    small_button(p,font,"ВЫБРАТЬ SEED / НОВЫЙ МИР",Action::Book(Page::Seeds));
                    p.spawn(Node{column_gap:px(5),..default()}).with_children(|row|{small_button(row,font,"РУКОВОДСТВО",Action::Book(Page::Guide));small_button(row,font,"ЛЕТОПИСЬ",Action::Book(Page::Journal));});
                    p.spawn(Node{column_gap:px(5),..default()}).with_children(|row|{small_button(row,font,"ПОЛЕВАЯ СТАНЦИЯ",Action::Book(Page::Field));small_button(row,font,"НАСТРОЙКИ",Action::Book(Page::Settings));});
                    p.spawn(text("Забег не сохраняется на диск.\nСобственные мир, история и графика.",font,if short{10.}else{12.}));
                }
                Page::Guide=>{
                    p.spawn(text("ПОЛЕВОЕ РУКОВОДСТВО",font,21.));
                    p.spawn(text(if touch {"СЛЕВА: шаг / вверх — тяга. СПРАВА: прицел и выбранное действие.\nКнопки СOСУД и РУНЫ открывают операции без движения мира."}else{"A/D — шаг; SPACE/W — прыжок и тяга; мышь — прицел/действие.\n1–3/Q/E — жезл; G/F — набор/слив; B — сосуд; J — летопись."},font,small));
                    p.spawn(text("ВОДА + МАСЛО: смешиваются в сосуде, но слив можно разделить.\nОБЛИТЬСЯ: реальная вода у тела; масло не тратится вместо неё.\nДЫМ / ПАР: следи за воздухом. Холодный пар не обжигает.\nРУНЫ: порядок → расход маны → задержки → снаряд. Прогноз не обещает попадание.\nПЕЧАТИ: три контура — путь к полному финалу. Убежище действует один раз.\nМИР НА ПАУЗЕ: жидкости, огонь, фитили и противники остановлены.",font,small));
                    p.spawn(text("Неизвестные места не отмечаются заранее. Полёт и плавание — разные режимы.",font,small));
                }
                Page::Journal=>{
                    let chapter=book.chapter.min(g.journey.chapter());let note=book.note%NOTES.len();
                    p.spawn(text(CHAPTERS[chapter].0,font,if short{17.}else{21.}));
                    p.spawn(Node{width:percent(100),column_gap:px(12),..default()}).with_children(|row|{
                        row.spawn(Node{width:percent(49),flex_direction:FlexDirection::Column,row_gap:px(5),..default()}).with_children(|left|{left.spawn(text(CHAPTERS[chapter].1,font,small));});
                        row.spawn(Node{width:percent(49),flex_direction:FlexDirection::Column,row_gap:px(5),..default()}).with_children(|right|{
                            right.spawn(text(&format!("НАБЛЮДЕНИЕ {}/{} · {}",note+1,NOTES.len(),if g.journey.knows(note){NOTES[note].0}else{"НЕ ИЗУЧЕНО"}),font,small));
                            right.spawn(text(if g.journey.knows(note){NOTES[note].1}else{"Наблюдение появится после настоящего контакта или взаимодействия. Неизвестные материалы и враги не раскрываются."},font,small));
                        });
                    });
                    p.spawn(Node{column_gap:px(5),..default()}).with_children(|row|{small_button(row,font,"ЗАПИСЬ <",Action::Chapter(-1));small_button(row,font,"ЗАПИСЬ >",Action::Chapter(1));small_button(row,font,"НАБЛЮДЕНИЕ >",Action::NextNote);});
                    p.spawn(text(&g.journey.summary().replace('\n'," · "),font,if short{9.}else{12.}));
                }
                Page::Seeds=>{
                    p.spawn(text("ВЫБОР ЭКСПЕДИЦИИ",font,21.));
                    p.spawn(text(&format!("SEED {} · генератор {}\nОдинаковый seed повторяет исходный мир; рендер не тратит его случайность.",book.selected.unwrap_or(state.seed),emberfield_sim::cave_world::GENERATOR_VERSION),font,small));
                    p.spawn(Node{column_gap:px(6),..default()}).with_children(|row|{for seed in [0,1,2,41,42,778,123456,u32::MAX]{small_button(row,font,&seed.to_string(),Action::Seed(seed));}});

                    small_button(p,font,"ДРУГОЙ SEED",Action::Seed(hash(book.selected.unwrap_or(state.seed).wrapping_add(0x9e3779b9))));
                    button(p,font,"НАЧАТЬ ВЫБРАННЫЙ МИР",Action::NewSelected);
                    p.spawn(text("Не каждый seed одинаково прост. Текущая экспедиция будет заменена только после подтверждения.",font,small));
                }
                Page::Restart|Page::Retry=>{
                    p.spawn(text("ЗАМЕНИТЬ ЭКСПЕДИЦИЮ?",font,21.));p.spawn(text("Мир, здоровье, предметы и летопись текущего забега будут сброшены.\nЭто действие нельзя отменить. До подтверждения мир не изменяется.",font,small));
                    button(p,font,"ДА, НАЧАТЬ ЗАНОВО",if book.page==Page::Retry{Action::Retry}else{Action::CommitNew});
                }
                Page::Take(index)=>{
                    p.spawn(text("ПОДТВЕРЖДЕНИЕ ЗАМЕНЫ",font,21.));
                    if let Some(o)=g.offers.get(index){p.spawn(text(&format!("{} → слот {}\nЦена {} · в кошельке {}\nПредыдущий жезл остаётся в месте обмена до следующей покупки.\nТекущая мана и ожидание нового жезла учитываются.",o.name,state.wand+1,o.price,g.gold),font,small));p.spawn(text(&forecast73::acquired_line(&o.wand),font,small));button(p,font,"ПОДТВЕРДИТЬ ПОКУПКУ / ЗАМЕНУ",Action::ConfirmTake(index));}
                }
                Page::Vessel=>{
                    p.spawn(text("СОСУД · УПРАВЛЕНИЕ ЗАПАСОМ",font,21.));
                    p.spawn(text(&format!("{}\nСЛИВ: {} · ВОДЫ НА {} порций\nТепло содержимого {} / максимум клетки {}\nЭто игровые единицы, не градусы.",g.flask.label(),g.flask.outlet.name(),g.flask.doses(),g.flask.enthalpy(),g.flask.max_heat()),font,small));
                    p.spawn(Node{column_gap:px(6),..default()}).with_children(|row|{small_button(row,font,"ПЕРЕКЛЮЧИТЬ СЛОЙ",Action::Outlet);small_button(row,font,"ОБЛИТЬСЯ ВОДОЙ",Action::Douse);});
                    p.spawn(Node{column_gap:px(6),..default()}).with_children(|r|{small_button(r,font,if g.flask.metered{"СЛИВ: ПОРЦИЯ 16"}else{"СЛИВ: НЕПРЕРЫВНО"},Action::Metered);small_button(r,font,if g.flask.keep_water{"16 ВОДЫ: БЕРЕЧЬ"}else{"16 ВОДЫ: НЕ БЕРЕЧЬ"},Action::ReserveWater);});
                    p.spawn(text("Обливание выбирает режим. После закрытия удерживай действие, как при сливе.\nЗащита появляется от фактического контакта воды с телом, а не от нажатия кнопки.\nЗакрытое горлышко и пустой запас не создают воду. Масло остаётся в сосуде.",font,small));
                }
            _=>{}
            }}
            if book.page!=Page::None {small_button(p,font,"НАЗАД / ESC",Action::CloseBook);}
        });
    });
    true
}
