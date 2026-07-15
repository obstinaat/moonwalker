use bevy::prelude::*;

use crate::planet::PlanetRadius;

#[derive(Component)]
pub struct Player {
    pub move_speed: f32,
    pub turn_speed: f32,
    pub jump_speed: f32,
    /// Height above the planet surface (0 = standing on the ground).
    pub height_above_surface: f32,
    pub vertical_velocity: f32,
    pub half_height: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            move_speed: 8.0,
            turn_speed: 2.6,
            jump_speed: 7.0,
            height_above_surface: 0.0,
            vertical_velocity: 0.0,
            half_height: 0.6,
        }
    }
}

const GRAVITY: f32 = 18.0;

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    planet_radius: Res<PlanetRadius>,
) {
    let player = Player::default();
    // Start at the north pole; local +Y already points away from the planet
    // center there, so the initial rotation can stay the identity.
    let start_pos = Vec3::Y * (planet_radius.0 + player.half_height);
    let body_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.35, 0.2),
        ..default()
    });
    let nose_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.85, 0.2),
        ..default()
    });
    let nose_mesh = meshes.add(Cone::new(0.15, 0.5).mesh());

    commands
        .spawn((
            player,
            Mesh3d(meshes.add(Capsule3d::new(0.4, player_capsule_length()))),
            MeshMaterial3d(body_material),
            Transform::from_translation(start_pos),
        ))
        .with_children(|parent| {
            // A little nose cone pointing along -Z (forward) so the player's
            // facing direction is visible while walking the planet.
            parent.spawn((
                Mesh3d(nose_mesh),
                MeshMaterial3d(nose_material),
                Transform::from_xyz(0.0, 0.0, -0.6)
                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            ));
        });
}

fn player_capsule_length() -> f32 {
    Player::default().half_height * 2.0
}

/// Moves the player along the surface of the planet using great-circle
/// (geodesic) motion: each step rotates both the player's position and
/// orientation rigidly around the planet's center, which keeps "up" aligned
/// with the local surface normal and "forward" tangent to the sphere.
pub fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    planet_radius: Res<PlanetRadius>,
    mut query: Query<(&mut Transform, &mut Player)>,
) {
    let Ok((mut transform, mut player)) = query.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    // Turning: rotate the player's facing around its own local up axis.
    let mut turn = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        turn += 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        turn -= 1.0;
    }
    if turn != 0.0 {
        transform.rotation *= Quat::from_rotation_y(turn * player.turn_speed * dt);
    }

    // Forward/back walking: move along a great circle on the sphere.
    let mut walk = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        walk += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        walk -= 1.0;
    }
    if walk != 0.0 {
        let up = transform.translation.normalize();
        let forward = transform.forward();
        // Keep the forward direction tangent to the sphere in case of drift.
        let forward = (*forward - up * forward.dot(up)).normalize_or_zero();
        if forward != Vec3::ZERO {
            let move_dir = forward * walk;
            let radius_from_center = transform.translation.length();
            let axis = up.cross(move_dir).normalize();
            let angle = player.move_speed * dt / radius_from_center;
            let rotation = Quat::from_axis_angle(axis, angle);
            transform.translation = rotation * transform.translation;
            transform.rotation = rotation * transform.rotation;
        }
    }

    // Jumping / gravity, applied along the current local up axis.
    let grounded = player.height_above_surface <= 0.0;
    if grounded && (keys.just_pressed(KeyCode::Space)) {
        player.vertical_velocity = player.jump_speed;
    }
    player.vertical_velocity -= GRAVITY * dt;
    player.height_above_surface = (player.height_above_surface + player.vertical_velocity * dt).max(0.0);
    if player.height_above_surface <= 0.0 {
        player.vertical_velocity = 0.0;
    }

    let up = transform.translation.normalize();
    let target_distance = planet_radius.0 + player.half_height + player.height_above_surface;
    transform.translation = up * target_distance;
}
