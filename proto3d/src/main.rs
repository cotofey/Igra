use bevy::prelude::*;
use bevy::core_pipeline::core_3d::Camera3d;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::ecs::system::SystemParam;
use std::collections::HashMap;
use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings};

const SKY_DAY: Color = Color::srgb(0.49, 0.75, 0.93);
const VILLAGE: Vec3 = Vec3::new(21.0, 0.0, 15.0);
const CAM_TARGET: Vec3 = Vec3::new(0.0, 0.0, 3.0);
const CELL: f32 = 2.4;

const WNAMES: [&str; 6] = ["Ясно", "Зной", "Дождь", "Гроза", "Град", "Снег"];

const TREES: [Vec3; 10] = [
    Vec3::new(-20.0, 0.0, 10.0), Vec3::new(-8.0, 0.0, 12.0), Vec3::new(2.0, 0.0, 14.0),
    Vec3::new(-22.0, 0.0, -14.0), Vec3::new(-10.0, 0.0, -16.0), Vec3::new(4.0, 0.0, -16.0),
    Vec3::new(14.0, 0.0, -12.0), Vec3::new(22.0, 0.0, -6.0), Vec3::new(-18.0, 0.0, 2.0),
    Vec3::new(12.0, 0.0, 16.0),
];

#[derive(Clone, Copy, PartialEq)]
enum TK { Arrow, Arc, AA, Drum, Tesla }

struct TSpec {
    name: &'static str,
    cost: i32,
    range: f32,
    dmg: f32,
    rate: f32,
    kind: TK,
    splash: f32,
}

const TOWERS: [TSpec; 5] = [
    TSpec { name: "Башня", cost: 50, range: 9.0, dmg: 12.0, rate: 0.8, kind: TK::Arrow, splash: 0.0 },
    TSpec { name: "Катапульта", cost: 80, range: 11.0, dmg: 20.0, rate: 2.2, kind: TK::Arc, splash: 2.6 },
    TSpec { name: "Зенитка", cost: 70, range: 12.0, dmg: 14.0, rate: 0.55, kind: TK::AA, splash: 0.0 },
    TSpec { name: "Барабан", cost: 60, range: 7.0, dmg: 0.0, rate: 0.0, kind: TK::Drum, splash: 0.0 },
    TSpec { name: "Тесла", cost: 120, range: 8.0, dmg: 5.0, rate: 0.5, kind: TK::Tesla, splash: 0.0 },
];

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
    fn dist_to(&self, p: Vec3) -> f32 {
        let mut best = f32::MAX;
        for i in 0..self.seglen.len() {
            let a = self.pts[i];
            let b = self.pts[i + 1];
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
            best = best.min(p.distance(a + ab * t));
        }
        best
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase { Menu, Play, Lose }

#[derive(Resource)]
struct PhaseRes(pub Phase);

#[derive(Resource)]
struct Eco {
    money: i32,
    lives: i32,
    round: i32,
}

#[derive(Resource)]
struct Wave {
    to_spawn: i32,
    spawned: i32,
    timer: f32,
    break_t: f32,
    breaking: bool,
}

#[derive(Resource, Default)]
struct Occupied(pub HashMap<(i32, i32), Entity>);

#[derive(Resource)]
struct CamCtl {
    yaw: f32,
    pitch: f32,
    dist: f32,
    ldown: bool,
    lmoved: f32,
    rmoved: f32,
}

#[derive(Resource)]
struct Sel(pub Option<usize>);

#[derive(Resource)]
struct Weather {
    kind: usize,
    flash: f32,
    next: f32,
}

#[derive(Resource)]
struct Abil {
    freeze_t: f32,
    freeze_cd: f32,
    magnet_cd: f32,
}

#[derive(Resource)]
struct Sfx {
    h: [Handle<AudioSource>; 7],
}

const S_SHOOT: usize = 0;
const S_ZAP: usize = 1;
const S_BOOM: usize = 2;
const S_COIN: usize = 3;
const S_LOSE: usize = 4;
const S_WIN: usize = 5;
const S_THUNDER: usize = 6;

#[derive(Component)]
struct RainDrop {
    phase: f32,
}

#[derive(Resource)]
struct Msg {
    text: String,
    t: f32,
}

#[derive(Resource)]
struct Mats {
    grass: Handle<StandardMaterial>,
    road: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    wood_d: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    leaf_d: Handle<StandardMaterial>,
    wall: Handle<StandardMaterial>,
    roof: Handle<StandardMaterial>,
    white: Handle<StandardMaterial>,
    slime: Handle<StandardMaterial>,
    bat: Handle<StandardMaterial>,
    golem: Handle<StandardMaterial>,
    beetle: Handle<StandardMaterial>,
    spider: Handle<StandardMaterial>,
    wasp: Handle<StandardMaterial>,
    ogre: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    bolt: Handle<StandardMaterial>,
    ghost_ok: Handle<StandardMaterial>,
    ghost_bad: Handle<StandardMaterial>,
}

#[derive(Resource)]
struct GameAssets {
    font: Handle<Font>,
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    sphere: Handle<Mesh>,
    mats: Mats,
}

#[derive(Component)]
struct Enemy {
    hp: f32,
    max: f32,
    speed: f32,
    dist: f32,
    prog: f32,
    air: bool,
    start: Vec3,
    plen: f32,
    reward: i32,
    boss: bool,
    bs: Vec3,
}

#[derive(Component)]
struct Tower {
    kind: usize,
    lvl: u32,
    cd: f32,
    invested: i32,
    cell: (i32, i32),
}

#[derive(Component)]
struct Proj {
    target: Entity,
    dmg: f32,
    speed: f32,
    splash: f32,
    arc: bool,
    from: Vec3,
    to: Vec3,
    t: f32,
    dur: f32,
}

#[derive(Component)]
struct CoinFx(pub f32, pub f32);

#[derive(Component)]
struct BoltFx(pub f32);

#[derive(Resource)]
struct SunState {
    pos: Vec3,
    ill: f32,
    color: Color,
    base_clear: Color,
    base_br: f32,
    base_acol: Color,
}

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct Cloud;

#[derive(Component)]
struct Ghost;

#[derive(Component)]
struct HudStats;

#[derive(Component)]
struct HudBuild;

#[derive(Component)]
struct HudMsg;

#[derive(Component)]
struct HudHelp;

#[derive(Component)]
struct HudAbil;

const SR: f32 = 22050.0;

fn tone(buf: &mut Vec<f32>, kind: u8, f0: f32, f1: f32, dur: f32, vol: f32) {
    let n = (dur * SR) as usize;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = f0 * (f1 / f0).powf(t);
        phase += std::f32::consts::TAU * f / SR;
        let fr = (phase / std::f32::consts::TAU).fract();
        let sv = match kind {
            1 => if (phase / std::f32::consts::PI).fract() < 0.5 { 1.0 } else { -1.0 },
            2 => fr * 2.0 - 1.0,
            3 => (fr * 4.0 - 1.0).abs() * 2.0 - 1.0,
            _ => phase.sin(),
        };
        buf.push(sv * vol * (-6.0 * t).exp());
    }
}

fn silence(buf: &mut Vec<f32>, dur: f32) {
    let n = (dur * SR) as usize;
    buf.extend(std::iter::repeat(0.0).take(n));
}

fn wav_src(samples: &[f32]) -> AudioSource {
    let n = samples.len();
    let mut b = Vec::with_capacity(44 + n * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + n as u32 * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&(SR as u32).to_le_bytes());
    b.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(n as u32 * 2).to_le_bytes());
    for sv in samples {
        let v = (sv.clamp(-1.0, 1.0) * 32767.0) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    AudioSource { bytes: b.into() }
}

fn sfx_shoot() -> AudioSource { let mut v = Vec::new(); tone(&mut v, 0, 600.0, 200.0, 0.09, 0.3); wav_src(&v) }
fn sfx_zap() -> AudioSource { let mut v = Vec::new(); tone(&mut v, 1, 1200.0, 300.0, 0.12, 0.25); wav_src(&v) }
fn sfx_boom() -> AudioSource { let mut v = Vec::new(); tone(&mut v, 2, 150.0, 40.0, 0.2, 0.4); wav_src(&v) }
fn sfx_coin() -> AudioSource {
    let mut v = Vec::new();
    tone(&mut v, 0, 900.0, 900.0, 0.06, 0.25);
    tone(&mut v, 0, 1300.0, 1300.0, 0.07, 0.25);
    wav_src(&v)
}
fn sfx_lose() -> AudioSource { let mut v = Vec::new(); tone(&mut v, 3, 300.0, 80.0, 0.5, 0.4); wav_src(&v) }
fn sfx_win() -> AudioSource {
    let mut v = Vec::new();
    for (i, f) in [523.0, 659.0, 784.0, 1047.0].iter().enumerate() {
        if i > 0 {
            silence(&mut v, 0.06);
        }
        tone(&mut v, 0, *f, *f, 0.18, 0.3);
    }
    wav_src(&v)
}
fn sfx_thunder() -> AudioSource {
    let n = (0.9 * SR) as usize;
    let mut v: Vec<f32> = Vec::with_capacity(n);
    let mut seed = 12345u32;
    let mut avg = 0.0f32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = ((seed >> 9) as f32 / 8388608.0) - 1.0;
        avg = avg * 0.92 + r * 0.08;
        let t = i as f32 / n as f32;
        v.push(avg * (1.0 - t) * (1.0 - t) * 2.5);
    }
    wav_src(&v)
}

fn play(commands: &mut Commands, s: &Sfx, i: usize) {
    commands.spawn((AudioPlayer(s.h[i].clone()), PlaybackSettings::DESPAWN));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(SKY_DAY))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.85, 0.9, 1.0),
            brightness: 900.0,
            ..default()
        })
        .insert_resource(SunState { pos: Vec3::new(18.0, 30.0, 10.0), ill: 18000.0, color: Color::srgb(1.0, 0.98, 0.92), base_clear: SKY_DAY, base_br: 900.0, base_acol: Color::srgb(0.85, 0.9, 1.0) })
        .insert_resource(Weather { kind: 0, flash: 0.0, next: 3.0 })
        .insert_resource(Abil { freeze_t: 0.0, freeze_cd: 0.0, magnet_cd: 0.0 })
        .insert_resource(PhaseRes(Phase::Menu))
        .insert_resource(Eco { money: 0, lives: 0, round: 0 })
        .insert_resource(Wave { to_spawn: 0, spawned: 0, timer: 0.0, break_t: 0.0, breaking: true })
        .init_resource::<Occupied>()
        .insert_resource(CamCtl { yaw: 0.7, pitch: 0.55, dist: 34.0, ldown: false, lmoved: 0.0, rmoved: 0.0 })
        .insert_resource(Sel(None))
        .insert_resource(Msg { text: String::new(), t: 0.0 })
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
        .add_systems(
            Update,
            (
                input_play,
                camera_ctrl,
                wave_sys,
                weather_sys,
                abil_sys,
                move_enemies,
                towers_fire,
                proj_sys,
                reap,
                fx_sys,
                ghost_sys,
                hud_sys,
                sun_apply,
            )
                .chain(),
        )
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

fn mk(
    commands: &mut Commands,
    font: &Handle<Font>,
    pos: Node,
    color: Color,
    justify: Option<JustifyText>,
    marker: impl Component,
) {
    let mut pos = pos;
    pos.border = UiRect::all(Val::Px(2.0));
    let mut e = commands.spawn((
        pos,
        BackgroundColor(Color::srgba(0.4, 0.26, 0.12, 0.85)),
        BorderColor(Color::srgb(0.22, 0.14, 0.06)),
        BorderRadius::all(Val::Px(8.0)),
        Text::new(" "),
        TextFont { font: font.clone(), font_size: 19.0, ..default() },
        TextColor(color),
        marker,
    ));
    if let Some(j) = justify {
        e.insert(TextLayout { justify: j, ..default() });
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
    asset_server: Res<AssetServer>,
) {
    let m = Mats {
        grass: mats.add(mat(Color::srgb(0.36, 0.6, 0.24))),
        road: mats.add(mat(Color::srgb(0.78, 0.66, 0.42))),
        water: mats.add(mat(Color::srgb(0.18, 0.42, 0.68))),
        wood: mats.add(mat(Color::srgb(0.55, 0.36, 0.18))),
        wood_d: mats.add(mat(Color::srgb(0.43, 0.27, 0.13))),
        stone: mats.add(mat(Color::srgb(0.62, 0.62, 0.6))),
        leaf: mats.add(mat(Color::srgb(0.22, 0.55, 0.18))),
        leaf_d: mats.add(mat(Color::srgb(0.16, 0.45, 0.14))),
        wall: mats.add(mat(Color::srgb(0.9, 0.84, 0.7))),
        roof: mats.add(mat(Color::srgb(0.68, 0.2, 0.14))),
        white: mats.add(mat(Color::srgb(0.97, 0.97, 0.98))),
        slime: mats.add(mat(Color::srgb(0.3, 0.75, 0.3))),
        bat: mats.add(mat(Color::srgb(0.25, 0.2, 0.35))),
        golem: mats.add(mat(Color::srgb(0.5, 0.5, 0.55))),
        beetle: mats.add(mat(Color::srgb(0.48, 0.32, 0.13))),
        spider: mats.add(mat(Color::srgb(0.35, 0.16, 0.48))),
        wasp: mats.add(mat(Color::srgb(0.75, 0.6, 0.1))),
        ogre: mats.add(mat(Color::srgb(0.56, 0.19, 0.19))),
        gold: mats.add(mat(Color::srgb(0.95, 0.78, 0.2))),
        red: mats.add(mat(Color::srgb(0.8, 0.15, 0.1))),
        metal: mats.add(mat(Color::srgb(0.45, 0.5, 0.55))),
        bolt: mats.add(StandardMaterial {
            base_color: Color::srgb(0.7, 0.85, 1.0),
            emissive: LinearRgba::rgb(0.8, 0.95, 1.8),
            ..default()
        }),
        ghost_ok: mats.add(StandardMaterial {
            base_color: Color::srgba(0.3, 0.9, 0.3, 0.4),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        ghost_bad: mats.add(StandardMaterial {
            base_color: Color::srgba(0.9, 0.2, 0.2, 0.4),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
    };
    let cube = box_mesh(&mut meshes, 1.0, 1.0, 1.0);
    let cyl = meshes.add(Mesh::from(Cylinder::new(0.5, 1.0)));
    let sphere = meshes.add(Mesh::from(Sphere::new(0.5)));
    let font = asset_server.load("fonts/noto.ttf");
    commands.insert_resource(GameAssets {
        font: font.clone(),
        cube: cube.clone(),
        cyl: cyl.clone(),
        sphere,
        mats: Mats {
            grass: m.grass.clone(), road: m.road.clone(), water: m.water.clone(),
            wood: m.wood.clone(), wood_d: m.wood_d.clone(), stone: m.stone.clone(),
            leaf: m.leaf.clone(), leaf_d: m.leaf_d.clone(), wall: m.wall.clone(),
            roof: m.roof.clone(), white: m.white.clone(), slime: m.slime.clone(),
            bat: m.bat.clone(), golem: m.golem.clone(), beetle: m.beetle.clone(),
            spider: m.spider.clone(), wasp: m.wasp.clone(), ogre: m.ogre.clone(), gold: m.gold.clone(),
            red: m.red.clone(), metal: m.metal.clone(), bolt: m.bolt.clone(),
            ghost_ok: m.ghost_ok.clone(), ghost_bad: m.ghost_bad.clone(),
        },
    });

    commands.insert_resource(Sfx {
        h: [
            audio.add(sfx_shoot()),
            audio.add(sfx_zap()),
            audio.add(sfx_boom()),
            audio.add(sfx_coin()),
            audio.add(sfx_lose()),
            audio.add(sfx_win()),
            audio.add(sfx_thunder()),
        ],
    });

    let ground_m = box_mesh(&mut meshes, 64.0, 0.4, 64.0);
    add_box(&mut commands, ground_m, m.grass.clone(), Vec3::new(0.0, -0.2, 0.0), 0.0);
    for i in 0..7 {
        let mm = box_mesh(&mut meshes, 5.0 + (i * 7 % 11) as f32, 0.06, 3.5 + (i * 5 % 9) as f32);
        let x = -24.0 + (i * 61 % 48) as f32;
        let z = -24.0 + (i * 37 % 44) as f32;
        add_box(&mut commands, mm, m.leaf_d.clone(), Vec3::new(x, 0.012, z), (i * 23) as f32 * 0.35);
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
        let mm = box_mesh(&mut meshes, len, 0.14, 2.4);
        add_box(&mut commands, mm, m.road.clone(), Vec3::new(mid.x, 0.03, mid.z), yaw);
    }

    let river_m = box_mesh(&mut meshes, 64.0, 0.1, 5.0);
    add_box(&mut commands, river_m, m.water.clone(), Vec3::new(0.0, 0.05, 0.0), 0.0);
    let bridge_m = box_mesh(&mut meshes, 4.2, 0.3, 7.0);
    add_box(&mut commands, bridge_m, m.wood_d.clone(), Vec3::new(-2.0, 0.18, 0.0), 0.0);

    let mine_m = box_mesh(&mut meshes, 1.2, 0.35, 1.2);
    add_box(&mut commands, mine_m, m.metal.clone(), Vec3::new(-17.5, 0.16, -6.0), 0.4);
    let trap_m = box_mesh(&mut meshes, 1.6, 0.12, 1.6);
    add_box(&mut commands, trap_m, m.wood.clone(), Vec3::new(-2.0, 0.13, -3.0), 0.2);

    for (i, sp) in TREES.iter().enumerate() {
        let s = 0.8 + (i * 13 % 5) as f32 * 0.14;
        let trunk_m = box_mesh(&mut meshes, 0.45 * s, 1.6 * s, 0.45 * s);
        add_box(&mut commands, trunk_m, m.wood_d.clone(), *sp + Vec3::new(0.0, 0.8 * s, 0.0), 0.0);
        let c1m = box_mesh(&mut meshes, 2.1 * s, 1.4 * s, 2.1 * s);
        let c1 = commands.spawn((
            Mesh3d(c1m),
            MeshMaterial3d(if i % 2 == 0 { m.leaf.clone() } else { m.leaf_d.clone() }),
            Transform::from_translation(*sp + Vec3::new(0.0, 2.1 * s, 0.0)).with_rotation(Quat::from_rotation_y(0.785)),
        )).id();
        let c2m = box_mesh(&mut meshes, 1.4 * s, 1.0 * s, 1.4 * s);
        let c2 = commands.spawn((
            Mesh3d(c2m),
            MeshMaterial3d(m.leaf_d.clone()),
            Transform::from_translation(*sp + Vec3::new(0.0, 3.1 * s, 0.0)).with_rotation(Quat::from_rotation_y(0.4)),
        )).id();
        commands.entity(c1).add_child(c2);
    }

    for i in 0..3 {
        let hx = VILLAGE.x - 5.0 + i as f32 * 5.0;
        let hz = VILLAGE.z - 1.0 + (i % 2) as f32 * 3.5;
        let body_m = box_mesh(&mut meshes, 3.2, 2.0, 3.0);
        add_box(&mut commands, body_m, m.wall.clone(), Vec3::new(hx, 1.0, hz), (i as f32) * 0.2);
        let roof_m = box_mesh(&mut meshes, 3.7, 0.9, 3.5);
        add_box(&mut commands, roof_m, m.roof.clone(), Vec3::new(hx, 2.4, hz), (i as f32) * 0.2);
        let roof2_m = box_mesh(&mut meshes, 2.4, 0.7, 2.3);
        add_box(&mut commands, roof2_m, m.roof.clone(), Vec3::new(hx, 3.1, hz), (i as f32) * 0.2);
    }
    for a in 0..14 {
        let ang = a as f32 / 14.0 * std::f32::consts::TAU;
        let fx = VILLAGE.x + ang.cos() * 9.0;
        let fz = VILLAGE.z + ang.sin() * 9.0;
        if a % 3 == 0 {
            continue;
        }
        let fm = box_mesh(&mut meshes, 0.35, 1.1, 0.35);
        add_box(&mut commands, fm, m.wood.clone(), Vec3::new(fx, 0.55, fz), 0.0);
    }
    let chest_m = box_mesh(&mut meshes, 1.0, 0.7, 0.8);
    add_box(&mut commands, chest_m, m.gold.clone(), Vec3::new(VILLAGE.x - 2.0, 0.35, VILLAGE.z - 4.5), 0.5);

    for i in 0..6 {
        let mm = box_mesh(&mut meshes, 4.0 + (i * 3 % 4) as f32, 0.7, 2.2);
        commands.spawn((
            Mesh3d(mm),
            MeshMaterial3d(m.white.clone()),
            Transform::from_xyz(-30.0 + i as f32 * 11.0, 13.0 + (i % 3) as f32 * 1.2, -14.0 + (i * 17 % 26) as f32),
            Cloud,
        ));
    }

    let rain_m = box_mesh(&mut meshes, 0.06, 0.55, 0.06);
    let rain_mat = mats.add(StandardMaterial {
        base_color: Color::srgba(0.75, 0.85, 1.0, 0.55),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for i in 0..130 {
        let px = ((i * 137 % 61) as f32 / 61.0 - 0.5) * 60.0;
        let pz = ((i * 191 % 53) as f32 / 53.0 - 0.5) * 50.0;
        let py = (i * 29 % 160) as f32 / 10.0;
        commands.spawn((
            Mesh3d(rain_m.clone()),
            MeshMaterial3d(rain_mat.clone()),
            Transform::from_xyz(px, py, pz),
            RainDrop { phase: i as f32 * 0.618 },
            Visibility::Hidden,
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

    let gm = box_mesh(&mut meshes, CELL * 0.92, 0.1, CELL * 0.92);
    commands.spawn((
        Mesh3d(gm),
        MeshMaterial3d(m.ghost_ok.clone()),
        Transform::from_xyz(0.0, 0.06, 0.0),
        Visibility::Hidden,
        Ghost,
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(26.0, 18.0, 26.0).looking_at(CAM_TARGET, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 18000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(18.0, 30.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        Sun,
    ));

    mk(
        &mut commands,
        &font,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        },
        Color::srgb(1.0, 0.95, 0.75),
        None,
        HudStats,
    );
    mk(
        &mut commands,
        &font,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            right: Val::Px(12.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        },
        Color::srgb(0.85, 0.95, 1.0),
        None,
        HudBuild,
    );
    mk(
        &mut commands,
        &font,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(30.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Color::srgb(1.0, 1.0, 1.0),
        Some(JustifyText::Center),
        HudMsg,
    );
    mk(
        &mut commands,
        &font,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(6.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Color::srgba(1.0, 1.0, 1.0, 0.75),
        Some(JustifyText::Center),
        HudHelp,
    );
    mk(
        &mut commands,
        &font,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(40.0),
            left: Val::Px(12.0),
            padding: UiRect::all(Val::Px(5.0)),
            ..default()
        },
        Color::srgb(1.0, 0.9, 0.7),
        None,
        HudAbil,
    );
}

fn weather_sys(
    time: Res<Time>,
    mut weather: ResMut<Weather>,
    sunst: Res<SunState>,
    mut clear: ResMut<ClearColor>,
    mut amb: ResMut<AmbientLight>,
    sfx: Res<Sfx>,
    assets: Option<Res<GameAssets>>,
    mut commands: Commands,
    mut drops: Query<(&mut Transform, &mut RainDrop, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let base = sunst.base_clear.to_srgba();
    let mut cc = base;
    let mut brk = 1.0f32;
    let falling = matches!(weather.kind, 2 | 3 | 4 | 5);
    let (fall_speed, sway) = match weather.kind {
        5 => (2.5, 0.9),
        4 => (22.0, 0.0),
        3 => (16.0, 0.2),
        2 => (14.0, 0.3),
        _ => (0.0, 0.0),
    };
    if weather.kind == 3 {
        weather.next -= dt;
        if weather.next <= 0.0 {
            weather.next = 2.5 + (t * 7919.0).fract() * 4.0;
            weather.flash = 0.14;
            play(&mut commands, &sfx, S_THUNDER);
            if let Some(a) = assets.as_ref() {
                let lx = ((t * 131.0).fract() - 0.5) * 50.0;
                let lz = ((t * 233.0).fract() - 0.5) * 40.0;
                commands.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mats.bolt.clone()),
                    Transform::from_xyz(lx, 7.0, lz).with_scale(Vec3::new(0.18, 14.0, 0.18)),
                    BoltFx(0.15),
                ));
            }
        }
    }
    match weather.kind {
        1 => { cc.red = base.red * 0.95 + 0.35; cc.green = base.green * 0.8 + 0.1; cc.blue = base.blue * 0.7; brk = 1.05; }
        2 => { cc.red = base.red * 0.55; cc.green = base.green * 0.6; cc.blue = base.blue * 0.65; brk = 0.72; }
        3 => { cc.red = base.red * 0.3; cc.green = base.green * 0.32; cc.blue = base.blue * 0.42; brk = 0.5; }
        4 => { cc.red = base.red * 0.6; cc.green = base.green * 0.65; cc.blue = base.blue * 0.75; brk = 0.8; }
        5 => { cc.red = base.red * 0.85 + 0.1; cc.green = base.green * 0.85 + 0.1; cc.blue = base.blue * 0.95 + 0.05; brk = 0.85; }
        _ => {}
    }
    if weather.flash > 0.0 {
        weather.flash -= dt;
        brk = 4.0;
        cc.red = cc.red * 0.3 + 0.7;
        cc.green = cc.green * 0.3 + 0.7;
        cc.blue = cc.blue * 0.3 + 0.7;
    }
    clear.0 = Color::srgba(cc.red, cc.green, cc.blue, 1.0);
    amb.brightness = sunst.base_br * brk;
    amb.color = sunst.base_acol;
    for (mut tr, rd, mut vis) in drops.iter_mut() {
        if falling {
            vis.set_if_neq(Visibility::Visible);
            tr.translation.y -= fall_speed * (0.85 + 0.3 * (rd.phase * 3.7).fract()) * dt;
            if sway > 0.0 {
                tr.translation.x += (t * 1.5 + rd.phase).sin() * sway * dt;
            }
            if tr.translation.y < 0.0 {
                tr.translation.y = 14.0 + (rd.phase * 13.0).fract() * 6.0;
                tr.translation.x = ((rd.phase * 57.0).fract() - 0.5) * 60.0;
                tr.translation.z = ((rd.phase * 91.0).fract() - 0.5) * 50.0;
            }
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

fn abil_sys(time: Res<Time>, mut abil: ResMut<Abil>) {
    let dt = time.delta_secs();
    abil.freeze_t = (abil.freeze_t - dt).max(0.0);
    abil.freeze_cd = (abil.freeze_cd - dt).max(0.0);
    abil.magnet_cd = (abil.magnet_cd - dt).max(0.0);
}

fn set_day(r: i32, clear: &mut ClearColor, amb: &mut AmbientLight, sunst: &mut SunState) {
    let (pos, ill, scol, ccol, abr, acol) = match (r - 1).rem_euclid(4) {
        0 => (
            Vec3::new(18.0, 30.0, 10.0),
            18000.0,
            Color::srgb(1.0, 0.98, 0.92),
            SKY_DAY,
            900.0,
            Color::srgb(0.85, 0.9, 1.0),
        ),
        1 => (
            Vec3::new(26.0, 7.0, 4.0),
            7000.0,
            Color::srgb(1.0, 0.55, 0.3),
            Color::srgb(0.93, 0.52, 0.32),
            420.0,
            Color::srgb(1.0, 0.7, 0.5),
        ),
        2 => (
            Vec3::new(-16.0, 24.0, -8.0),
            2200.0,
            Color::srgb(0.55, 0.65, 1.0),
            Color::srgb(0.015, 0.03, 0.08),
            130.0,
            Color::srgb(0.4, 0.5, 0.9),
        ),
        _ => (
            Vec3::new(12.0, 16.0, 18.0),
            11000.0,
            Color::srgb(1.0, 0.83, 0.65),
            Color::srgb(0.56, 0.72, 0.92),
            650.0,
            Color::srgb(0.9, 0.85, 0.9),
        ),
    };
    sunst.pos = pos;
    sunst.ill = ill;
    sunst.color = scol;
    sunst.base_clear = ccol;
    sunst.base_br = abr;
    sunst.base_acol = acol;
    clear.0 = ccol;
    amb.brightness = abr;
    amb.color = acol;
}

fn sun_apply(sunst: Res<SunState>, mut q: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>) {
    if let Ok((mut light, mut tr)) = q.single_mut() {
        light.illuminance = sunst.ill;
        light.color = sunst.color;
        tr.translation = sunst.pos;
        tr.look_at(Vec3::ZERO, Vec3::Y);
    }
}

fn start_game(
    commands: &mut Commands,
    eco: &mut Eco,
    wave: &mut Wave,
    phase: &mut PhaseRes,
    occ: &mut Occupied,
    msg: &mut Msg,
    enemies: &Query<Entity, With<Enemy>>,
    towers: &[Entity],
    projs: &Query<Entity, With<Proj>>,
    coins: &Query<(Entity, &CoinFx)>,
    bolts: &Query<Entity, With<BoltFx>>,
    clear: &mut ClearColor,
    amb: &mut AmbientLight,
    sunst: &mut SunState,
    weather: &mut Weather,
) {
    for e in enemies.iter() {
        commands.entity(e).try_despawn();
    }
    for e in towers.iter() {
        commands.entity(*e).try_despawn();
    }
    for e in projs.iter() {
        commands.entity(e).try_despawn();
    }
    for (e, _) in coins.iter() {
        commands.entity(e).try_despawn();
    }
    for e in bolts.iter() {
        commands.entity(e).try_despawn();
    }
    occ.0.clear();
    *eco = Eco { money: 140, lives: 10, round: 0 };
    *wave = Wave { to_spawn: 0, spawned: 0, timer: 0.0, break_t: 4.0, breaking: true };
    weather.kind = 0;
    weather.flash = 0.0;
    weather.next = 3.0;
    phase.0 = Phase::Play;
    msg.text = "Защити деревню!".to_string();
    msg.t = 3.0;
    set_day(1, clear, amb, sunst);
}

fn cursor_ground(q_cam: &Query<(&Camera, &GlobalTransform), With<Camera3d>>, window: &Window) -> Option<Vec3> {
    let Some(cur) = window.cursor_position() else { return None };
    let Ok((cam, gt)) = q_cam.single() else { return None };
    let Ok(ray) = cam.viewport_to_world(gt, cur) else { return None };
    let d: Vec3 = *ray.direction;
    if d.y.abs() < 1e-4 {
        return None;
    }
    let t = -ray.origin.y / d.y;
    if t < 0.0 {
        return None;
    }
    Some(ray.origin + d * t)
}

fn can_build(road: &Road, p: Vec3) -> bool {
    if p.x.abs() > 30.0 || p.z.abs() > 26.0 {
        return false;
    }
    if Vec2::new(p.x - VILLAGE.x, p.z - VILLAGE.z).length() < 11.0 {
        return false;
    }
    if p.z.abs() < 3.4 {
        return false;
    }
    if road.dist_to(p) < 2.5 {
        return false;
    }
    for t in TREES.iter() {
        if Vec2::new(p.x - t.x, p.z - t.z).length() < 2.2 {
            return false;
        }
    }
    true
}

fn build_tower(commands: &mut Commands, a: &GameAssets, kind: usize, pos: Vec3, cell: (i32, i32)) -> Entity {
    let m = &a.mats;
    let cube = a.cube.clone();
    let cyl = a.cyl.clone();
    let sphere = a.sphere.clone();
    let cost = TOWERS[kind].cost;
    let e = commands
        .spawn((
            Mesh3d(cube.clone()),
            Visibility::Visible,
            Transform::from_translation(pos),
            Tower { kind, lvl: 1, cd: 0.0, invested: cost, cell },
        ))
        .id();
    let mut base = |commands: &mut Commands, parent: Entity, h: f32, mh: Handle<StandardMaterial>| {
        commands.entity(parent).with_children(|p| {
            p.spawn((Mesh3d(cube.clone()), MeshMaterial3d(mh), Transform::from_xyz(0.0, h / 2.0, 0.0).with_scale(Vec3::new(1.7, h, 1.7))));
        });
    };
    match TOWERS[kind].kind {
        TK::Arrow => {
            base(commands, e, 1.3, m.stone.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh3d(cube.clone()), MeshMaterial3d(m.wood.clone()), Transform::from_xyz(0.0, 1.55, 0.0).with_scale(Vec3::new(2.0, 0.5, 2.0))));
                p.spawn((Mesh3d(cube.clone()), MeshMaterial3d(m.red.clone()), Transform::from_xyz(0.0, 2.1, 0.0).with_scale(Vec3::new(0.16, 0.8, 0.16))));
                p.spawn((Mesh3d(cube.clone()), MeshMaterial3d(m.gold.clone()), Transform::from_xyz(0.35, 2.35, 0.0).with_scale(Vec3::new(0.5, 0.3, 0.06))));
            });
        }
        TK::Arc => {
            base(commands, e, 0.9, m.wood_d.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh3d(cyl.clone()), MeshMaterial3d(m.wood.clone()), Transform::from_xyz(0.0, 1.1, 0.0).with_scale(Vec3::new(0.5, 1.4, 0.5)).with_rotation(Quat::from_rotation_z(0.5))));
                p.spawn((Mesh3d(cube.clone()), MeshMaterial3d(m.stone.clone()), Transform::from_xyz(0.5, 1.7, 0.0).with_scale(Vec3::new(0.45, 0.45, 0.45))));
            });
        }
        TK::AA => {
            base(commands, e, 1.2, m.stone.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh3d(cyl.clone()), MeshMaterial3d(m.metal.clone()), Transform::from_xyz(0.0, 1.7, 0.0).with_scale(Vec3::new(0.55, 1.3, 0.55)).with_rotation(Quat::from_rotation_x(-0.6))));
            });
        }
        TK::Drum => {
            base(commands, e, 0.7, m.wood_d.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh3d(cyl.clone()), MeshMaterial3d(m.wood.clone()), Transform::from_xyz(0.0, 1.2, 0.0).with_scale(Vec3::new(1.5, 1.0, 1.5)).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
                p.spawn((Mesh3d(cyl.clone()), MeshMaterial3d(m.gold.clone()), Transform::from_xyz(0.0, 1.2, 0.0).with_scale(Vec3::new(1.56, 0.16, 1.56)).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
            });
        }
        TK::Tesla => {
            base(commands, e, 1.1, m.stone.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh3d(cyl.clone()), MeshMaterial3d(m.metal.clone()), Transform::from_xyz(0.0, 1.9, 0.0).with_scale(Vec3::new(0.3, 1.6, 0.3))));
                p.spawn((Mesh3d(sphere.clone()), MeshMaterial3d(m.bolt.clone()), Transform::from_xyz(0.0, 2.8, 0.0).with_scale(Vec3::splat(0.7))));
            });
        }
    }
    e
}

#[derive(SystemParam)]
struct PlayIn<'w, 's> {
    commands: Commands<'w, 's>,
    phase: ResMut<'w, PhaseRes>,
    eco: ResMut<'w, Eco>,
    wave: ResMut<'w, Wave>,
    occ: ResMut<'w, Occupied>,
    sel: ResMut<'w, Sel>,
    msg: ResMut<'w, Msg>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    q_window: Query<'w, 's, &'static Window>,
    q_cam: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>,
    enemies: Query<'w, 's, Entity, With<Enemy>>,
    towers_q: Query<'w, 's, (Entity, &'static mut Transform, &'static mut Tower)>,
    projs: Query<'w, 's, Entity, With<Proj>>,
    coins: Query<'w, 's, (Entity, &'static CoinFx)>,
    bolts: Query<'w, 's, Entity, With<BoltFx>>,
    sfx: Res<'w, Sfx>,
    abil: ResMut<'w, Abil>,
    weather: ResMut<'w, Weather>,
    clear: ResMut<'w, ClearColor>,
    amb: ResMut<'w, AmbientLight>,
    sunst: ResMut<'w, SunState>,
    assets: Option<Res<'w, GameAssets>>,
    road: Res<'w, Road>,
}

fn input_play(
    mut p: PlayIn,
    mut ctl: ResMut<CamCtl>,
    mut motions: EventReader<MouseMotion>,
) {
    let PlayIn {
        mut commands,
        mut phase,
        mut eco,
        mut wave,
        mut occ,
        mut sel,
        mut msg,
        mouse,
        keys,
        q_window,
        q_cam,
        enemies,
        mut towers_q,
        projs,
        coins,
        bolts,
        mut clear,
        mut amb,
        assets,
        road,
        mut sunst,
        sfx,
        mut abil,
        mut weather,
    } = p;
    if keys.just_pressed(KeyCode::Digit1) { sel.0 = Some(0); }
    if keys.just_pressed(KeyCode::Digit2) { sel.0 = Some(1); }
    if keys.just_pressed(KeyCode::Digit3) { sel.0 = Some(2); }
    if keys.just_pressed(KeyCode::Digit4) { sel.0 = Some(3); }
    if keys.just_pressed(KeyCode::Digit5) { sel.0 = Some(4); }
    if keys.just_pressed(KeyCode::KeyM) && phase.0 == Phase::Play {
        if abil.magnet_cd <= 0.0 {
            let mut sum = 0.0f32;
            let mut n = 0;
            for (e, c) in coins.iter() {
                sum += c.1;
                commands.entity(e).try_despawn();
                n += 1;
            }
            if n > 0 {
                eco.money += sum as i32;
                abil.magnet_cd = 10.0;
                msg.text = format!("Магнит: +{} монет!", sum as i32);
                msg.t = 1.5;
                play(&mut commands, &sfx, S_COIN);
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyF) && phase.0 == Phase::Play {
        if abil.freeze_cd <= 0.0 {
            abil.freeze_t = 3.0;
            abil.freeze_cd = 40.0;
            msg.text = "Заморозка! Монстры стоят 3 сек.".to_string();
            msg.t = 2.0;
            play(&mut commands, &sfx, S_ZAP);
        }
    }

    if mouse.just_pressed(MouseButton::Left) {
        ctl.ldown = true;
        ctl.lmoved = 0.0;
    }
    if mouse.just_pressed(MouseButton::Right) {
        ctl.rmoved = 0.0;
    }
    for _ev in motions.read() {}

    if keys.just_pressed(KeyCode::Escape) && phase.0 == Phase::Play {
        phase.0 = Phase::Menu;
        msg.text = String::new();
        msg.t = 0.0;
    }

    if mouse.just_released(MouseButton::Right) && ctl.rmoved < 8.0 && phase.0 == Phase::Play {
        if let Ok(window) = q_window.single() {
            if let Some(p) = cursor_ground(&q_cam, &window) {
                sell_tower(&mut commands, &towers_q, &mut occ, &mut eco, &mut msg, p, &sfx);
            }
        }
    }

    if mouse.just_released(MouseButton::Left) {
        let was_click = ctl.ldown && ctl.lmoved < 8.0;
        ctl.ldown = false;
        if !was_click {
            return;
        }
        let Ok(window) = q_window.single() else { return };
        match phase.0 {
            Phase::Menu | Phase::Lose => {
                if assets.is_some() {
                    let tower_ids: Vec<Entity> = towers_q.iter().map(|(e, _, _)| e).collect();
                    start_game(
                        &mut commands, &mut *eco, &mut *wave, &mut *phase, &mut *occ, &mut *msg,
                        &enemies, &tower_ids, &projs, &coins, &bolts, &mut *clear, &mut *amb, &mut *sunst, &mut *weather,
                    );
                    play(&mut commands, &sfx, S_WIN);
                }
            }
            Phase::Play => {
                let Some(p) = cursor_ground(&q_cam, &window) else { return };
                let Some(a) = assets.as_ref() else { return };
                for (_te, mut ttr, mut tw) in towers_q.iter_mut() {
                    if ttr.translation.distance(p) < 2.0 {
                        if upgrade_tower(&mut ttr, &mut tw, &mut eco, &mut msg) { play(&mut commands, &sfx, S_COIN); }
                        return;
                    }
                }
                let Some(n) = sel.0 else {
                    msg.text = "Выбери башню клавишами 1-5".to_string();
                    msg.t = 2.0;
                    return;
                };
                let spec = &TOWERS[n];
                if eco.money < spec.cost {
                    msg.text = format!("Не хватает монет: нужно {}", spec.cost);
                    msg.t = 2.0;
                    return;
                }
                let cell = ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
                if occ.0.contains_key(&cell) || !can_build(&road, p) {
                    msg.text = "Здесь строить нельзя".to_string();
                    msg.t = 2.0;
                    return;
                }
                let pos = Vec3::new(cell.0 as f32 * CELL + CELL / 2.0, 0.0, cell.1 as f32 * CELL + CELL / 2.0);
                let te = build_tower(&mut commands, a, n, pos, cell);
                occ.0.insert(cell, te);
                eco.money -= spec.cost;
                play(&mut commands, &sfx, S_COIN);
                msg.text = format!("Поставлено: {}", spec.name);
                msg.t = 1.5;
            }
        }
    }
}

fn upgrade_tower(ttr: &mut Transform, tw: &mut Tower, eco: &mut Eco, msg: &mut Msg) -> bool {
    if tw.lvl >= 3 {
        msg.text = "Максимальный уровень".to_string();
        msg.t = 1.5;
        return false;
    }
    let cost = TOWERS[tw.kind].cost * 2 / 3;
    if eco.money < cost {
        msg.text = format!("Улучшение: нужно {} монет", cost);
        msg.t = 2.0;
        return false;
    }
    eco.money -= cost;
    tw.lvl += 1;
    tw.invested += cost;
    tw.cd = 0.0;
    ttr.scale = Vec3::splat(1.0 + 0.13 * (tw.lvl - 1) as f32);
    msg.text = format!("{} улучшена до ур. {}", TOWERS[tw.kind].name, tw.lvl);
    msg.t = 1.5;
    true
}

fn sell_tower(
    commands: &mut Commands,
    towers_q: &Query<(Entity, &mut Transform, &mut Tower)>,
    occ: &mut Occupied,
    eco: &mut Eco,
    msg: &mut Msg,
    p: Vec3,
    sfx: &Sfx,
) {
    if let Some((te, _, tw)) = towers_q.iter().find(|(_, tr, _)| tr.translation.distance(p) < 2.0) {
        let back = tw.invested * 6 / 10;
        eco.money += back;
        play(commands, sfx, S_COIN);
        msg.text = format!("{} снесена: +{} монет", TOWERS[tw.kind].name, back);
        msg.t = 1.5;
        occ.0.remove(&tw.cell);
        commands.entity(te).try_despawn();
    }
}

fn camera_ctrl(
    time: Res<Time>,
    mut ctl: ResMut<CamCtl>,
    phase: Res<PhaseRes>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motions: EventReader<MouseMotion>,
    mut wheels: EventReader<MouseWheel>,
    mut q: Query<&mut Transform, With<Camera3d>>,
) {
    let dt = time.delta_secs();
    if phase.0 == Phase::Menu && !ctl.ldown && !mouse.pressed(MouseButton::Right) {
        ctl.yaw += dt * 0.08;
    }
    for ev in motions.read() {
        if mouse.pressed(MouseButton::Left) || mouse.pressed(MouseButton::Right) || mouse.pressed(MouseButton::Middle) {
            ctl.yaw -= ev.delta.x * 0.0045;
            ctl.pitch = (ctl.pitch + ev.delta.y * 0.0045).clamp(0.12, 1.4);
            if mouse.pressed(MouseButton::Left) {
                ctl.lmoved += ev.delta.length();
            }
            if mouse.pressed(MouseButton::Right) {
                ctl.rmoved += ev.delta.length();
            }
        }
    }
    for ev in wheels.read() {
        let k = if ev.unit == bevy::input::mouse::MouseScrollUnit::Line { ev.y * 0.1 } else { ev.y * 0.02 };
        ctl.dist = (ctl.dist * (1.0 - k)).clamp(9.0, 75.0);
    }
    if keys.pressed(KeyCode::KeyQ) {
        ctl.yaw += dt * 1.2;
    }
    if keys.pressed(KeyCode::KeyE) {
        ctl.yaw -= dt * 1.2;
    }
    if keys.pressed(KeyCode::Equal) {
        ctl.dist = (ctl.dist - dt * 20.0).max(9.0);
    }
    if keys.pressed(KeyCode::Minus) {
        ctl.dist = (ctl.dist + dt * 20.0).min(75.0);
    }
    let Ok(mut tr) = q.single_mut() else { return };
    let cp = ctl.pitch.cos();
    let sp = ctl.pitch.sin();
    tr.translation = CAM_TARGET + Vec3::new(ctl.yaw.cos() * cp, sp, ctl.yaw.sin() * cp) * ctl.dist;
    tr.look_at(CAM_TARGET, Vec3::Y);
}

fn wave_sys(
    time: Res<Time>,
    mut phase: ResMut<PhaseRes>,
    mut eco: ResMut<Eco>,
    mut wave: ResMut<Wave>,
    mut msg: ResMut<Msg>,
    enemies: Query<&Enemy>,
    mut commands: Commands,
    assets: Option<Res<GameAssets>>,
    road: Res<Road>,
    mut clear: ResMut<ClearColor>,
    mut amb: ResMut<AmbientLight>,
    mut sunst: ResMut<SunState>,
    mut weather: ResMut<Weather>,
    sfx: Res<Sfx>,
) {
    let Some(a) = assets.as_ref() else { return };
    if phase.0 != Phase::Play {
        return;
    }
    let dt = time.delta_secs();
    if wave.breaking {
        wave.break_t -= dt;
        if wave.break_t <= 0.0 {
            wave.breaking = false;
            wave.timer = 1.0;
            wave.spawned = 0;
            eco.round += 1;
            set_day(eco.round, &mut clear, &mut amb, &mut sunst);
            weather.kind = (eco.round as usize * 2 + 1) % 6;
            weather.flash = 0.0;
            weather.next = 3.0;
            if eco.round % 5 == 0 {
                wave.to_spawn = 1;
                msg.text = "ГОЛЕМ ИДЁТ!".to_string();
                msg.t = 2.5;
            } else {
                wave.to_spawn = 4 + eco.round * 2;
                msg.text = format!("День {} — {}", eco.round, WNAMES[weather.kind]);
                msg.t = 2.0;
            }
            play(&mut commands, &sfx, S_SHOOT);
        }
        return;
    }
    if wave.to_spawn > 0 {
        wave.timer -= dt;
        if wave.timer <= 0.0 {
            wave.timer = 0.8;
            wave.to_spawn -= 1;
            let idx = wave.spawned;
            wave.spawned += 1;
            let r = eco.round;
            let boss = r % 5 == 0;
            let base_hp = 24.0 + r as f32 * 7.0 + (r * r) as f32 * 0.5;
            let (hp, speed, reward, bs, mat_h, air) = if boss {
                (320.0 + r as f32 * 70.0, 1.15, 80, Vec3::new(2.6, 3.2, 2.0), a.mats.golem.clone(), false)
            } else if r >= 7 && idx % 9 == 0 {
                (base_hp * 3.2, 1.5, (7 + r / 2) * 3, Vec3::new(1.9, 1.6, 1.9), a.mats.ogre.clone(), false)
            } else {
                match idx % 5 {
                    1 => (base_hp * 1.5, 1.9, 9 + r / 2, Vec3::new(1.35, 0.55, 1.55), a.mats.beetle.clone(), false),
                    2 => (base_hp * 1.1, 3.0, 8 + r / 2, Vec3::new(0.95, 0.5, 1.35), a.mats.spider.clone(), false),
                    3 if r >= 3 => (base_hp * 0.8, 3.1, 9, Vec3::new(0.75, 0.32, 0.85), a.mats.wasp.clone(), true),
                    4 if r >= 3 => (base_hp * 0.6, 2.7, 9, Vec3::new(1.1, 0.4, 1.0), a.mats.bat.clone(), true),
                    _ => (base_hp, 2.4 + (r.min(30) as f32 * 0.03), 7 + r / 2, Vec3::new(1.0, 0.7, 1.1), a.mats.slime.clone(), false),
                }
            };
            let (start, plen, pos) = if air {
                let starts = [Vec3::new(-28.0, 3.0, -18.0), Vec3::new(-28.0, 3.0, 0.0), Vec3::new(-28.0, 3.0, 16.0), Vec3::new(6.0, 3.0, -24.0)];
                let s = starts[idx as usize % 4];
                let len = s.distance(VILLAGE + Vec3::new(0.0, 3.0, 0.0));
                (s, len, s)
            } else {
                let (p, _) = road.at(0.0);
                (Vec3::ZERO, 1.0, Vec3::new(p.x, 0.42, p.z))
            };
            commands.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(mat_h),
                Transform::from_translation(pos),
                Enemy { hp, max: hp, speed, dist: 0.0, prog: 0.0, air, start, plen, reward, boss, bs },
            ));
        }
    } else if enemies.iter().count() == 0 {
        wave.breaking = true;
        wave.break_t = 5.0;
        let bonus = 25 + eco.round * 3;
        eco.money += bonus;
        msg.text = format!("День {} пройден! +{} монет", eco.round, bonus);
        msg.t = 2.5;
        play(&mut commands, &sfx, S_WIN);
    }
}

fn move_enemies(
    time: Res<Time>,
    mut commands: Commands,
    mut eco: ResMut<Eco>,
    mut phase: ResMut<PhaseRes>,
    road: Res<Road>,
    abil: Res<Abil>,
    weather: Res<Weather>,
    sfx: Res<Sfx>,
    mut pset: ParamSet<(Query<(&Transform, &Tower)>, Query<(Entity, &mut Transform, &mut Enemy)>)>,
) {
    if phase.0 != Phase::Play {
        return;
    }
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let drums: Vec<(Vec3, f32)> = pset
        .p0()
        .iter()
        .filter(|(_, tw)| TOWERS[tw.kind].kind == TK::Drum)
        .map(|(tr, tw)| (tr.translation, TOWERS[tw.kind].range + 0.8 * (tw.lvl - 1) as f32))
        .collect();
    for (e, mut tr, mut en) in pset.p1().iter_mut() {
        let mut sp = en.speed;
        if abil.freeze_t > 0.0 {
            sp = 0.0;
        }
        if weather.kind == 5 {
            sp *= 0.85;
        }
        for (dp, dr) in &drums {
            if Vec2::new(tr.translation.x - dp.x, tr.translation.z - dp.z).length() < *dr {
                sp *= 0.55;
            }
        }
        let mut died = false;
        if en.air {
            en.prog += dt * sp / en.plen;
            if en.prog >= 1.0 {
                died = true;
            }
            let end = VILLAGE + Vec3::new(0.0, 3.0, 0.0);
            tr.translation = en.start.lerp(end, en.prog.min(1.0)) + Vec3::new(0.0, (t * 3.0 + en.dist).sin() * 0.25, 0.0);
        } else {
            en.dist += dt * sp;
            if en.dist >= road.total {
                died = true;
            }
            let (p, yaw) = road.at(en.dist);
            let bob = (t * 7.0 + en.dist).sin().abs() * 0.14;
            tr.translation = Vec3::new(p.x, en.bs.y * 0.5 + 0.08 + bob, p.z);
            tr.rotation = Quat::from_rotation_y(-yaw);
        }
        let frac = (en.hp / en.max).clamp(0.0, 1.0);
        tr.scale = en.bs * (0.55 + 0.45 * frac);
        if died {
            eco.lives -= 1;
            commands.entity(e).try_despawn();
            if eco.lives <= 0 {
                phase.0 = Phase::Lose;
                play(&mut commands, &sfx, S_LOSE);
            }
        }
    }
}

fn towers_fire(
    time: Res<Time>,
    mut commands: Commands,
    weather: Res<Weather>,
    sfx: Res<Sfx>,
    mut towers_q: Query<(Entity, &Transform, &mut Tower)>,
    mut enemies_q: Query<(Entity, &Transform, &mut Enemy)>,
    assets: Option<Res<GameAssets>>,
) {
    let Some(a) = assets.as_ref() else { return };
    let dt = time.delta_secs();
    for (_te, ttr, mut tw) in &mut towers_q {
        let spec = &TOWERS[tw.kind];
        if spec.kind == TK::Drum {
            continue;
        }
        tw.cd -= dt;
        if tw.cd > 0.0 {
            continue;
        }
        let mut range = spec.range + 0.8 * (tw.lvl - 1) as f32;
        let mut dmg = spec.dmg * (1.0 + 0.5 * (tw.lvl - 1) as f32);
        match weather.kind {
            0 if spec.kind == TK::Arrow => tw.cd = spec.rate * 0.8,
            1 if spec.kind == TK::Arc => dmg *= 1.3,
            2 if spec.kind == TK::Tesla => range *= 1.25,
            3 if spec.kind == TK::Tesla => dmg *= 1.5,
            4 if spec.kind == TK::AA => tw.cd = spec.rate * 0.7,
            _ => {}
        }
        let tp = ttr.translation;
        match spec.kind {
            TK::Tesla => {
                let mut targets: Vec<(Entity, f32)> = enemies_q
                    .iter()
                    .map(|(e, tr, _)| (e, Vec2::new(tr.translation.x - tp.x, tr.translation.z - tp.z).length()))
                    .filter(|(_, d)| *d < range)
                    .collect();
                if targets.is_empty() {
                    continue;
                }
                targets.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
                targets.truncate(10);
                tw.cd = spec.rate;
                play(&mut commands, &sfx, S_ZAP);
                for (ee, _) in targets {
                    if let Ok((_, etr, mut en)) = enemies_q.get_mut(ee) {
                        en.hp -= dmg;
                        let from = tp + Vec3::new(0.0, 2.6, 0.0);
                        let to = etr.translation;
                        let dir = to - from;
                        let len = dir.length();
                        if len > 0.1 {
                            let mid = (from + to) / 2.0;
                            let rot = Quat::from_rotation_arc(Vec3::Y, dir / len);
                            commands.spawn((
                                Mesh3d(a.cube.clone()),
                                MeshMaterial3d(a.mats.bolt.clone()),
                                Transform::from_translation(mid).with_rotation(rot).with_scale(Vec3::new(0.09, len, 0.09)),
                                BoltFx(0.12),
                            ));
                        }
                    }
                }
            }
            _ => {
                let want_air = spec.kind == TK::AA;
                let mut best: Option<(Entity, f32)> = None;
                for (ee, etr, en) in enemies_q.iter() {
                    if en.air != want_air {
                        continue;
                    }
                    let d = Vec2::new(etr.translation.x - tp.x, etr.translation.z - tp.z).length();
                    if d < range && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((ee, d));
                    }
                }
                let Some((ee, _)) = best else { continue };
                tw.cd = spec.rate;
                play(&mut commands, &sfx, S_SHOOT);
                let from = tp + Vec3::new(0.0, 2.0, 0.0);
                if spec.kind == TK::Arc {
                    let to = enemies_q.get(ee).map(|(_, tr, _)| tr.translation).unwrap_or(from);
                    let dur = (from.distance(to) / 10.0).max(0.3);
                    commands.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(a.mats.stone.clone()),
                        Transform::from_translation(from).with_scale(Vec3::splat(0.5)),
                        Proj { target: ee, dmg, speed: 0.0, splash: spec.splash, arc: true, from, to, t: 0.0, dur },
                    ));
                } else {
                    commands.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mats.wood_d.clone()),
                        Transform::from_translation(from).with_scale(Vec3::new(0.12, 0.6, 0.12)),
                        Proj { target: ee, dmg, speed: 20.0, splash: 0.0, arc: false, from, to: Vec3::ZERO, t: 0.0, dur: 0.0 },
                    ));
                }
            }
        }
    }
}

fn proj_sys(
    time: Res<Time>,
    mut commands: Commands,
    sfx: Res<Sfx>,
    mut pset: ParamSet<(Query<(Entity, &mut Transform, &mut Proj)>, Query<(Entity, &Transform, &mut Enemy)>)>,
) {
    let dt = time.delta_secs();
    let epos: HashMap<Entity, Vec3> = pset.p1().iter().map(|(e, tr, _)| (e, tr.translation)).collect();
    let mut direct: HashMap<Entity, f32> = HashMap::new();
    let mut splash: Vec<(Vec3, f32, f32)> = Vec::new();
    let mut dead: Vec<Entity> = Vec::new();
    for (pe, mut tr, mut pr) in pset.p0().iter_mut() {
        if pr.arc {
            pr.t += dt / pr.dur;
            if pr.t >= 1.0 {
                splash.push((pr.to, pr.splash, pr.dmg));
                dead.push(pe);
                play(&mut commands, &sfx, S_BOOM);
                continue;
            }
            tr.translation = pr.from.lerp(pr.to, pr.t) + Vec3::new(0.0, (pr.t * std::f32::consts::PI).sin() * 4.0, 0.0);
        } else {
            let Some(to) = epos.get(&pr.target) else { dead.push(pe); continue };
            let dir = *to - tr.translation;
            let d = dir.length();
            if d < 0.8 {
                let cur = direct.get(&pr.target).copied().unwrap_or(0.0);
                direct.insert(pr.target, cur + pr.dmg);
                dead.push(pe);
                continue;
            }
            tr.translation += dir / d * pr.speed * dt;
        }
    }
    for pe in dead {
        commands.entity(pe).try_despawn();
    }
    for (ee, etr, mut en) in pset.p1().iter_mut() {
        let mut dmg = direct.get(&ee).copied().unwrap_or(0.0);
        for (to, rad, sd) in &splash {
            if Vec2::new(etr.translation.x - to.x, etr.translation.z - to.z).length() < *rad {
                dmg += sd;
            }
        }
        if dmg > 0.0 {
            en.hp -= dmg;
        }
    }
}

fn reap(
    mut commands: Commands,
    mut eco: ResMut<Eco>,
    sfx: Res<Sfx>,
    q: Query<(Entity, &Transform, &Enemy)>,
    assets: Option<Res<GameAssets>>,
) {
    let Some(a) = assets.as_ref() else { return };
    for (e, tr, en) in &q {
        if en.hp <= 0.0 {
            eco.money += en.reward;
            commands.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.mats.gold.clone()),
                Transform::from_translation(tr.translation + Vec3::new(0.0, 0.4, 0.0)).with_scale(Vec3::new(0.5, 0.12, 0.5)),
                CoinFx(1.0, en.reward as f32),
            ));
            play(&mut commands, &sfx, S_COIN);
            commands.entity(e).try_despawn();
        }
    }
}

fn fx_sys(
    time: Res<Time>,
    mut commands: Commands,
    mut coins: Query<(Entity, &mut Transform, &mut CoinFx)>,
    mut bolts: Query<(Entity, &mut BoltFx), Without<CoinFx>>,
) {
    let dt = time.delta_secs();
    for (e, mut tr, mut c) in &mut coins {
        c.0 -= dt;
        tr.translation.y += dt * 1.6;
        if c.0 <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
    for (e, mut b) in &mut bolts {
        b.0 -= dt;
        if b.0 <= 0.0 {
            commands.entity(e).try_despawn();
        }
    }
}

fn ghost_sys(
    phase: Res<PhaseRes>,
    sel: Res<Sel>,
    q_window: Query<&Window>,
    q_cam: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    road: Res<Road>,
    occ: Res<Occupied>,
    assets: Option<Res<GameAssets>>,
    mut q: Query<(&mut Transform, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Ghost>>,
) {
    let Some(a) = assets.as_ref() else { return };
    let Ok((mut tr, mut gm, mut vis)) = q.single_mut() else { return };
    if phase.0 != Phase::Play || sel.0.is_none() {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    let Ok(window) = q_window.single() else { return };
    let Some(p) = cursor_ground(&q_cam, &window) else {
        vis.set_if_neq(Visibility::Hidden);
        return;
    };
    let cell = ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
    let ok = can_build(&road, p) && !occ.0.contains_key(&cell);
    tr.translation = Vec3::new(cell.0 as f32 * CELL + CELL / 2.0, 0.06, cell.1 as f32 * CELL + CELL / 2.0);
    gm.0 = if ok { a.mats.ghost_ok.clone() } else { a.mats.ghost_bad.clone() };
    vis.set_if_neq(Visibility::Visible);
}

fn hud_sys(
    eco: Res<Eco>,
    sel: Res<Sel>,
    wave: Res<Wave>,
    phase: Res<PhaseRes>,
    weather: Res<Weather>,
    abil: Res<Abil>,
    mut msg: ResMut<Msg>,
    time: Res<Time>,
    mut stats: Query<&mut Text, (With<HudStats>, Without<HudBuild>, Without<HudMsg>, Without<HudHelp>, Without<HudAbil>)>,
    mut build: Query<&mut Text, (With<HudBuild>, Without<HudStats>, Without<HudMsg>, Without<HudHelp>, Without<HudAbil>)>,
    mut center: Query<&mut Text, (With<HudMsg>, Without<HudStats>, Without<HudBuild>, Without<HudHelp>, Without<HudAbil>)>,
    mut help: Query<&mut Text, (With<HudHelp>, Without<HudStats>, Without<HudBuild>, Without<HudMsg>, Without<HudAbil>)>,
    mut abq: Query<&mut Text, (With<HudAbil>, Without<HudStats>, Without<HudBuild>, Without<HudMsg>, Without<HudHelp>)>,
) {
    if let Ok(mut t) = stats.single_mut() {
        t.0 = format!("Монеты: {}   Жизни: {}   День: {}   Погода: {}", eco.money, eco.lives, eco.round.max(1), WNAMES[weather.kind]);
    }
    if let Ok(mut t) = build.single_mut() {
        let cur = sel.0.map(|n| TOWERS[n].name).unwrap_or("нет");
        let mut s = String::from("Башни (1-5): ");
        for (i, spec) in TOWERS.iter().enumerate() {
            if i > 0 {
                s.push_str(" · ");
            }
            s.push_str(&format!("{} {}", i + 1, spec.name));
        }
        t.0 = format!("{}  |  Выбрано: {}", s, cur);
    }
    if let Ok(mut t) = abq.single_mut() {
        let mag = if abil.magnet_cd > 0.0 { format!("{:.0}с", abil.magnet_cd) } else { "готов".to_string() };
        let fr = if abil.freeze_t > 0.0 { "ЗАМОРОЗКА!".to_string() } else if abil.freeze_cd > 0.0 { format!("{:.0}с", abil.freeze_cd) } else { "готов".to_string() };
        t.0 = format!("M — магнит: {}   F — заморозка: {}", mag, fr);
    }
    if msg.t > 0.0 {
        msg.t -= time.delta_secs();
    }
    if let Ok(mut t) = center.single_mut() {
        t.0 = match phase.0 {
            Phase::Menu => "БАШЕНКИ 3D\n\nЗащити деревню от монстров!\nКликни, чтобы играть".to_string(),
            Phase::Lose => "Деревня разрушена...\nКликни, чтобы начать заново".to_string(),
            Phase::Play => {
                if msg.t > 0.0 {
                    msg.text.clone()
                } else if wave.breaking {
                    format!("День {} через {} с", eco.round + 1, (wave.break_t.ceil() as i32).max(1))
                } else {
                    String::new()
                }
            }
        };
    }
    if let Ok(mut t) = help.single_mut() {
        t.0 = "ЛКМ — поставить/улучшить башню · ПКМ — снести · зажми ЛКМ/ПКМ и води мышкой — камера · колесо — зум · 1-5 — башни · M — магнит · F — заморозка · Esc — меню".to_string();
    }
}
