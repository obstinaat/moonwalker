use bevy::picking::prelude::*;
use bevy::prelude::*;

use crate::inventory::{Inventory, ItemKind};
use crate::messages::MessageLog;
use crate::movement::{path_to_adjacent, ActiveAction, PendingAction, Player};
use crate::skills::{Skills, XpTable};
use crate::world::{GridPos, WorldGrid};

const CHOP_INTERVAL_SECS: f32 = 1.6;
const CHOP_SUCCESS_CHANCE: f32 = 0.7;
const TREE_FELL_CHANCE: f32 = 0.12;
const TREE_RESPAWN_SECS: f32 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeState {
    Standing,
    Stump,
}

pub struct TreeVisuals {
    pub canopy_mesh: Handle<Mesh>,
    pub canopy_material: Handle<StandardMaterial>,
    pub stump_mesh: Handle<Mesh>,
    pub stump_material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct TreeResource {
    pub grid_pos: GridPos,
    pub state: TreeState,
    pub respawn_timer: Timer,
    pub visuals: TreeVisuals,
}

#[derive(Component)]
pub struct Npc;

/// A small deterministic PRNG so gameplay rolls don't need an extra crate
/// dependency (std::time is unavailable on the bare wasm32 target we ship).
#[derive(Resource)]
pub struct GameRng(u64);

impl GameRng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        let v = (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        v < probability
    }
}

pub fn setup_rng(mut commands: Commands) {
    commands.insert_resource(GameRng(0x2545_F491_4F6C_DD1D));
}

pub fn spawn_scenery(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut grid: ResMut<WorldGrid>,
) {
    let canopy_mesh = meshes.add(Cone::new(0.9, 2.2).mesh());
    let canopy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.4, 0.18),
        ..default()
    });
    let trunk_mesh = meshes.add(Cylinder::new(0.22, 1.4).mesh());
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.27, 0.15),
        ..default()
    });
    let stump_mesh = meshes.add(Cylinder::new(0.3, 0.3).mesh());
    let stump_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.24, 0.14),
        ..default()
    });

    // A small cluster of trees near spawn, offset so the player's starting
    // tile stays clear.
    let tree_tiles: &[(i32, i32)] = &[
        (3, 2), (4, 2), (3, 4), (5, 3), (4, 5),
        (6, 5), (2, 6), (7, 3), (5, 6), (3, 7),
        (-4, 3), (-5, 4), (-3, 5), (-6, 2),
    ];

    for &(x, z) in tree_tiles {
        let grid_pos = GridPos::new(x, z);
        grid.blocked.insert((x, z));
        let center = grid_pos.center();

        commands
            .spawn((
                Mesh3d(canopy_mesh.clone()),
                MeshMaterial3d(canopy_material.clone()),
                Transform::from_translation(center + Vec3::Y * 1.7),
                TreeResource {
                    grid_pos,
                    state: TreeState::Standing,
                    respawn_timer: Timer::from_seconds(TREE_RESPAWN_SECS, TimerMode::Once),
                    visuals: TreeVisuals {
                        canopy_mesh: canopy_mesh.clone(),
                        canopy_material: canopy_material.clone(),
                        stump_mesh: stump_mesh.clone(),
                        stump_material: stump_material.clone(),
                    },
                },
            ))
            .observe(on_tree_click);

        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_translation(center + Vec3::Y * 0.7),
        ));
    }

    // A friendly NPC to greet, north-west of spawn.
    let npc_pos = GridPos::new(-3, -3);
    grid.blocked.insert((npc_pos.x, npc_pos.z));
    commands
        .spawn((
            Npc,
            Mesh3d(meshes.add(Capsule3d::new(0.32, 0.9))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.25, 0.4, 0.85),
                ..default()
            })),
            Transform::from_translation(npc_pos.center() + Vec3::Y * 0.8),
        ))
        .observe(on_npc_click);
}

fn on_tree_click(
    click: On<Pointer<Click>>,
    grid: Res<WorldGrid>,
    tree_query: Query<&TreeResource>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut log: ResMut<MessageLog>,
) {
    if click.event.button != PointerButton::Primary {
        return;
    }
    let tree_entity = click.entity;
    let Ok(tree) = tree_query.get(tree_entity) else {
        return;
    };
    if tree.state != TreeState::Standing {
        log.push("There's nothing left to chop.");
        return;
    }
    let Ok((transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let start = GridPos::from_world(transform.translation);
    match path_to_adjacent(&grid, start, tree.grid_pos) {
        Some(path) => {
            player.cancel_all();
            player.path = path.into_iter().map(GridPos::center).collect();
            player.pending_action = Some(PendingAction::Chop(tree_entity));
        }
        None => log.push("You can't reach that tree."),
    }
}

fn on_npc_click(
    click: On<Pointer<Click>>,
    grid: Res<WorldGrid>,
    npc_query: Query<&Transform, With<Npc>>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut log: ResMut<MessageLog>,
) {
    if click.event.button != PointerButton::Primary {
        return;
    }
    let npc_entity = click.entity;
    let Ok(npc_transform) = npc_query.get(npc_entity) else {
        return;
    };
    let Ok((transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let start = GridPos::from_world(transform.translation);
    let npc_tile = GridPos::from_world(npc_transform.translation);
    match path_to_adjacent(&grid, start, npc_tile) {
        Some(path) => {
            player.cancel_all();
            player.path = path.into_iter().map(GridPos::center).collect();
            player.pending_action = Some(PendingAction::Greet(npc_entity));
        }
        None => log.push("You can't reach them."),
    }
}

/// Once the player arrives at the tile adjacent to their target, this starts
/// whatever action they queued up (chopping, greeting, ...).
pub fn start_pending_actions(
    mut player_query: Query<&mut Player>,
    tree_query: Query<&TreeResource>,
    mut log: ResMut<MessageLog>,
) {
    let Ok(mut player) = player_query.single_mut() else {
        return;
    };
    if !player.path.is_empty() {
        return;
    }
    let Some(pending) = player.pending_action.take() else {
        return;
    };
    match pending {
        PendingAction::Chop(tree_entity) => {
            if let Ok(tree) = tree_query.get(tree_entity) {
                if tree.state == TreeState::Standing {
                    player.current_action = Some(ActiveAction::Chopping {
                        tree: tree_entity,
                        timer: Timer::from_seconds(CHOP_INTERVAL_SECS, TimerMode::Repeating),
                    });
                    log.push("You swing your axe at the tree.");
                } else {
                    log.push("That tree has already been cut down.");
                }
            }
        }
        PendingAction::Greet(_) => {
            log.push("You greet the stranger.");
        }
    }
}

pub fn tick_chopping(
    time: Res<Time>,
    mut rng: ResMut<GameRng>,
    mut player_query: Query<&mut Player>,
    mut tree_query: Query<(&mut TreeResource, &mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>)>,
    mut grid: ResMut<WorldGrid>,
    mut inventory: ResMut<Inventory>,
    mut skills: ResMut<Skills>,
    xp_table: Res<XpTable>,
    mut log: ResMut<MessageLog>,
) {
    let Ok(mut player) = player_query.single_mut() else {
        return;
    };
    let Some(ActiveAction::Chopping { tree, timer }) = &mut player.current_action else {
        return;
    };
    let tree_entity = *tree;
    timer.tick(time.delta());
    if !timer.just_finished() {
        return;
    }

    let Ok((mut tree_res, mut mesh, mut material)) = tree_query.get_mut(tree_entity) else {
        player.current_action = None;
        return;
    };
    if tree_res.state != TreeState::Standing {
        player.current_action = None;
        return;
    }

    if !rng.chance(CHOP_SUCCESS_CHANCE) {
        return;
    }

    if !inventory.add_item(ItemKind::Logs) {
        log.push("Your inventory is full.");
        player.current_action = None;
        return;
    }

    log.push("You get some logs.");
    if let Some(new_level) = skills.add_woodcutting_xp(25, &xp_table) {
        log.push(format!(
            "Congratulations, you've reached Woodcutting level {new_level}!"
        ));
    }

    if rng.chance(TREE_FELL_CHANCE) {
        tree_res.state = TreeState::Stump;
        tree_res.respawn_timer = Timer::from_seconds(TREE_RESPAWN_SECS, TimerMode::Once);
        *mesh = Mesh3d(tree_res.visuals.stump_mesh.clone());
        *material = MeshMaterial3d(tree_res.visuals.stump_material.clone());
        grid.blocked.remove(&(tree_res.grid_pos.x, tree_res.grid_pos.z));
        log.push("The tree splinters and falls.");
        player.current_action = None;
    }
}

pub fn respawn_trees(
    time: Res<Time>,
    mut grid: ResMut<WorldGrid>,
    mut query: Query<(&mut TreeResource, &mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (mut tree, mut mesh, mut material) in &mut query {
        if tree.state != TreeState::Stump {
            continue;
        }
        tree.respawn_timer.tick(time.delta());
        if tree.respawn_timer.is_finished() {
            tree.state = TreeState::Standing;
            *mesh = Mesh3d(tree.visuals.canopy_mesh.clone());
            *material = MeshMaterial3d(tree.visuals.canopy_material.clone());
            grid.blocked.insert((tree.grid_pos.x, tree.grid_pos.z));
        }
    }
}
