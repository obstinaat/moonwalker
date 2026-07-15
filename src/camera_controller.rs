use bevy::input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::player::Player;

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
            distance: 9.0,
            height: 2.5,
            yaw: 0.0,
            pitch: 0.35,
        }
    }
}

const MIN_DISTANCE: f32 = 3.0;
const MAX_DISTANCE: f32 = 20.0;
const MIN_PITCH: f32 = -1.3;
const MAX_PITCH: f32 = 1.3;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        CameraRig::default(),
        Transform::from_xyz(0.0, 5.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Orbits and follows the player around the planet, keeping the camera's
/// "up" aligned with the player's local surface normal so it never rolls
/// strangely as the player walks over the horizon.
pub fn update_camera(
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

    if mouse_buttons.pressed(MouseButton::Right) {
        let delta = mouse_motion.delta;
        rig.yaw -= delta.x * 0.005;
        rig.pitch = (rig.pitch - delta.y * 0.005).clamp(MIN_PITCH, MAX_PITCH);
    }

    for event in wheel_events.read() {
        let scroll = match event.unit {
            MouseScrollUnit::Line => event.y * 0.6,
            MouseScrollUnit::Pixel => event.y * 0.02,
        };
        rig.distance = (rig.distance - scroll).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    let player_up = player_transform.rotation * Vec3::Y;
    let orbit_rotation =
        player_transform.rotation * Quat::from_euler(EulerRot::YXZ, rig.yaw, rig.pitch, 0.0);
    let offset = orbit_rotation * Vec3::new(0.0, 0.0, rig.distance);

    let target = player_transform.translation + player_up * rig.height * 0.4;
    camera_transform.translation = player_transform.translation + offset + player_up * rig.height;
    camera_transform.look_at(target, player_up);
}
