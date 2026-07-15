use bevy::prelude::*;
use std::collections::HashSet;

/// Integer tile coordinate on the ground grid. Each tile is a 1x1 world-space
/// square; tile (x, z) covers [x, x+1) by [z, z+1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i32,
    pub z: i32,
}

impl GridPos {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    pub fn from_world(pos: Vec3) -> Self {
        Self {
            x: pos.x.floor() as i32,
            z: pos.z.floor() as i32,
        }
    }

    pub fn center(self) -> Vec3 {
        Vec3::new(self.x as f32 + 0.5, 0.0, self.z as f32 + 0.5)
    }

    pub fn neighbors8(self) -> [GridPos; 8] {
        [
            GridPos::new(self.x + 1, self.z),
            GridPos::new(self.x - 1, self.z),
            GridPos::new(self.x, self.z + 1),
            GridPos::new(self.x, self.z - 1),
            GridPos::new(self.x + 1, self.z + 1),
            GridPos::new(self.x + 1, self.z - 1),
            GridPos::new(self.x - 1, self.z + 1),
            GridPos::new(self.x - 1, self.z - 1),
        ]
    }
}

#[derive(Resource)]
pub struct WorldGrid {
    pub half_extent: i32,
    pub blocked: HashSet<(i32, i32)>,
}

impl WorldGrid {
    pub fn in_bounds(&self, pos: GridPos) -> bool {
        pos.x.abs() <= self.half_extent && pos.z.abs() <= self.half_extent
    }

    pub fn is_blocked(&self, pos: GridPos) -> bool {
        self.blocked.contains(&(pos.x, pos.z))
    }

    pub fn is_walkable(&self, pos: GridPos) -> bool {
        self.in_bounds(pos) && !self.is_blocked(pos)
    }
}

pub fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let half_extent = 20_i32;
    commands.insert_resource(WorldGrid {
        half_extent,
        blocked: HashSet::new(),
    });

    let size = half_extent as f32 * 2.0 + 1.0;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size, size))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.5, 0.3),
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::IDENTITY,
        crate::movement::Ground,
    ))
    .observe(crate::movement::on_ground_click);
}

pub fn draw_grid(mut gizmos: Gizmos, grid: Res<WorldGrid>) {
    let cells = (grid.half_extent * 2 + 1) as u32;
    gizmos
        .grid(
            Isometry3d::new(Vec3::new(0.5, 0.01, 0.5), Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            UVec2::splat(cells),
            Vec2::splat(1.0),
            Color::srgba(0.0, 0.0, 0.0, 0.25),
        )
        .outer_edges();
}
