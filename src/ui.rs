use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::inventory::{Inventory, INVENTORY_SLOTS};
use crate::messages::MessageLog;
use crate::skills::Skills;

#[derive(Component)]
pub struct FpsText;

#[derive(Component)]
pub struct SkillText;

#[derive(Component)]
pub struct MessageLogText;

#[derive(Component)]
pub struct InventorySlot(pub usize);

const SLOT_SIZE: f32 = 34.0;
const SLOT_GAP: f32 = 4.0;
const SLOTS_PER_ROW: usize = 4;

pub fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Left-click: walk / interact    Right-click + drag or arrows: rotate camera    Scroll: zoom"),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            left: Val::Px(12.0),
            max_width: Val::Px(520.0),
            ..default()
        },
    ));

    commands.spawn((
        FpsText,
        Text::new("FPS: --"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            ..default()
        },
    ));

    commands.spawn((
        SkillText,
        Text::new("Woodcutting  Lv 1  (0 xp)"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.9, 0.4)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));

    // Message log ("chatbox"), bottom-left above the control hint.
    commands.spawn((
        MessageLogText,
        Text::new(""),
        TextFont {
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgb(0.85, 0.85, 0.85)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(44.0),
            left: Val::Px(12.0),
            max_width: Val::Px(520.0),
            ..default()
        },
    ));

    // Inventory grid, bottom-right.
    let grid_width = SLOTS_PER_ROW as f32 * (SLOT_SIZE + SLOT_GAP);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            right: Val::Px(12.0),
            width: Val::Px(grid_width),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(SLOT_GAP),
            row_gap: Val::Px(SLOT_GAP),
            padding: UiRect::all(Val::Px(6.0)),
            ..default()
        })
        .insert(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)))
        .with_children(|parent| {
            for index in 0..INVENTORY_SLOTS {
                parent.spawn((
                    InventorySlot(index),
                    Node {
                        width: Val::Px(SLOT_SIZE),
                        height: Val::Px(SLOT_SIZE),
                        ..default()
                    },
                    BackgroundColor(empty_slot_color()),
                ));
            }
        });
}

fn empty_slot_color() -> Color {
    Color::srgba(1.0, 1.0, 1.0, 0.08)
}

pub fn update_fps_text(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut Text, With<FpsText>>,
) {
    let Ok(mut text) = query.single_mut() else {
        return;
    };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed());
    if let Some(fps) = fps {
        text.0 = format!("FPS: {fps:.0}");
    }
}

pub fn update_skill_text(skills: Res<Skills>, mut query: Query<&mut Text, With<SkillText>>) {
    if !skills.is_changed() {
        return;
    }
    let Ok(mut text) = query.single_mut() else {
        return;
    };
    text.0 = format!(
        "Woodcutting  Lv {}  ({} xp)",
        skills.woodcutting.level, skills.woodcutting.xp
    );
}

pub fn update_message_log(log: Res<MessageLog>, mut query: Query<&mut Text, With<MessageLogText>>) {
    if !log.is_changed() {
        return;
    }
    let Ok(mut text) = query.single_mut() else {
        return;
    };
    text.0 = log
        .messages
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
}

pub fn update_inventory_ui(
    inventory: Res<Inventory>,
    mut query: Query<(&InventorySlot, &mut BackgroundColor)>,
) {
    if !inventory.is_changed() {
        return;
    }
    for (slot, mut color) in &mut query {
        color.0 = match inventory.slots[slot.0] {
            Some(item) => item.color(),
            None => empty_slot_color(),
        };
    }
}
