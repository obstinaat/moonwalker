use bevy::prelude::*;

/// Radius of the walkable planet surface, shared with the player and camera systems.
#[derive(Resource, Clone, Copy)]
pub struct PlanetRadius(pub f32);

#[derive(Component)]
pub struct Planet;

/// Tiny deterministic hash-based PRNG so the scattered scenery is reproducible
/// without pulling in an extra dependency.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.f32() * (hi - lo)
    }
}

/// Picks a uniformly distributed random point on the unit sphere.
fn random_unit_vector(rng: &mut Rng) -> Vec3 {
    let theta = rng.range(0.0, std::f32::consts::TAU);
    let z = rng.range(-1.0, 1.0);
    let r = (1.0 - z * z).max(0.0).sqrt();
    Vec3::new(r * theta.cos(), z, r * theta.sin())
}

/// Orients an object so its local +Y axis points along `normal`, with a random
/// spin around that axis for visual variety.
fn surface_rotation(normal: Vec3, spin: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, normal) * Quat::from_rotation_y(spin)
}

pub fn spawn_planet(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let radius = 24.0_f32;
    commands.insert_resource(PlanetRadius(radius));

    commands.spawn((
        Planet,
        Mesh3d(meshes.add(Sphere::new(radius).mesh().ico(7).unwrap())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.55, 0.28),
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::IDENTITY,
    ));

    let tree_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.35, 0.18),
        perceptual_roughness: 0.9,
        ..default()
    });
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.27, 0.15),
        perceptual_roughness: 0.9,
        ..default()
    });
    let rock_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.5, 0.5, 0.52),
        perceptual_roughness: 1.0,
        ..default()
    });

    let cone_mesh = meshes.add(Cone::new(0.8, 2.4).mesh());
    let trunk_mesh = meshes.add(Cylinder::new(0.25, 1.0).mesh());
    let rock_mesh = meshes.add(Sphere::new(0.6).mesh().ico(2).unwrap());

    let mut rng = Rng::new(1234567);

    // Scatter trees so the player has visual landmarks while walking the surface.
    for _ in 0..220 {
        let normal = random_unit_vector(&mut rng);
        let spin = rng.range(0.0, std::f32::consts::TAU);
        let scale = rng.range(0.7, 1.4);
        let rotation = surface_rotation(normal, spin);
        let base = normal * radius;

        commands
            .spawn((
                Transform::from_translation(base).with_rotation(rotation),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(trunk_mesh.clone()),
                    MeshMaterial3d(trunk_material.clone()),
                    Transform::from_xyz(0.0, 0.5 * scale, 0.0).with_scale(Vec3::splat(scale)),
                ));
                parent.spawn((
                    Mesh3d(cone_mesh.clone()),
                    MeshMaterial3d(tree_material.clone()),
                    Transform::from_xyz(0.0, 1.8 * scale, 0.0).with_scale(Vec3::splat(scale)),
                ));
            });
    }

    // Scatter rocks for additional ground detail.
    for _ in 0..140 {
        let normal = random_unit_vector(&mut rng);
        let spin = rng.range(0.0, std::f32::consts::TAU);
        let scale = rng.range(0.4, 1.0);
        let rotation = surface_rotation(normal, spin);
        let base = normal * (radius + 0.15 * scale);

        commands.spawn((
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_material.clone()),
            Transform::from_translation(base)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(scale)),
        ));
    }
}
