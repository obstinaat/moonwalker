mod camera;
mod interaction;
mod inventory;
mod messages;
mod movement;
mod skills;
mod ui;
mod world;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::picking::prelude::*;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Moonwalker".into(),
                // On web, render into the page's #bevy canvas and let it
                // fill its parent element instead of spawning its own.
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((FrameTimeDiagnosticsPlugin::default(), MeshPickingPlugin))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.6, 0.62, 0.7),
            brightness: 220.0,
            affects_lightmapped_meshes: true,
        })
        .insert_resource(ClearColor(Color::srgb(0.5, 0.7, 0.9)))
        .add_systems(
            Startup,
            (
                world::spawn_ground,
                interaction::spawn_scenery.after(world::spawn_ground),
                movement::spawn_player.after(world::spawn_ground),
                camera::spawn_camera,
                ui::spawn_ui,
                skills::setup_skills,
                inventory::setup_inventory,
                messages::setup_messages,
                interaction::setup_rng,
                spawn_sun,
            ),
        )
        .add_systems(
            Update,
            (
                world::draw_grid,
                movement::advance_player,
                interaction::start_pending_actions.after(movement::advance_player),
                interaction::tick_chopping.after(interaction::start_pending_actions),
                interaction::respawn_trees,
                camera::update_camera.after(movement::advance_player),
                ui::update_fps_text,
                ui::update_skill_text,
                ui::update_message_log,
                ui::update_inventory_ui,
            ),
        )
        .run();
}

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 9500.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.4, 0.0)),
    ));
}
