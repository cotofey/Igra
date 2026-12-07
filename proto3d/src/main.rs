use bevy::prelude::*;
use bevy::core_pipeline::core_3d::Camera3d;
const SKY: Color = Color::srgb(0.49, 0.75, 0.93);

#[derive(Resource)]
struct Road {
    pts: Vec<Vec3>,
    seglen: Vec<f32>,
    total: f32,
}

impl Road {
    fn new(pts: Vec<Vec3>) -> Self {
        let mut seglen = Vec::new();
        let mut total = 0.0;
        for i in 1..pts.len() {
            let d = pts[i - 1].distance(pts[i]);
            seglen.push(d);
            total += d;
        }
        Self { pts, seglen, total }
    }
    fn at(&self, dist: f32) -> (Vec3, f32) {
        let mut d = dist % self.total;
        if d < 0.0 {
            d += self.total;
        }
        for i in 0..self.seglen.len() {
            if d <= self.seglen[i] {
                let a = self.pts[i];
                let b = self.pts[i + 1];
                let t = d / self.seglen[i];
                let yaw = (b.z - a.z).atan2(b.x - a.x);
                return (a.lerp(b, t), yaw);
            }
            d -= self.seglen[i];
        }
        (self.pts[0], 0.0)
    }
}

#[derive(Component)]
struct Walker {
    off: f32,
    speed: f32,
    air: bool,
}

#[derive(Component)]
struct Cloud;

#[derive(Component)]
struct Spinner;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(SKY))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.85, 0.9, 1.0),
            brightness: 900.0,
            ..default()
        })
        .insert_resource(Road::new(vec![
            Vec3::new(-26.0, 0.0, -6.0),
            Vec3::new(-14.0, 0.0, -6.0),
            Vec3::new(-14.0, 0.0, 4.0),
            Vec3::new(-2.0, 0.0, 4.0),
            Vec3::new(-2.0, 0.0, -8.0),
            Vec3::new(8.0, 0.0, -8.0),
            Vec3::new(8.0, 0.0, 6.0),
            Vec3::new(16.0, 0.0, 6.0),
            Vec3::new(16.0, 0.0, 12.0),
            Vec3::new(22.0, 0.0, 12.0),
        ]))
        .add_systems(Startup, setup)
        .add_systems(Update, (orbit_camera, walk, spin, drift_clouds))
        .run();
}

fn mat(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.9,
        reflectance: 0.05,
        ..default()
    }
}

fn box_mesh(meshes: &mut Assets<Mesh>, x: f32, y: f32, z: f32) -> Handle<Mesh> {
    meshes.add(Mesh::from(Cuboid::new(x, y, z)))
}

fn add_box(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    pos: Vec3,
    yaw: f32,
) {
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
    ));
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, asset_server: Res<AssetServer>) {
    let grass = mats.add(mat(Color::srgb(0.36, 0.6, 0.24)));
    let grass_d = mats.add(mat(Color::srgb(0.30, 0.52, 0.20)));
    let sand = mats.add(mat(Color::srgb(0.78, 0.66, 0.42)));
    let water = mats.add(mat(Color::srgb(0.18, 0.42, 0.68)));
    let stone = mats.add(mat(Color::srgb(0.62, 0.62, 0.6)));
    let wood = mats.add(mat(Color::srgb(0.55, 0.36, 0.18)));
    let wood_d = mats.add(mat(Color::srgb(0.43, 0.27, 0.13)));
    let leaf = mats.add(mat(Color::srgb(0.22, 0.55, 0.18)));
    let leaf_d = mats.add(mat(Color::srgb(0.16, 0.45, 0.14)));
    let wall = mats.add(mat(Color::srgb(0.9, 0.84, 0.7)));
    let roof = mats.add(mat(Color::srgb(0.68, 0.2, 0.14)));
    let white = mats.add(mat(Color::srgb(0.97, 0.97, 0.98)));
    let slime = mats.add(mat(Color::srgb(0.3, 0.75, 0.3)));
    let bat = mats.add(mat(Color::srgb(0.25, 0.2, 0.35)));
    let golem = mats.add(mat(Color::srgb(0.5, 0.5, 0.55)));
    let gold = mats.add(mat(Color::srgb(0.95, 0.78, 0.2)));
    let red = mats.add(mat(Color::srgb(0.8, 0.15, 0.1)));

    let ground_m = box_mesh(&mut meshes, 64.0, 0.4, 64.0);
    add_box(&mut commands, ground_m, grass, Vec3::new(0.0, -0.2, 0.0), 0.0);

    for i in 0..7 {
        let m = box_mesh(&mut meshes, 5.0 + (i * 7 % 11) as f32, 0.06, 3.5 + (i * 5 % 9) as f32);
        let x = -24.0 + (i * 61 % 48) as f32;
        let z = -24.0 + (i * 37 % 44) as f32;
        add_box(&mut commands, m, grass_d.clone(), Vec3::new(x, 0.012, z), (i * 23) as f32 * 0.35);
    }

    let road_res = Road::new(vec![
        Vec3::new(-26.0, 0.0, -6.0),
        Vec3::new(-14.0, 0.0, -6.0),
        Vec3::new(-14.0, 0.0, 4.0),
        Vec3::new(-2.0, 0.0, 4.0),
        Vec3::new(-2.0, 0.0, -8.0),
        Vec3::new(8.0, 0.0, -8.0),
        Vec3::new(8.0, 0.0, 6.0),
        Vec3::new(16.0, 0.0, 6.0),
        Vec3::new(16.0, 0.0, 12.0),
        Vec3::new(22.0, 0.0, 12.0),
    ]);
    for i in 0..road_res.seglen.len() {
        let a = road_res.pts[i];
        let b = road_res.pts[i + 1];
        let len = a.distance(b) + 2.4;
        let mid = (a + b) / 2.0;
        let yaw = (b.z - a.z).atan2(b.x - a.x);
        let m = box_mesh(&mut meshes, len, 0.14, 2.4);
        add_box(&mut commands, m, sand.clone(), Vec3::new(mid.x, 0.03, mid.z), yaw);
    }

    let river_m = box_mesh(&mut meshes, 64.0, 0.1, 5.0);
    add_box(&mut commands, river_m, water, Vec3::new(0.0, 0.05, 0.0), 0.0);
    let bridge_m = box_mesh(&mut meshes, 4.2, 0.3, 7.0);
    add_box(&mut commands, bridge_m, wood_d.clone(), Vec3::new(-2.0, 0.18, 0.0), 0.0);

    let tower_positions = [Vec3::new(-9.0, 0.0, -2.5), Vec3::new(-4.5, 0.0, -4.0), Vec3::new(4.5, 0.0, -5.5), Vec3::new(11.0, 0.0, 2.5)];
    for (i, tp) in tower_positions.iter().enumerate() {
        let base_m = box_mesh(&mut meshes, 2.2, 1.8, 2.2);
        add_box(&mut commands, base_m, stone.clone(), *tp + Vec3::new(0.0, 0.9, 0.0), 0.0);
        let top_m = box_mesh(&mut meshes, 2.7, 0.8, 2.7);
        let top_e = commands.spawn((
            Mesh3d(top_m),
            MeshMaterial3d(wood.clone()),
            Transform::from_translation(*tp + Vec3::new(0.0, 2.2, 0.0)).with_rotation(Quat::from_rotation_y((i as f32) * 0.7)),
            Spinner,
        )).id();
        let pole_m = box_mesh(&mut meshes, 0.12, 1.4, 0.12);
        let pole = commands.spawn((
            Mesh3d(pole_m),
            MeshMaterial3d(wood_d.clone()),
            Transform::from_translation(*tp + Vec3::new(0.0, 3.2, 0.0)),
        )).id();
        let flag_m = box_mesh(&mut meshes, 0.9, 0.5, 0.06);
        commands.entity(top_e).add_child(pole);
        commands.entity(pole).with_children(|p| {
            p.spawn((Mesh3d(flag_m), MeshMaterial3d(red.clone()), Transform::from_xyz(0.5, 0.5, 0.0)));
        });
    }

    let mine_m = box_mesh(&mut meshes, 1.2, 0.35, 1.2);
    add_box(&mut commands, mine_m, mats.add(mat(Color::srgb(0.15, 0.15, 0.18))), Vec3::new(-17.5, 0.16, -6.0), 0.4);
    let trap_m = box_mesh(&mut meshes, 1.6, 0.12, 1.6);
    add_box(&mut commands, trap_m, wood.clone(), Vec3::new(-2.0, 0.13, -3.0), 0.2);

    for i in 0..6 {
        let off = i as f32 * 6.0;
        let air = i >= 4;
        let m = box_mesh(&mut meshes, 1.0, if air { 0.5 } else { 0.7 }, 1.1);
        commands.spawn((
            Mesh3d(m),
            MeshMaterial3d(if air { bat.clone() } else { slime.clone() }),
            Transform::from_xyz(-26.0, if air { 2.6 } else { 0.42 }, -6.0),
            Walker { off, speed: if air { 2.2 } else { 3.2 }, air },
        ));
    }
    let gm = box_mesh(&mut meshes, 2.6, 3.2, 2.0);
    commands.spawn((
        Mesh3d(gm),
        MeshMaterial3d(golem),
        Transform::from_xyz(-26.0, 1.7, -6.0),
        Walker { off: 3.0, speed: 1.6, air: false },
    ));

    let spots = [
        Vec3::new(-20.0, 0.0, 10.0), Vec3::new(-8.0, 0.0, 12.0), Vec3::new(2.0, 0.0, 14.0),
        Vec3::new(-22.0, 0.0, -14.0), Vec3::new(-10.0, 0.0, -16.0), Vec3::new(4.0, 0.0, -16.0),
        Vec3::new(14.0, 0.0, -12.0), Vec3::new(22.0, 0.0, -6.0), Vec3::new(-18.0, 0.0, 2.0),
        Vec3::new(12.0, 0.0, 16.0),
    ];
    for (i, sp) in spots.iter().enumerate() {
        let s = 0.8 + (i * 13 % 5) as f32 * 0.14;
        let trunk_m = box_mesh(&mut meshes, 0.45 * s, 1.6 * s, 0.45 * s);
        add_box(&mut commands, trunk_m, wood_d.clone(), *sp + Vec3::new(0.0, 0.8 * s, 0.0), 0.0);
        let c1m = box_mesh(&mut meshes, 2.1 * s, 1.4 * s, 2.1 * s);
        let c1 = commands.spawn((
            Mesh3d(c1m),
            MeshMaterial3d(if i % 2 == 0 { leaf.clone() } else { leaf_d.clone() }),
            Transform::from_translation(*sp + Vec3::new(0.0, 2.1 * s, 0.0)).with_rotation(Quat::from_rotation_y(0.785)),
        )).id();
        let c2m = box_mesh(&mut meshes, 1.4 * s, 1.0 * s, 1.4 * s);
        let c2 = commands.spawn((
            Mesh3d(c2m),
            MeshMaterial3d(leaf_d.clone()),
            Transform::from_translation(*sp + Vec3::new(0.0, 3.1 * s, 0.0)).with_rotation(Quat::from_rotation_y(0.4)),
        )).id();
        commands.entity(c1).add_child(c2);
    }

    let village = Vec3::new(21.0, 0.0, 15.0);
    for i in 0..3 {
        let hx = village.x - 5.0 + i as f32 * 5.0;
        let hz = village.z - 1.0 + (i % 2) as f32 * 3.5;
        let body_m = box_mesh(&mut meshes, 3.2, 2.0, 3.0);
        add_box(&mut commands, body_m, wall.clone(), Vec3::new(hx, 1.0, hz), (i as f32) * 0.2);
        let roof_m = box_mesh(&mut meshes, 3.7, 0.9, 3.5);
        add_box(&mut commands, roof_m, roof.clone(), Vec3::new(hx, 2.4, hz), (i as f32) * 0.2);
        let roof2_m = box_mesh(&mut meshes, 2.4, 0.7, 2.3);
        add_box(&mut commands, roof2_m, roof.clone(), Vec3::new(hx, 3.1, hz), (i as f32) * 0.2);
    }
    for a in 0..14 {
        let ang = a as f32 / 14.0 * std::f32::consts::TAU;
        let fx = village.x + ang.cos() * 9.0;
        let fz = village.z + ang.sin() * 9.0;
        if a % 3 == 0 {
            continue;
        }
        let fm = box_mesh(&mut meshes, 0.35, 1.1, 0.35);
        add_box(&mut commands, fm, wood.clone(), Vec3::new(fx, 0.55, fz), 0.0);
    }
    let chest_m = box_mesh(&mut meshes, 1.0, 0.7, 0.8);
    add_box(&mut commands, chest_m, gold, Vec3::new(village.x - 2.0, 0.35, village.z - 4.5), 0.5);

    for i in 0..6 {
        let m = box_mesh(&mut meshes, 4.0 + (i * 3 % 4) as f32, 0.7, 2.2);
        commands.spawn((
            Mesh3d(m),
            MeshMaterial3d(white.clone()),
            Transform::from_xyz(-30.0 + i as f32 * 11.0, 13.0 + (i % 3) as f32 * 1.2, -14.0 + (i * 17 % 26) as f32),
            Cloud,
        ));
    }

    let tower_scene: Handle<Scene> = asset_server.load("models/tower.glb#Scene0");
    commands.spawn((
        SceneRoot(tower_scene),
        Transform::from_xyz(25.0, 5.0, 20.0).with_scale(Vec3::splat(5.0)),
    ));
    let tower_scene2: Handle<Scene> = asset_server.load("models/tower.glb#Scene0");
    commands.spawn((
        SceneRoot(tower_scene2),
        Transform::from_xyz(-27.0, 5.0, 18.0).with_rotation(Quat::from_rotation_y(0.8)).with_scale(Vec3::splat(5.0)),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(26.0, 18.0, 26.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 18000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(18.0, 30.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn orbit_camera(time: Res<Time>, mut q: Query<&mut Transform, With<Camera3d>>) {
    let t = time.elapsed_secs() * 0.1;
    let Ok(mut tr) = q.single_mut() else { return };
    let r = 34.0;
    let x = t.cos() * r;
    let z = t.sin() * r;
    tr.translation = Vec3::new(x, 19.0 + (t * 0.7).sin() * 2.0, z);
    tr.look_at(Vec3::new(0.0, 0.5, 0.0), Vec3::Y);
}

fn walk(road: Res<Road>, time: Res<Time>, mut q: Query<(&mut Transform, &Walker)>) {
    let t = time.elapsed_secs();
    for (mut tr, w) in &mut q {
        let (pos, yaw) = road.at(w.off + t * w.speed);
        let bob = if w.air {
            (t * 3.0 + w.off).sin() * 0.25
        } else {
            (t * 7.0 + w.off).sin().abs() * 0.28
        };
        let base_y = if w.air { 2.6 } else { 0.42 };
        tr.translation = Vec3::new(pos.x, base_y + bob, pos.z);
        tr.rotation = Quat::from_rotation_y(-yaw);
    }
}

fn spin(time: Res<Time>, mut q: Query<&mut Transform, With<Spinner>>) {
    for mut tr in &mut q {
        tr.rotate_y(time.delta_secs() * 0.6);
    }
}

fn drift_clouds(time: Res<Time>, mut q: Query<&mut Transform, With<Cloud>>) {
    for mut tr in &mut q {
        tr.translation.x += time.delta_secs() * 1.2;
        if tr.translation.x > 34.0 {
            tr.translation.x = -34.0;
        }
    }
}
