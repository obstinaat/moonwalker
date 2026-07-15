mod camera_controller;
mod planet;
mod player;
mod ui;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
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
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.55, 0.6, 0.75),
            brightness: 180.0,
            affects_lightmapped_meshes: true,
        })
        .insert_resource(ClearColor(Color::srgb(0.02, 0.02, 0.06)))
        .add_systems(
            Startup,
            (
                planet::spawn_planet,
                player::spawn_player.after(planet::spawn_planet),
                camera_controller::spawn_camera,
                ui::spawn_ui,
                spawn_sun,
            ),
        )
        .add_systems(
            Update,
            (
                player::move_player,
                camera_controller::update_camera.after(player::move_player),
                ui::update_fps_text,
            ),
        )
        .run();
}

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.4, 0.0)),
    ));
}
