//! Persistent compact meters; geometry changes only when values/insets change.
use super::*;
pub(super) const TOP: f32 = 150.;
#[derive(Component)]
pub(super) struct MeterRoot;
#[derive(Component)]
pub(super) struct Fill(usize);
pub(super) fn setup(commands: &mut Commands) {
    commands
        .spawn((
            MeterRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(14.),
                top: px(TOP),
                width: px(144.),
                flex_direction: FlexDirection::Column,
                row_gap: px(3.),
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
        ))
        .with_children(|root| {
            for (i, color) in [
                Color::srgb(0.68, 0.40, 0.36),
                Color::srgb(0.40, 0.66, 0.64),
                Color::srgb(0.67, 0.61, 0.40),
                Color::srgb(0.38, 0.63, 0.74),
            ]
            .into_iter()
            .enumerate()
            {
                root.spawn((
                    Node {
                        width: percent(100.),
                        height: px(4.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.11, 0.13, 0.92)),
                    bevy::ui::FocusPolicy::Pass,
                ))
                .with_children(|p| {
                    p.spawn((
                        Fill(i),
                        Node {
                            width: percent(100.),
                            height: percent(100.),
                            ..default()
                        },
                        BackgroundColor(color),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                });
            }
        });
}
#[allow(clippy::type_complexity)]
pub(super) fn update(
    state: Res<Run>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut roots: Query<(&mut Node, &mut Visibility), (With<MeterRoot>, Without<Fill>)>,
    mut bars: Query<(&Fill, &mut Node), (Without<MeterRoot>, With<Fill>)>,
) {
    let [l, t, _, _] = safe_layout(&window);
    for (mut node, mut visible) in &mut roots {
        let mut next = node.clone();
        next.left = px(l + 14.);
        next.top = px(t + TOP);
        node.set_if_neq(next);
        visible.set_if_neq(if state.menu {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let w = &state.cave.wands[state.wand];
    let values = [
        state.cave.hp / 100.,
        w.mana / w.maximum,
        state.cave.fuel / 100.,
        state.cave.breath / 100.,
    ];
    for (fill, mut node) in &mut bars {
        let value = percent((values[fill.0].clamp(0., 1.) * 100.).round());
        if node.width != value {
            node.width = value;
        }
    }
}
