use bevy::input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::movement::Player;

#[derive(Component)]
pub struct CameraRig {
    pub distance: f32,
    pub height: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            distance: 14.0,
            height: 3.0,
            yaw: 0.7,
            pitch: 0.95,
        }
    }
}

const MIN_DISTANCE: f32 = 5.0;
const MAX_DISTANCE: f32 = 26.0;
// Almost horizon-level up to almost straight down. We stop just shy of
// FRAC_PI_2 so the view direction never goes exactly parallel to the "up"
// vector `look_at` uses, which would otherwise produce a degenerate rotation.
const MIN_PITCH: f32 = 0.08;
const MAX_PITCH: f32 = std::f32::consts::FRAC_PI_2 - 0.02;
const KEY_ROTATE_SPEED: f32 = 1.8;
const KEY_PITCH_SPEED: f32 = 1.2;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        CameraRig::default(),
        Transform::from_xyz(0.0, 10.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// A RuneScape-style orbit camera: it always follows the player's position,
/// but its yaw/pitch/zoom are controlled independently by the player (arrow
/// keys or a mouse drag), not tied to which way the character is facing.
pub fn update_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut wheel_events: MessageReader<MouseWheel>,
    player_query: Query<&Transform, (With<Player>, Without<CameraRig>)>,
    mut camera_query: Query<(&mut Transform, &mut CameraRig)>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };
    let Ok((mut camera_transform, mut rig)) = camera_query.single_mut() else {
        return;
    };

    if keys.pressed(KeyCode::ArrowLeft) {
        rig.yaw += KEY_ROTATE_SPEED * time.delta_secs();
    }
    if keys.pressed(KeyCode::ArrowRight) {
        rig.yaw -= KEY_ROTATE_SPEED * time.delta_secs();
    }
    if keys.pressed(KeyCode::ArrowUp) {
        rig.pitch = (rig.pitch + KEY_PITCH_SPEED * time.delta_secs()).clamp(MIN_PITCH, MAX_PITCH);
    }
    if keys.pressed(KeyCode::ArrowDown) {
        rig.pitch = (rig.pitch - KEY_PITCH_SPEED * time.delta_secs()).clamp(MIN_PITCH, MAX_PITCH);
    }

    if mouse_buttons.pressed(MouseButton::Right) || mouse_buttons.pressed(MouseButton::Middle) {
        let delta = mouse_motion.delta;
        rig.yaw -= delta.x * 0.005;
        rig.pitch = (rig.pitch - delta.y * 0.005).clamp(MIN_PITCH, MAX_PITCH);
    }

    for event in wheel_events.read() {
        let scroll = match event.unit {
            MouseScrollUnit::Line => event.y * 0.8,
            MouseScrollUnit::Pixel => event.y * 0.03,
        };
        rig.distance = (rig.distance - scroll).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    let orbit_rotation = Quat::from_euler(EulerRot::YXZ, rig.yaw, rig.pitch, 0.0);
    let offset = orbit_rotation * Vec3::new(0.0, 0.0, rig.distance);
    let focus = player_transform.translation + Vec3::Y * rig.height * 0.3;

    camera_transform.translation = player_transform.translation + offset + Vec3::Y * rig.height;
    camera_transform.look_at(focus, Vec3::Y);
}
