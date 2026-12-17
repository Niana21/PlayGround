//! Combat UI lifetime is independent of disposable modal/menu roots.
//! Filled on creation, rate-limited live text, mutation only when values change.
use super::*;
#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Header,
    Dock,
}
#[derive(Component, Clone, Copy)]
pub(super) enum Label {
    Fill,
    Pour,
}
#[derive(Component, Clone, Copy)]
pub(super) struct WandSlot(pub usize);
#[derive(Component, Clone, Copy)]
pub(super) struct WandMana(pub usize);
/// Per-wand accent, matching the in-world wand tip colors.
fn wand_accent(i: usize) -> Color {
    match i {
        1 => Color::srgb(0.88, 0.59, 0.36),
        2 => Color::srgb(0.73, 0.60, 0.74),
        _ => Color::srgb(0.64, 0.80, 0.69),
    }
}
fn wand_slot(parent: &mut ChildSpawnerCommands, icons: &icons::Icons, i: usize, state: &Run) {
    let selected = i == state.wand;
    let mana = state.cave.wands[i].mana;
    let max = state.cave.wands[i].maximum.max(1.);
    parent
        .spawn((
            Button,
            Action::Wand(i),
            WandSlot(i),
            Node {
                width: px(46),
                height: px(46),
                border: UiRect::all(px(if selected { 2 } else { 1 })),
                ..default()
            },
            BorderRadius::all(px(5)),
            BackgroundColor(if selected {
                Color::srgba(0.09, 0.15, 0.12, 0.85)
            } else {
                Color::srgba(0.04, 0.08, 0.10, 0.55)
            }),
            BorderColor::all(if selected {
                Color::srgb(0.85, 0.74, 0.42)
            } else {
                wand_accent(i)
            }),
        ))
        .with_children(|slot| {
            slot.spawn((
                Node {
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(3),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            ))
            .with_children(|inner| {
                inner.spawn((
                    ImageNode {
                        image: icons.wand[i].clone(),
                        color: Color::WHITE,
                        ..default()
                    },
                    Node {
                        width: px(30),
                        height: px(30),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ));
                inner.spawn((
                    WandMana(i),
                    Node {
                        width: percent((mana / max * 100.).clamp(0., 100.) as usize),
                        height: px(3),
                        ..default()
                    },
                    BackgroundColor(wand_accent(i)),
                    BorderRadius::all(px(2)),
                ));
            });
        });
}

/// Dock face: gradient plate + pixel icon + label. One tap fires the action.
fn dock_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    icons: &icons::Icons,
    icon: Handle<Image>,
    label: &str,
    tag: Option<Label>,
    action: Action,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(px(9), px(7)),
                min_height: px(44),
                min_width: px(44),
                column_gap: px(6),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderRadius::all(px(7)),
            BackgroundColor(Color::srgb(0.13, 0.20, 0.23)),
            BorderColor::all(Color::srgb(0.45, 0.55, 0.48)),
        ))
        .with_children(|p| {
            p.spawn((
                ImageNode {
                    image: icons.plate.clone(),
                    color: Color::srgb(0.32, 0.46, 0.44),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: px(0),
                    bottom: px(0),
                    ..default()
                },
                BorderRadius::all(px(7)),
                bevy::ui::FocusPolicy::Pass,
            ));
            p.spawn((
                ImageNode {
                    image: icon,
                    color: Color::WHITE,
                    ..default()
                },
                Node {
                    width: px(22),
                    height: px(22),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            ));
            match tag {
                Some(l) => p.spawn((text(label, font, 12.), l)),
                None => p.spawn(text(label, font, 12.)),
            };
        });
}
fn root_node(part: Part, size: Vec2, insets: [f32; 4], menu: bool, _touch: bool) -> Node {
    let [l, t, r, _b] = insets;
    let mut n = Node {
        position_type: PositionType::Absolute,
        display: if menu { Display::None } else { Display::Flex },
        ..default()
    };
    match part {
        Part::Header => {
            n.left = px(l + 14.);
            n.top = px(t + 12.);
            n.max_width = percent(if size.x < 1000. { 48. } else { 40. });
            n.padding = UiRect::all(px(7.));
        }
        Part::Dock => {
            n.right = px(r + 12.);
            n.top = px(t + 12.);
            n.width = px(((size.x - l - r) * 0.46 - 12.).max(1.));
            n.row_gap = px(5.);
            n.align_items = AlignItems::FlexEnd;
            n.flex_direction = FlexDirection::Column;
        }
    }
    n
}
fn label_value(label: Label, state: &Run) -> String {
    match label {
        Label::Fill => String::from(if state.flask_mode == cave::flask::Action::Fill {
            "> НАБОР"
        } else {
            "G · НАБОР"
        }),
        Label::Pour => String::from(if state.flask_mode == cave::flask::Action::Pour {
            "> ЛИТЬ"
        } else {
            "F · ЛИТЬ"
        }),
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    mut commands: Commands,
    state: Res<Run>,
    font: Res<Typeface>,
    icons: Res<icons::Icons>,
    touch: Res<touch_ui::Enabled>,
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut initialized: Local<bool>,
    mut elapsed: Local<f32>,
    mut roots: Query<(&Part, &mut Node), Without<WandMana>>,
    mut hud: Query<(&mut Text, &mut TextFont), (With<Hud>, Without<FlaskHud>, Without<Label>)>,
    mut flask: Query<(&mut Text, &mut TextFont), (With<FlaskHud>, Without<Hud>, Without<Label>)>,
    mut labels: Query<(&Label, &mut Text), (Without<Hud>, Without<FlaskHud>)>,
    mut slots: Query<(&WandSlot, &mut BorderColor, &mut BackgroundColor), Without<WandMana>>,
    mut bars: Query<(&WandMana, &mut Node), (Without<WandSlot>, Without<Part>)>,
) {
    let size = Vec2::new(window.width(), window.height());
    let insets = safe_layout(&window);
    let compact = size.x < 1000.;
    let header_size = if compact { 11. } else { 13. };
    let flask_size = if compact { 10. } else { 12. };
    *elapsed += time.delta_secs();
    let refresh = !*initialized || state.dirty || *elapsed >= 0.1;
    if refresh {
        *elapsed = 0.;
    }
    if !*initialized {
        *initialized = true;
        commands
            .spawn((
                Part::Header,
                root_node(Part::Header, size, insets, state.menu, touch.0),
                BackgroundColor(Color::srgba(0.025, 0.055, 0.075, 0.58)),
                bevy::ui::FocusPolicy::Pass,
            ))
            .with_children(|p| {
                p.spawn((text(&combat_text(&state), &font.0, header_size), Hud));
            });
        commands
            .spawn((
                Part::Dock,
                root_node(Part::Dock, size, insets, state.menu, touch.0),
            ))
            .with_children(|dock| {
                dock.spawn(Node {
                    column_gap: px(5),
                    ..default()
                })
                .with_children(|row| {
                    for i in 0..3 {
                        wand_slot(row, &icons, i, &state);
                    }
                });
                dock.spawn(Node {
                    column_gap: px(5),
                    ..default()
                })
                .with_children(|row| {
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.chart.clone(),
                        "КАРТА",
                        None,
                        Action::Chart,
                    );
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.runes.clone(),
                        "РУНЫ",
                        None,
                        Action::Workshop,
                    );
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.menu.clone(),
                        "МЕНЮ",
                        None,
                        Action::Pause,
                    );
                });
                dock.spawn(Node {
                    column_gap: px(5),
                    ..default()
                })
                .with_children(|row| {
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.kick.clone(),
                        "ТОЛЧОК",
                        None,
                        Action::Kick,
                    );
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.probe.clone(),
                        "ПРОБА",
                        None,
                        Action::Probe,
                    );
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.fill.clone(),
                        &label_value(Label::Fill, &state),
                        Some(Label::Fill),
                        Action::Flask(cave::flask::Action::Fill),
                    );
                    dock_button(
                        row,
                        &font.0,
                        &icons,
                        icons.pour.clone(),
                        &label_value(Label::Pour, &state),
                        Some(Label::Pour),
                        Action::Flask(cave::flask::Action::Pour),
                    );
                });
                dock.spawn((
                    text(
                        &flask_hud_text(&state.cave.flask, state.flask_mode),
                        &font.0,
                        flask_size,
                    ),
                    FlaskHud,
                    Node {
                        width: percent(100.),
                        ..default()
                    },
                    TextLayout::new_with_justify(Justify::Right),
                ));
            });
        return;
    }
    for (part, mut n) in &mut roots {
        n.set_if_neq(root_node(*part, size, insets, state.menu, touch.0));
    }
    for (mut t, mut f) in &mut hud {
        if refresh {
            t.set_if_neq(Text::new(combat_text(&state)));
        }
        if f.font_size != header_size {
            f.font_size = header_size;
        }
    }
    for (mut t, mut f) in &mut flask {
        if refresh {
            t.set_if_neq(Text::new(flask_hud_text(
                &state.cave.flask,
                state.flask_mode,
            )));
        }
        if f.font_size != flask_size {
            f.font_size = flask_size;
        }
    }
    if state.dirty {
        for (label, mut t) in &mut labels {
            t.set_if_neq(Text::new(label_value(*label, &state)));
        }
    }
    if refresh {
        for (slot, mut border, mut bg) in &mut slots {
            let selected = slot.0 == state.wand;
            border.set_if_neq(BorderColor::all(if selected {
                Color::srgb(0.85, 0.74, 0.42)
            } else {
                wand_accent(slot.0)
            }));
            bg.set_if_neq(BackgroundColor(if selected {
                Color::srgba(0.09, 0.15, 0.12, 0.85)
            } else {
                Color::srgba(0.04, 0.08, 0.10, 0.55)
            }));
        }
        for (bar, mut node) in &mut bars {
            let w = &state.cave.wands[bar.0];
            let next = Node {
                width: percent(((w.mana / w.maximum.max(1.)) * 100.).clamp(0., 100.) as usize),
                height: px(3),
                ..default()
            };
            node.set_if_neq(next);
        }
    }
}
#[cfg(all(debug_assertions, not(target_os = "android")))]
pub(super) fn audit(
    state: Res<Run>,
    hud: Query<(Entity, &Text), With<Hud>>,
    roots: Query<(Entity, &Part)>,
    flask: Query<(&ComputedNode, &UiGlobalTransform), With<FlaskHud>>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    if std::env::var_os("EMBERFIELD_HUD_AUDIT63").is_none() {
        return;
    }
    let dock = roots
        .iter()
        .find_map(|(e, p)| matches!(p, Part::Dock).then_some(e));
    let inside = flask.iter().all(|(n, t)| {
        let half = n.size() * 0.5;
        let c = t.translation;
        c.x - half.x >= -1.
            && c.x + half.x <= window.physical_width() as f32 + 1.
            && c.y - half.y >= -1.
            && c.y + half.y <= window.physical_height() as f32 + 1.
    });
    eprintln!(
        "HUD63_AUDIT {}",
        serde_json::json!({"menu":state.menu,"hud_count":hud.iter().len(),"nonempty":hud.iter().filter(|(_,t)|!t.0.is_empty()).count(),"hud_entity":hud.iter().next().map(|(e,_)|format!("{e:?}")),"dock_entity":dock.map(|e|format!("{e:?}")),"dock_count":roots.iter().filter(|(_,p)|matches!(p,Part::Dock)).count(),"flask_inside":inside})
    );
}
fn combat_text(state: &Run) -> String {
    let g = &state.cave;
    let active = &g.wands[state.wand];
    let status = if g.burning > 0. {
        format!("ГОРЕНИЕ {:.1}с", g.burning)
    } else if g.breath < 80. {
        format!("ВОЗДУХ {:.0}%", g.breath)
    } else if g.pos.y >= cave::depth::DEEP_GATE_Y {
        String::from("ПОРТАЛ ВНИЗ ОТКРЫТ · РУКА → ГЛУБЖЕ")
    } else if g
        .offers
        .iter()
        .enumerate()
        .any(|(i, _)| g.offer_in_reach(i))
    {
        String::from("РЯДОМ ЖЕЗЛ · РУНЫ / TAB")
    } else if g.wetness >= cave::combat_materials::ACTIVE {
        format!("ВЛАЖНО {:.0}%", g.wetness * 100.)
    } else if g.oil_coat >= cave::combat_materials::ACTIVE {
        format!("МАСЛО {:.0}%", g.oil_coat * 100.)
    } else if g.blood_coat >= cave::combat_materials::ACTIVE {
        format!("КРОВЬ {:.0}%", g.blood_coat * 100.)
    } else {
        String::new()
    };
    let probe = (4..=27).find_map(|d| {
        let at = g.pos + g.aim * d as f32;
        let m = g.field.get(at.x as i32, at.y as i32);
        if m != Matter::Air {
            Some((
                m,
                g.field.hot(at.x as i32, at.y as i32),
                g.field.heat_at(at.x as i32, at.y as i32),
            ))
        } else {
            None
        }
    });
    let matter = probe.map_or_else(
        || String::from("ВОЗДУХ"),
        |(m, hot, heat)| {
            format!(
                "{}{}",
                m.name(),
                if hot {
                    " · ГОРИТ"
                } else if heat >= 240 {
                    " · ОПАСНО ГОРЯЧО"
                } else if heat >= 112 {
                    " · НАГРЕТО"
                } else {
                    ""
                }
            )
        },
    );
    let enemy_status = g
        .foes
        .iter()
        .filter(|f| {
            f.hp > 0.
                && (f.pos - g.pos).length_sq() < 80_f32.powi(2)
                && !f.coating.name().is_empty()
                && cave::flask::visible(&g.field, g.pos, f.pos)
                && cave::sight::clear(&g.field, view67::Vision::eye(g), f.pos)
                && cave::sight::clear(&g.field, view67::Vision::eye(g), f.pos + V2::new(0., -6.))
        })
        .min_by(|a, b| {
            (a.pos - g.pos)
                .length_sq()
                .total_cmp(&(b.pos - g.pos).length_sq())
        })
        .map(|f| {
            format!(
                "\nЦЕЛЬ: {} · {}",
                cave::creatures::name(f.kind),
                f.coating.name()
            )
        })
        .unwrap_or_default();
    format!(
        "{} · ЭТАЖ {} · SEED {}\nЖИЗНЬ {:.0} · МАНА {:.0}/{:.0} · ПОЛЁТ {:.0}%\nПЕЧАТИ {}/3 · ЗОЛОТО {} · {}\nСРЕДА: {}\nМЕСТО: {}{}\nЗАДАЧА: {}",
        if g.pos.y < cave::surface::HEIGHT as f32 {
            "ПОВЕРХНОСТЬ · ВХОД В ШТОЛЬНЮ"
        } else {
            emberfield_sim::cave_world::Province::at(g.world.seed, g.pos.x as i32, g.pos.y as i32)
                .name()
        },
        g.depth,
        g.world.seed,
        g.hp,
        active.mana,
        active.maximum,
        g.fuel,
        g.relics.iter().filter(|v| **v).count(),
        g.gold,
        status,
        matter,
        emberfield_sim::cave_world::reaches::at(&g.world, g.pos).map_or_else(
            || g.world
                .landmarks
                .iter()
                .find(|s| s.room == g.world.room_at(g.pos))
                .map_or(g.world.rooms[g.world.room_at(g.pos)].scene.name(), |s| s
                    .name()),
            |s| s.name()
        ),
        enemy_status,
        g.objective()
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let cave = Cave::new(41);
        let cam = camera_at(cave.pos);
        let previous_pos = cave.pos;
        let mut app = App::new();
        app.insert_resource(Run {
            cave,
            acc: 0.,
            cam,
            menu: true,
            paused: false,
            dirty: true,
            focused: true,
            wand: 0,
            flask_mode: cave::flask::Action::None,
            seed: 41,
            layout: Vec2::ZERO,
            pending_jump: false,
            block_pointer: false,
            editor: false,
            trading: false,
            chart: false,
            previous_pos,
        })
        .insert_resource(Typeface(Handle::default()))
        .insert_resource({
            let mut images = Assets::<Image>::default();
            icons::setup(&mut images)
        })
        .insert_resource(touch_ui::Enabled(true))
        .insert_resource(Time::<()>::default())
        .init_resource::<expedition73::Book>()
        .init_resource::<Metrics>()
        .add_systems(Update, (update, interface).chain());
        app.world_mut().spawn((
            Window {
                resolution: (768, 432).into(),
                ..default()
            },
            PrimaryWindow,
        ));
        app
    }
    fn ids(app: &mut App) -> (Entity, Entity) {
        let w = app.world_mut();
        let h = w.query_filtered::<Entity, With<Hud>>().single(w).unwrap();
        let dock = w
            .query::<(Entity, &Part)>()
            .iter(w)
            .find_map(|(e, p)| matches!(p, Part::Dock).then_some(e))
            .unwrap();
        (h, dock)
    }
    #[test]
    fn first_spawn_and_first_active_frame_have_filled_text() {
        let mut a = app();
        a.update();
        let id = ids(&mut a).0;
        let initial = a.world().get::<Text>(id).unwrap().0.clone();
        assert!(initial.contains("ЖИЗНЬ 100"));
        {
            let mut r = a.world_mut().resource_mut::<Run>();
            r.menu = false;
            r.dirty = true;
        }
        a.update();
        assert_eq!(ids(&mut a).0, id);
        assert_eq!(a.world().get::<Text>(id).unwrap().0, initial);
        let w = a.world_mut();
        assert!(
            w.query::<(&Part, &Node)>()
                .iter(w)
                .all(|(_, n)| n.display == Display::Flex || matches!(n.bottom, Val::Px(_)))
        );
    }
    #[test]
    fn two_hundred_dirty_modal_and_selection_updates_preserve_identity() {
        let mut a = app();
        a.update();
        let pair = ids(&mut a);
        for i in 0..200 {
            {
                let mut r = a.world_mut().resource_mut::<Run>();
                r.menu = i % 17 == 0;
                r.paused = i % 3 == 0;
                r.dirty = true;
                r.wand = i % 3;
                r.flask_mode = if i % 2 == 0 {
                    cave::flask::Action::Fill
                } else {
                    cave::flask::Action::Pour
                };
            }
            a.update();
            assert_eq!(ids(&mut a), pair);
            assert!(!a.world().get::<Text>(pair.0).unwrap().0.is_empty());
            let w = a.world_mut();
            let r = w.resource::<Run>();
            let wand = r.wand;
            let fill = r.flask_mode == cave::flask::Action::Fill;
            for (l, t) in w.query::<(&Label, &Text)>().iter(w) {
                match l {
                    Label::Fill => assert_eq!(t.0.starts_with('>'), fill),
                    Label::Pour => assert_eq!(t.0.starts_with('>'), !fill),
                }
            }
            let w = a.world_mut();
            for (slot, border) in w.query::<(&WandSlot, &BorderColor)>().iter(w) {
                let selected = slot.0 == wand;
                assert_eq!(border.top == Color::srgb(0.85, 0.74, 0.42), selected);
            }
        }
    }
    #[test]
    fn dock_slots_carry_wand_icons_and_plate_faces() {
        let mut a = app();
        a.update();
        let w = a.world_mut();
        let wand_ids: Vec<_> = w
            .resource::<icons::Icons>()
            .wand
            .iter()
            .map(|h| h.id())
            .collect();
        let plate_id = w.resource::<icons::Icons>().plate.id();
        let mut wand_icons = 0;
        let mut plates = 0;
        for n in w.query::<&ImageNode>().iter(w) {
            if wand_ids.contains(&n.image.id()) {
                wand_icons += 1;
            }
            if n.image.id() == plate_id {
                plates += 1;
            }
        }
        assert_eq!(wand_icons, 3);
        assert!(plates >= 7, "dock buttons must face the gradient plate");
    }
    #[test]
    fn dirty_selection_refreshes_text_without_waiting_a_tenth_second() {
        let mut a = app();
        a.update();
        let id = ids(&mut a).0;
        {
            let mut r = a.world_mut().resource_mut::<Run>();
            r.menu = false;
            r.cave.hp = 37.;
            r.dirty = true;
        }
        a.update();
        assert!(a.world().get::<Text>(id).unwrap().0.contains("ЖИЗНЬ 37"));
    }
    #[test]
    fn live_text_refresh_is_bounded() {
        let mut a = app();
        a.update();
        a.update();
        let id = ids(&mut a).0;
        a.world_mut().resource_mut::<Run>().cave.hp = 42.;
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(40));
        a.update();
        assert!(a.world().get::<Text>(id).unwrap().0.contains("ЖИЗНЬ 100"));
        a.update();
        assert!(a.world().get::<Text>(id).unwrap().0.contains("ЖИЗНЬ 100"));
        a.update();
        assert!(a.world().get::<Text>(id).unwrap().0.contains("ЖИЗНЬ 42"));
    }
    #[test]
    fn unchanged_text_does_not_trigger_ecs_change_detection() {
        #[derive(Resource, Default)]
        struct Changes(usize);
        fn count(q: Query<Ref<Text>, With<Hud>>, mut n: ResMut<Changes>) {
            if q.iter().any(|t| t.is_changed()) {
                n.0 += 1;
            }
        }
        let mut a = app();
        a.init_resource::<Changes>();
        a.add_systems(Update, count.after(interface));
        a.update();
        let initial = a.world().resource::<Changes>().0;
        assert_eq!(initial, 1);
        // Include repeated due refreshes: formatting an equal value must not dirty Text.
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(110));
        for _ in 0..20 {
            a.update();
        }
        assert_eq!(a.world().resource::<Changes>().0, initial);
    }
    #[test]
    fn modal_layer_is_above_persistent_ui_after_entity_recycling() {
        let mut a = app();
        a.update();
        let pair = ids(&mut a);
        for mode in [0, 1, 2, 3, 2, 1, 0] {
            {
                let mut r = a.world_mut().resource_mut::<Run>();
                r.menu = mode == 0;
                r.paused = true;
                r.editor = mode == 1;
                r.chart = mode == 2;
                r.dirty = true;
            }
            a.update();
            assert_eq!(ids(&mut a), pair);
            let w = a.world_mut();
            let panels: Vec<_> = w
                .query_filtered::<Entity, With<ModalPanel>>()
                .iter(w)
                .collect();
            assert!(!panels.is_empty());
            for panel in panels {
                let mut e = panel;
                let mut layer = None;
                for _ in 0..24 {
                    if let Some(z) = w.get::<GlobalZIndex>(e) {
                        layer = Some(z.0);
                        break;
                    }
                    if let Some(p) = w.get::<ChildOf>(e) {
                        e = p.parent();
                    } else {
                        break;
                    }
                }
                assert!(
                    layer.is_some_and(|z| z > 5),
                    "Modal must cover dock,meters,and z5 touch UI, regardless of entity id reuse"
                );
            }
        }
    }
    #[test]
    fn resize_updates_existing_fonts_and_root_safe_insets() {
        let mut a = app();
        a.update();
        let pair = ids(&mut a);
        {
            let w = a.world_mut();
            w.query::<&mut Window>()
                .single_mut(w)
                .unwrap()
                .resolution
                .set(1536., 864.);
        }
        a.update();
        assert_eq!(ids(&mut a), pair);
        assert_eq!(a.world().get::<TextFont>(pair.0).unwrap().font_size, 13.);
        let n = root_node(
            Part::Dock,
            Vec2::new(768., 432.),
            [23., 17., 31., 19.],
            false,
            true,
        );
        assert_eq!(n.right, px(43.));
        assert_eq!(n.top, px(29.));
        assert_eq!(n.width, px((768. - 23. - 31.) * 0.46 - 12.));
        assert_eq!(
            root_node(Part::Header, Vec2::new(768., 432.), [0.; 4], true, true).display,
            Display::None
        );
    }
    #[test]
    fn combat_text_reports_blood_coating_after_wet_and_oil() {
        let mut a = app();
        {
            let mut r = a.world_mut().resource_mut::<Run>();
            r.cave.wetness = 0.;
            r.cave.oil_coat = 0.;
            r.cave.blood_coat = 1.;
        }
        let t = combat_text(a.world().resource::<Run>());
        assert!(t.contains("КРОВЬ 100%"), "status was: {t}");
        {
            let mut r = a.world_mut().resource_mut::<Run>();
            r.cave.wetness = 0.;
            r.cave.oil_coat = 1.;
            r.cave.blood_coat = 1.;
        }
        assert!(
            combat_text(a.world().resource::<Run>()).contains("МАСЛО"),
            "oil keeps priority over blood"
        );
        {
            let mut r = a.world_mut().resource_mut::<Run>();
            r.cave.wetness = 1.;
            r.cave.oil_coat = 0.;
            r.cave.blood_coat = 1.;
        }
        assert!(
            combat_text(a.world().resource::<Run>()).contains("ВЛАЖНО"),
            "wet keeps priority over blood"
        );
    }
}
