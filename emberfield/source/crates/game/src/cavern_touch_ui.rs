//! Screen-space controls: logical UI units, independent from world resolution.
use super::*;
#[derive(Resource)]
pub(super) struct Enabled(pub bool);
pub(super) fn initially_enabled() -> bool {
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    if std::env::var_os("EMBERFIELD_TOUCH_PREVIEW").is_some() {
        return true;
    }
    cfg!(target_os = "android")
}
#[derive(Component)]
pub(super) struct Ring(usize);
#[derive(Component)]
pub(super) struct Knob(usize);
#[derive(Component)]
pub(super) struct StickLabel(usize);
pub(super) fn setup(commands: &mut Commands, font: &Handle<Font>) {
    for i in 0..2 {
        commands.spawn((
            Ring(i),
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(px(1.5)),
                ..default()
            },
            BorderRadius::MAX,
            BorderColor::all(Color::srgba(0.57, 0.71, 0.68, 0.46)),
            BackgroundColor(Color::srgba(0.04, 0.10, 0.13, 0.20)),
            bevy::ui::FocusPolicy::Pass,
            GlobalZIndex(5),
        ));
        commands.spawn((
            Knob(i),
            Node {
                position_type: PositionType::Absolute,
                width: px(42),
                height: px(42),
                border: UiRect::all(px(1.)),
                ..default()
            },
            BorderRadius::MAX,
            BorderColor::all(Color::srgba(0.68, 0.77, 0.67, 0.65)),
            BackgroundColor(Color::srgba(0.25, 0.40, 0.40, 0.36)),
            bevy::ui::FocusPolicy::Pass,
            GlobalZIndex(6),
        ));
        commands.spawn((
            StickLabel(i),
            text(
                if i == 0 {
                    "ШАГ / ПОЛЁТ"
                } else {
                    "ПРИЦЕЛ / ОГОНЬ"
                },
                font,
                10.,
            ),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
            GlobalZIndex(5),
        ));
    }
}
#[allow(clippy::type_complexity)]
pub(super) fn update(
    enabled: Res<Enabled>,
    state: Res<Run>,
    sticks: Res<TwinSticks>,
    mut rings: Query<
        (&Ring, &mut Node, &mut Visibility, &mut BorderColor),
        (Without<Knob>, Without<StickLabel>),
    >,
    mut knobs: Query<
        (&Knob, &mut Node, &mut Visibility, &mut BackgroundColor),
        (Without<Ring>, Without<StickLabel>),
    >,
    mut labels: Query<
        (&StickLabel, &mut Node, &mut Visibility, &mut Text),
        (Without<Ring>, Without<Knob>),
    >,
) {
    let visible = enabled.0
        && !state.menu
        && !state.paused
        && state.cave.outcome == Outcome::Playing
        && state.focused;
    let visibility = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let radius = sticks.layout.radius;
    for (ring, mut node, mut vis, mut color) in &mut rings {
        vis.set_if_neq(visibility);
        let p = sticks.layout.centers[ring.0];
        let mut next = node.clone();
        next.left = px(p.x - radius);
        next.top = px(p.y - radius);
        next.width = px(radius * 2.);
        next.height = px(radius * 2.);
        node.set_if_neq(next);
        color.set_if_neq(BorderColor::all(if sticks.owned(ring.0) {
            Color::srgba(0.71, 0.77, 0.61, 0.80)
        } else {
            Color::srgba(0.48, 0.64, 0.63, 0.44)
        }));
    }
    for (knob, mut node, mut vis, mut bg) in &mut knobs {
        vis.set_if_neq(visibility);
        let p = sticks.layout.centers[knob.0] + sticks.displacement[knob.0] * radius * 0.68;
        let mut next = node.clone();
        next.left = px(p.x - 21.);
        next.top = px(p.y - 21.);
        node.set_if_neq(next);
        bg.set_if_neq(BackgroundColor(if knob.0 == 1 && sticks.firing() {
            Color::srgba(0.72, 0.52, 0.26, 0.7)
        } else if sticks.owned(knob.0) {
            Color::srgba(0.47, 0.55, 0.39, 0.60)
        } else {
            Color::srgba(0.20, 0.34, 0.36, 0.30)
        }));
    }
    for (label, mut node, mut vis, mut label_text) in &mut labels {
        if label.0 == 0 {
            let s = format!("ШАГ / ПОЛЁТ · {:.0}%", state.cave.fuel);
            if label_text.0 != s {
                label_text.0 = s;
            }
        }
        if label.0 == 1 {
            let s = match state.flask_mode {
                cave::flask::Action::None => "ПРИЦЕЛ / ОГОНЬ",
                cave::flask::Action::Fill => "СОСУД / НАБРАТЬ",
                cave::flask::Action::Pour => "СОСУД / ВЫЛИТЬ",
                cave::flask::Action::Douse => "СОСУД / ОБЛИТЬСЯ",
            };
            if label_text.0 != s {
                label_text.0 = s.to_owned();
            }
        }
        vis.set_if_neq(visibility);
        let p = sticks.layout.centers[label.0];
        let mut next = node.clone();
        next.left = px(p.x - radius);
        next.top = px(p.y - radius - 18.);
        node.set_if_neq(next);
    }
}
