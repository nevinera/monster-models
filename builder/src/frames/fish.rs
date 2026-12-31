//! Fish, a port of the old client's `character/fish.js`: a shark, barracuda or piranha swims with
//! its body, a ray with its wings and a sea turtle with its flippers, as a ray does. Each floats
//! off the ground as if in water, a `mouth` bone at the front of its mouth.
//!
//! A look gives its height (for a fish, its length nose to tail; for a ray, across its wings),
//! build (thicker or thinner) and its coloration. Shapes are in the species' own feet, scaled to
//! the look's height. Each faces +z, its left toward +x.
//!
//! A fish's shape is 10ft long. rings: the body, nose to tail, as [z, half its width, half its
//! height, how far its middle sits above the swimming line]; jaw: rows of the same, the jaw's;
//! dorsal: fins on the back as [front, back, height, sweep back]; caudal: the tail fin's top tip,
//! bottom tip and how deep the notch between them is, as [up, back]; pectoral: the side fins' tip,
//! [out, down, back]; bars: dark bars down the back.

use std::f64::consts::PI;

use serde_json::Value;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_is, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] =
    &[("everything", &["back", "belly", "fins", "eyes", "dark", "teeth"])];

/// The fish's swimming line, above the ground.
const SWIM: f64 = 2.2;
const RAY_SWIM: f64 = 1.6;

const RAY_TAIL: [&str; 4] = ["tail_01", "tail_02", "tail_03", "tail_end"];

const SKELETONS: &[&str] = &["fish", "ray"];

/// A look's species, or a shark's where its body isn't a fish.
fn fish_of(look: &Look, bodies: &Bodies) -> Option<Shape> {
    shape_of(bodies, &look.body, SKELETONS, "shark")
}

/// Whether a look's body is the barracuda itself (by that name, as the old client compared them).
fn is_barracuda(look: &Look, bodies: &Bodies) -> bool {
    look.body == "barracuda" && shape_is(bodies, &look.body, SKELETONS)
}

/// A shape's rows of numbers.
fn rows(sp: &Shape, key: &str) -> Vec<Vec<f64>> {
    sp.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|r| {
                    r.as_array()
                        .map(|r| r.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The skeleton for a species, in its own feet.
fn joints(sp: &Shape) -> Vec<Joint> {
    if sp.family == "ray" {
        let y = RAY_SWIM;
        let turtle = sp.truthy("turtle");
        return vec![
            joint("root", None, [0.0, 0.0, 0.0]),
            joint("pelvis", Some("root"), [0.0, y, 0.0]),
            joint("head", Some("pelvis"), [0.0, y, if turtle { 1.35 } else { 1.0 }]),
            joint(
                "mouth",
                Some("head"),
                [0.0, y - 0.1, if turtle { 2.3 } else { 1.3 }],
            ),
            joint(
                "wing_01_l",
                Some("pelvis"),
                if turtle { [0.75, y, 0.6] } else { [0.9, y, 0.0] },
            ),
            joint(
                "wing_02_l",
                Some("wing_01_l"),
                if turtle {
                    [1.6, y - 0.05, 0.3]
                } else {
                    [2.0, y, -0.15]
                },
            ),
            joint("tail_01", Some("pelvis"), [0.0, y, -1.5]),
            joint("tail_02", Some("tail_01"), [0.0, y, -3.0]),
            joint("tail_03", Some("tail_02"), [0.0, y, -4.5]),
            joint("tail_end", Some("tail_03"), [0.0, y, -6.2]),
        ];
    }
    let y = SWIM;
    vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, y, 1.0]),
        joint("head", Some("pelvis"), [0.0, y, 2.6]),
        joint("jaw", Some("head"), [0.0, y - 0.35, 3.0]),
        joint("mouth", Some("head"), [0.0, y - 0.3, 4.4]),
        joint("fin_l", Some("pelvis"), [0.55, y - 0.45, 1.3]),
        joint("spine_01", Some("pelvis"), [0.0, y, -0.6]),
        joint("tail_01", Some("spine_01"), [0.0, y, -2.0]),
        joint("tail_02", Some("tail_01"), [0.0, y, -3.2]),
        joint("tail_03", Some("tail_02"), [0.0, y, -4.2]),
        joint("tail_end", Some("tail_03"), [0.0, y + 0.08, -4.7]),
    ]
}

/// A fish's length, or a ray's span, in its own feet.
fn size_of(sp: &Shape) -> f64 {
    if sp.family == "ray" { 6.0 } else { 10.0 }
}

/// The mesh of a look, scaled from its species' size to its height.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = fish_of(look, bodies)?;
    let s = look.height / size_of(&sp);
    let canonical = mirrored(&joints(&sp), 1.0);
    let build = (0.8 + 0.4 * look.build) as f32;
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, look.height / s);
    if sp.family == "ray" {
        let shape = crate::frames::beast::fish::RayShape {
            turtle: sp.truthy("turtle"),
            build,
            swim: RAY_SWIM as f32,
            s,
        };
        return Some(crate::frames::beast::fish::ray_mesh(&shape, &painter, &canonical));
    }
    let four = |key: &str| -> Vec<[f32; 4]> {
        rows(&sp, key)
            .iter()
            .map(|r| [0, 1, 2, 3].map(|i| r.get(i).copied().unwrap_or(0.0) as f32))
            .collect()
    };
    let caudal = sp
        .get("caudal")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let pair = |i: usize| {
        [0, 1].map(|k| {
            caudal
                .get(i)
                .and_then(|r| r.get(k))
                .and_then(Value::as_f64)
                .unwrap_or(1.0) as f32
        })
    };
    let pec = sp.nums("pectoral");
    let shape = crate::frames::beast::fish::FishShape {
        rings: four("rings"),
        jaw: four("jaw"),
        dorsal: four("dorsal"),
        caudal: (
            pair(0),
            pair(1),
            caudal.get(2).and_then(Value::as_f64).unwrap_or(0.5) as f32,
        ),
        pectoral: [0, 1, 2].map(|i| pec.get(i).copied().unwrap_or(0.5) as f32),
        gills: sp.truthy("gills"),
        bars: sp.truthy("bars"),
        build,
        swim: SWIM as f32,
        s,
    };
    Some(crate::frames::beast::fish::mesh(&shape, &painter, &canonical))
}

/// The body bent side to side in a wave running back to the tail, at phase `u`.
fn swim(q: &mut Pose, u: f64, amount: f64) {
    let wave = |k: f64, lag: f64| amount * k * (TAU * u - lag).sin();
    q.turn("head", [0.0, -wave(0.25, 0.0), 0.0])
        .turn("pelvis", [0.0, wave(0.1, 0.0), 0.0])
        .turn("spine_01", [0.0, wave(0.3, 0.6), 0.0])
        .turn("tail_01", [0.0, wave(0.5, 1.2), 0.0])
        .turn("tail_02", [0.0, wave(0.7, 1.8), 0.0])
        .turn("tail_03", [0.0, wave(0.8, 2.4), 0.0])
        .turn("tail_end", [0.0, wave(0.6, 3.0), 0.0]);
}

/// The side fins sculling.
fn scull(q: &mut Pose, u: f64, amount: f64, rest: f64) {
    q.both("fin", [0.0, 0.0, rest + amount * (TAU * u).sin()]);
}

/// The wings rippling: each part beating up and down, the outer a little after the inner.
fn beat(q: &mut Pose, u: f64, amount: f64, lag: f64) {
    q.both("wing_01", [0.0, 0.0, amount * (TAU * u).sin()]);
    q.both("wing_02", [0.0, 0.0, 1.3 * amount * (TAU * u - lag).sin()]);
}

/// A ray's tail swaying.
fn tail_sway(q: &mut Pose, u: f64, amount: f64, lift: f64) {
    for (i, n) in RAY_TAIL.iter().enumerate() {
        let i = i as f64;
        q.turn(
            n,
            [
                lift * if i != 0.0 { 1.0 } else { 0.5 },
                amount * (TAU * u - 0.8 * i).sin(),
                0.0,
            ],
        );
    }
}

fn fish_poses(barracuda: bool) -> Vec<Posed> {
    let mut clips = vec![
        Posed::new("Idle_Loop", 3.0, 0.0, |t| {
            let u = t / 3.0;
            let mut q = Pose::default();
            swim(&mut q, u, 0.12);
            scull(&mut q, u * 2.0, 0.12, 0.0);
            q.lift([0.0, 0.08 * (TAU * u).sin(), 0.0]);
            q
        }),
        Posed::new("Swim_Loop", 1.2, 8.0, |t| {
            let u = t / 1.2;
            let mut q = Pose::default();
            swim(&mut q, u, 0.3);
            scull(&mut q, u, 0.08, 0.1);
            q.lift([0.0, 0.05 * (TAU * u * 2.0).sin(), 0.0]);
            q
        }),
        Posed::new("Swim_Fast_Loop", 0.6, 20.0, |t| {
            let u = t / 0.6;
            let mut q = Pose::default();
            swim(&mut q, u, 0.42);
            scull(&mut q, u, 0.05, 0.25);
            q
        }),
        // Snout up, jaw wide, thrown forward, then shut.
        Posed::new("Bite", 1.0, 0.0, |t| {
            let u = t / 1.0;
            let lunge = hump(u, 0.2, 0.45, 0.55, 0.95);
            let open = hump(u, 0.1, 0.35, 0.48, 0.55);
            let mut q = Pose::default();
            swim(&mut q, u, 0.15);
            q.turn("head", [-0.25 * open, 0.0, 0.0])
                .turn("jaw", [0.7 * open, 0.0, 0.0]);
            scull(&mut q, 0.0, 0.0, 0.3 * lunge);
            q.lift([0.0, 0.0, 1.6 * lunge]);
            q
        }),
    ];
    if barracuda {
        // Drawn back into an S, then shot forward its own length, jaw open, and snapped shut.
        clips.push(Posed::new("Dart", 1.2, 0.0, |t| {
            let u = t / 1.2;
            let coil = hump(u, 0.0, 0.3, 0.35, 0.45);
            let shoot = hump(u, 0.35, 0.5, 0.65, 1.0);
            let open = hump(u, 0.3, 0.42, 0.55, 0.6);
            let mut q = Pose::default();
            q.turn("spine_01", [0.0, -0.3 * coil, 0.0])
                .turn("tail_01", [0.0, 0.5 * coil, 0.0])
                .turn("tail_02", [0.0, 0.6 * coil, 0.0])
                .turn("tail_03", [0.0, -0.4 * coil, 0.0])
                .turn("head", [-0.15 * open, 0.0, 0.0])
                .turn("jaw", [0.8 * open, 0.0, 0.0]);
            scull(&mut q, 0.0, 0.0, 0.4 * shoot);
            q.lift([0.0, 0.0, -0.8 * coil + 6.0 * shoot]);
            q
        }));
    } else {
        // A bite, then a shake: the body thrown side to side, rolling, the jaw shut on it.
        clips.push(Posed::new("Thrash", 1.8, 0.0, |t| {
            let u = t / 1.8;
            let bite = hump(u, 0.0, 0.15, 0.85, 1.0);
            let open = hump(u, 0.02, 0.12, 0.18, 0.22);
            let shake = hump(u, 0.2, 0.3, 0.75, 0.85) * (TAU * u * 5.0).sin();
            let mut q = Pose::default();
            swim(&mut q, u * 5.0, 0.35 * shake.abs());
            q.turn("pelvis", [0.0, 0.35 * shake, 0.3 * shake])
                .turn("head", [-0.25 * bite, -0.2 * shake, 0.0])
                .turn("jaw", [0.7 * open + 0.1 * bite, 0.0, 0.0]);
            scull(&mut q, u * 5.0, 0.2 * bite, 0.0);
            q.lift([0.0, 0.0, 1.2 * bite]);
            q
        }));
    }
    clips.extend([
        // Jaws gaping, the body bent hard one way and the other, rolling half onto its side.
        Posed::new("Frenzy", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.15, 0.8, 1.0);
            let lash = (TAU * u * 4.0).sin() * up;
            let mut q = Pose::default();
            swim(&mut q, u * 4.0, 0.4 * up);
            q.turn("pelvis", [0.0, 0.2 * lash, 0.6 * up])
                .turn("head", [-0.3 * up, -0.3 * lash, 0.0])
                .turn("jaw", [0.6 * up + 0.2 * lash * lash, 0.0, 0.0]);
            scull(&mut q, u * 4.0, 0.3 * up, 0.3 * up);
            q.lift([0.0, 0.3 * up, 0.0]);
            q
        }),
        Posed::new("Hit", 0.5, 0.0, |t| {
            let k = hump(t / 0.5, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [0.0, 0.3 * k, 0.3 * k])
                .turn("head", [0.0, 0.2 * k, 0.0])
                .turn("tail_01", [0.0, -0.3 * k, 0.0])
                .turn("tail_02", [0.0, -0.2 * k, 0.0])
                .turn("jaw", [0.3 * k, 0.0, 0.0])
                .lift([0.0, 0.0, -0.6 * k]);
            q
        }),
        // Over onto its back, the tail and fins going still, and sinking to the ground.
        Posed::new("Death", 2.6, 0.0, |t| {
            let u = t / 2.6;
            let roll = ease(u / 0.5);
            let sink = ease((u - 0.3) / 0.7);
            let twitch = hump(u, 0.0, 0.1, 0.25, 0.4) * (TAU * u * 6.0).sin();
            let mut q = Pose::default();
            swim(&mut q, u * 6.0, 0.3 * twitch);
            q.turn("pelvis", [0.1 * sink, 0.2 * twitch, PI * roll])
                .turn("jaw", [0.35 * roll, 0.0, 0.0]);
            scull(&mut q, 0.0, 0.0, -0.4 * roll);
            q.lift([0.0, -(SWIM - 0.75) * sink, 0.0]);
            q
        }),
    ]);
    clips
}

fn ray_poses(turtle: bool) -> Vec<Posed> {
    let mut clips = vec![
        Posed::new("Idle_Loop", 3.0, 0.0, |t| {
            let u = t / 3.0;
            let mut q = Pose::default();
            beat(&mut q, u * 2.0, 0.08, 0.8);
            tail_sway(&mut q, u, 0.1, 0.0);
            q.lift([0.0, 0.06 * (TAU * u).sin(), 0.0]);
            q
        }),
        Posed::new("Swim_Loop", 1.4, 6.0, |t| {
            let u = t / 1.4;
            let mut q = Pose::default();
            beat(&mut q, u, 0.35, 0.8);
            tail_sway(&mut q, u, 0.12, 0.0);
            q.lift([0.0, -0.12 * (TAU * u).sin(), 0.0]);
            q
        }),
        Posed::new("Swim_Fast_Loop", 0.8, 14.0, |t| {
            let u = t / 0.8;
            let mut q = Pose::default();
            beat(&mut q, u, 0.5, 0.8);
            tail_sway(&mut q, u, 0.08, 0.0);
            q.turn("pelvis", [0.08, 0.0, 0.0])
                .lift([0.0, -0.18 * (TAU * u).sin(), 0.0]);
            q
        }),
        // The tail brought up over the back and stabbed down ahead, the front tipped down to it.
        Posed::new("Sting", 1.2, 0.0, |t| {
            let u = t / 1.2;
            let raise = hump(u, 0.0, 0.35, 0.45, 0.6);
            let stab = hump(u, 0.4, 0.55, 0.65, 1.0);
            let mut q = Pose::default();
            for (i, n) in RAY_TAIL.iter().enumerate() {
                q.turn(
                    n,
                    [
                        (0.5 * raise + 0.9 * stab) * if i != 0 { 1.0 } else { 0.6 },
                        0.0,
                        0.0,
                    ],
                );
            }
            beat(&mut q, u, 0.1 + 0.15 * raise, 0.8);
            q.turn("pelvis", [0.25 * stab, 0.0, 0.0])
                .lift([0.0, 0.2 * raise, 0.6 * stab]);
            q
        }),
        // Up high, the wings raised, then down on top of what's ahead, wings wrapping round it.
        Posed::new("Smother", 1.6, 0.0, |t| {
            let u = t / 1.6;
            let rise = hump(u, 0.0, 0.35, 0.4, 0.55);
            let slam = hump(u, 0.4, 0.55, 0.75, 1.0);
            let mut q = Pose::default();
            q.both("wing_01", [0.0, 0.0, 0.45 * rise - 0.5 * slam]);
            q.both("wing_02", [0.0, 0.0, 0.35 * rise - 0.6 * slam]);
            tail_sway(&mut q, u, 0.15, 0.0);
            q.turn("pelvis", [-0.25 * rise + 0.2 * slam, 0.0, 0.0]).lift([
                0.0,
                1.6 * rise - 0.6 * slam,
                1.5 * slam,
            ]);
            q
        }),
        // The front up, the wings beating hard and wide, the tail lashing.
        Posed::new("Flare", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.2, 0.8, 1.0);
            let mut q = Pose::default();
            beat(&mut q, u * 3.0, 0.5 * up, 1.2);
            tail_sway(&mut q, u * 3.0, 0.4 * up, 0.3 * up);
            q.turn("pelvis", [-0.5 * up, 0.0, 0.0]).lift([0.0, 0.6 * up, 0.0]);
            q
        }),
        Posed::new("Hit", 0.5, 0.0, |t| {
            let k = hump(t / 0.5, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.2 * k, 0.0, 0.3 * k]);
            beat(&mut q, 0.25, 0.3 * k, 0.8);
            tail_sway(&mut q, 0.25, 0.3 * k, 0.0);
            q.lift([0.0, 0.1 * k, -0.4 * k]);
            q
        }),
        // Over onto its back, the wings curling, sinking to the ground.
        Posed::new("Death", 2.6, 0.0, |t| {
            let u = t / 2.6;
            let roll = ease(u / 0.5);
            let sink = ease((u - 0.3) / 0.7);
            let mut q = Pose::default();
            q.turn("pelvis", [0.0, 0.0, PI * roll]);
            q.both("wing_01", [0.0, 0.0, 0.25 * roll]);
            q.both("wing_02", [0.0, 0.0, 0.3 * roll]);
            tail_sway(&mut q, 0.3, 0.3 * roll, 0.0);
            q.lift([0.0, -(RAY_SWIM - 0.35) * sink, 0.0]);
            q
        }),
    ];
    if turtle {
        // The head drawn in, then thrust out to snap at what's ahead.
        clips.push(Posed::new("Bite", 0.9, 0.0, |t| {
            let u = t / 0.9;
            let draw = hump(u, 0.0, 0.3, 0.35, 0.45);
            let snap = hump(u, 0.35, 0.5, 0.6, 1.0);
            let mut q = Pose::default();
            q.turn("head", [0.2 * snap, 0.0, 0.0]);
            beat(&mut q, u, 0.1, 0.8);
            q.stretch("head", [1.0, 1.0, 1.0 - 0.35 * draw + 0.25 * snap])
                .lift([0.0, 0.0, 0.4 * snap]);
            q
        }));
    }
    clips
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let Some(sp) = fish_of(look, bodies) else {
        return Vec::new();
    };
    if sp.family == "ray" {
        ray_poses(sp.truthy("turtle"))
    } else {
        fish_poses(is_barracuda(look, bodies))
    }
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = fish_of(look, bodies) else {
        return Vec::new();
    };
    let (attack, big, cry) = if sp.truthy("turtle") {
        ("Bite", "Smother", "Flare")
    } else if sp.family == "ray" {
        ("Sting", "Smother", "Flare")
    } else {
        (
            "Bite",
            if is_barracuda(look, bodies) {
                "Dart"
            } else {
                "Thrash"
            },
            "Frenzy",
        )
    };
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Swim_Loop")),
        ("run", Some("Swim_Fast_Loop")),
        ("fly", None),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
        ("attack", Some(attack)),
        ("bigAttack", Some(big)),
        ("battleCry", Some(cry)),
    ]
}

#[cfg(test)]
#[test]
fn every_fish_and_rays_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["fish", "ray"]);
}
