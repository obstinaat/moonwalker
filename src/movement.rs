use bevy::picking::prelude::*;
use bevy::prelude::*;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use crate::messages::MessageLog;
use crate::world::{GridPos, WorldGrid};

/// Marker for the ground plane entity that click-to-move raycasts against.
#[derive(Component)]
pub struct Ground;

#[derive(Debug, Clone, Copy)]
pub enum PendingAction {
    Chop(Entity),
    Greet(Entity),
}

#[derive(Debug, Clone)]
pub enum ActiveAction {
    Chopping { tree: Entity, timer: Timer },
}

#[derive(Component)]
pub struct Player {
    pub speed: f32,
    pub path: VecDeque<Vec3>,
    pub pending_action: Option<PendingAction>,
    pub current_action: Option<ActiveAction>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            speed: 3.2,
            path: VecDeque::new(),
            pending_action: None,
            current_action: None,
        }
    }
}

impl Player {
    /// Clears any queued movement, pending interaction, and in-progress
    /// action. Called whenever the player issues a new command.
    pub fn cancel_all(&mut self) {
        self.path.clear();
        self.pending_action = None;
        self.current_action = None;
    }
}

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player::default(),
        Mesh3d(meshes.add(Capsule3d::new(0.35, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.85, 0.2, 0.2),
            ..default()
        })),
        Transform::from_xyz(0.5, 0.85, 0.5),
    ));
}

/// Moves the player toward the next waypoint in its path, facing the
/// direction of travel.
pub fn advance_player(time: Res<Time>, mut query: Query<(&mut Transform, &mut Player)>) {
    let Ok((mut transform, mut player)) = query.single_mut() else {
        return;
    };
    let Some(&target) = player.path.front() else {
        return;
    };

    let to_target = target - transform.translation;
    let distance = to_target.length();
    let step = player.speed * time.delta_secs();

    if distance <= step || distance < 1e-4 {
        transform.translation = target;
        player.path.pop_front();
    } else {
        let dir = to_target / distance;
        transform.translation += dir * step;
        transform.look_to(dir, Vec3::Y);
    }
}

/// Left-click on the ground walks the player there.
pub fn on_ground_click(
    click: On<Pointer<Click>>,
    grid: Res<WorldGrid>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut log: ResMut<MessageLog>,
) {
    if click.event.button != PointerButton::Primary {
        return;
    }
    let Some(hit_pos) = click.event.hit.position else {
        return;
    };
    let Ok((transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let start = GridPos::from_world(transform.translation);
    let goal = GridPos::from_world(hit_pos);

    if !grid.is_walkable(goal) {
        log.push("You can't walk there.");
        return;
    }

    match find_path(&grid, start, goal) {
        Some(path) => {
            player.cancel_all();
            player.path = path.into_iter().map(GridPos::center).collect();
        }
        None => log.push("You can't reach that."),
    }
}

/// Finds the walkable tile adjacent to `target` that is cheapest to path to
/// from `start`, returning the path (excluding `start`) if one exists.
pub fn path_to_adjacent(grid: &WorldGrid, start: GridPos, target: GridPos) -> Option<Vec<GridPos>> {
    let mut candidates: Vec<GridPos> = target
        .neighbors8()
        .into_iter()
        .filter(|p| grid.is_walkable(*p))
        .collect();
    candidates.sort_by_key(|p| (p.x - start.x).abs().max((p.z - start.z).abs()));

    for candidate in candidates {
        if candidate == start {
            return Some(vec![]);
        }
        if let Some(path) = find_path(grid, start, candidate) {
            return Some(path);
        }
    }
    None
}

#[derive(Eq, PartialEq)]
struct AStarNode {
    priority: u32,
    pos: GridPos,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.priority.cmp(&self.priority)
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn heuristic(a: GridPos, b: GridPos) -> u32 {
    (a.x - b.x).unsigned_abs().max((a.z - b.z).unsigned_abs())
}

/// Simple 8-directional A* over the tile grid, disallowing diagonal moves
/// that would cut through a blocked corner. Returns the path excluding the
/// starting tile.
pub fn find_path(grid: &WorldGrid, start: GridPos, goal: GridPos) -> Option<Vec<GridPos>> {
    if !grid.is_walkable(goal) {
        return None;
    }
    if start == goal {
        return Some(vec![]);
    }

    let mut open = BinaryHeap::new();
    open.push(AStarNode {
        priority: heuristic(start, goal),
        pos: start,
    });

    let mut came_from: HashMap<GridPos, GridPos> = HashMap::new();
    let mut g_score: HashMap<GridPos, u32> = HashMap::new();
    g_score.insert(start, 0);

    let mut iterations = 0;
    const MAX_ITERATIONS: u32 = 6000;

    while let Some(AStarNode { pos, .. }) = open.pop() {
        iterations += 1;
        if iterations > MAX_ITERATIONS {
            return None;
        }
        if pos == goal {
            let mut path = vec![pos];
            let mut cur = pos;
            while let Some(&prev) = came_from.get(&cur) {
                path.push(prev);
                cur = prev;
            }
            path.pop();
            path.reverse();
            return Some(path);
        }

        let current_g = *g_score.get(&pos).unwrap_or(&u32::MAX);
        for neighbor in pos.neighbors8() {
            if !grid.is_walkable(neighbor) {
                continue;
            }
            if neighbor.x != pos.x && neighbor.z != pos.z {
                let corner_a = GridPos::new(pos.x, neighbor.z);
                let corner_b = GridPos::new(neighbor.x, pos.z);
                if !grid.is_walkable(corner_a) || !grid.is_walkable(corner_b) {
                    continue;
                }
            }
            let tentative_g = current_g.saturating_add(1);
            if tentative_g < *g_score.get(&neighbor).unwrap_or(&u32::MAX) {
                came_from.insert(neighbor, pos);
                g_score.insert(neighbor, tentative_g);
                open.push(AStarNode {
                    priority: tentative_g + heuristic(neighbor, goal),
                    pos: neighbor,
                });
            }
        }
    }
    None
}
