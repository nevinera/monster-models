//! Big folk that don't stand as a person does: a long-arm knuckle-walking on arms twice its
//! legs' length, and a mountain elder crawling on four stumps under a back like a ridge, trees
//! growing on it. The body's shape names which by `kind`. Trolls of a person's shape are
//! people's bodies (toon/troll.rs).
//!
//! Shapes are in each kind's own feet, scaled so its top is at the look's height. Each faces
//! +z, its left toward +x.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::paint::Painter;
use super::shaug::wave;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored, shape_of};

const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "mouth", "eyes", "eyeWhites", "dark", "teeth"],
)];

/// The kinds of giant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Knuckle-walks, hunched, on arms twice the length of its legs.
    LongArm,
    /// Crawls on four stumps, a tiny head under a back like a ridge, trees on it.
    Elder,
}

/// Each kind's name, as a body's shape gives it.
pub const KINDS: [&str; 2] = ["longarm", "elder"];

impl Kind {
    fn of(name: &str) -> Kind {
        match name {
            "elder" => Kind::Elder,
            _ => Kind::LongArm,
        }
    }

    /// Its top, in its own feet.
    pub fn top(self) -> f64 {
        match self {
            Kind::LongArm => 4.5,
            Kind::Elder => 7.6,
        }
    }
}

pub fn kind_of(look: &Look, bodies: &Bodies) -> Kind {
    let shape = shape_of(bodies, &look.body, &["giant"], "");
    Kind::of(shape.as_ref().and_then(|s| s.text("kind")).unwrap_or("longarm"))
}

/// The elder's trees along its back: where each stands, in its own feet.
pub const TREES: [[f64; 3]; 4] = [
    [0.7, 4.8, 1.3],
    [-0.8, 4.9, -0.2],
    [0.4, 4.7, -1.9],
    [-0.5, 4.3, 2.7],
];

fn limb(out: &mut Vec<Joint>, name: &str, parent: &str, pts: &[[f64; 3]]) {
    let mut prev = parent.to_string();
    let side = if name.ends_with("_l") { "_l" } else { "" };
    let base = name.trim_end_matches("_l");
    for (i, p) in pts.iter().enumerate() {
        let n = if i == 0 {
            format!("{base}{side}")
        } else {
            format!("{base}_{i}{side}")
        };
        out.push(joint(n.clone(), Some(&prev), *p));
        prev = n;
    }
}

/// A kind's skeleton, in its own feet.
pub fn joints(kind: Kind) -> Vec<Joint> {
    let mut j = vec![joint("root", None, [0.0, 0.0, 0.0])];
    match kind {
        Kind::LongArm => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.3, -0.5]));
            j.push(joint("chest", Some("pelvis"), [0.0, 3.3, 0.5]));
            j.push(joint("head", Some("chest"), [0.0, 3.55, 1.55]));
            limb(
                &mut j,
                "arm_l",
                "chest",
                &[[1.0, 3.75, 0.85], [1.55, 2.2, 1.45], [1.6, 0.6, 1.95]],
            );
            limb(
                &mut j,
                "leg_l",
                "pelvis",
                &[[0.6, 2.2, -0.5], [0.8, 1.2, -0.1], [0.8, 0.12, -0.45]],
            );
        }
        Kind::Elder => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.6, -1.8]));
            j.push(joint("chest", Some("pelvis"), [0.0, 2.7, 1.8]));
            j.push(joint("head", Some("chest"), [0.0, 2.3, 4.7]));
            limb(
                &mut j,
                "arm_l",
                "chest",
                &[[2.0, 2.3, 2.5], [2.4, 1.2, 2.8], [2.4, 0.15, 3.0]],
            );
            limb(
                &mut j,
                "leg_l",
                "pelvis",
                &[[1.9, 2.2, -2.6], [2.3, 1.1, -2.8], [2.3, 0.15, -2.6]],
            );
            for (i, t) in TREES.iter().enumerate() {
                let parent = if t[2] > 0.0 { "chest" } else { "pelvis" };
                j.push(joint(format!("tree_{i}"), Some(parent), *t));
            }
        }
    }
    j
}

pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let kind = kind_of(look, bodies);
    let canonical = mirrored(&joints(kind), 1.0);
    let s = look.height / kind.top();
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    Some(crate::frames::beast::giant::mesh(
        kind,
        look.build as f32,
        s,
        &painter,
        &canonical,
    ))
}

pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let mut out = match kind_of(look, bodies) {
        Kind::LongArm => longarm(),
        Kind::Elder => elder(),
    };
    out.push(Posed::new("Hit", 0.5, 0.0, |t| {
        let k = hump(t / 0.5, 0.0, 0.12, 0.3, 1.0);
        let mut q = Pose::default();
        q.turn("chest", [-0.2 * k, 0.15 * k, 0.1 * k])
            .turn("head", [-0.2 * k, 0.0, 0.0]);
        q
    }));
    out
}

fn basic(
    pose: impl Fn(f64, f64) -> Pose + Copy + 'static,
    speeds: (f64, f64),
    attack: impl Fn(f64) -> Pose + 'static,
    death: impl Fn(f64) -> Pose + 'static,
) -> Vec<Posed> {
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| pose(t, 0.0)),
        Posed::new("Walk_Loop", 1.2, speeds.0, move |t| pose(t / 1.2, 1.0)),
        Posed::new("Run_Fwd_Loop", 0.6, speeds.1, move |t| pose(t / 0.6, 2.0)),
        Posed::new("Attack", 1.2, 0.0, attack),
        Posed::new("Death", 2.0, 0.0, death),
    ]
}

/// It swings along on its knuckles, each arm planting and the body vaulting between them, the
/// legs shuffling after; at rest it sways and sniffs; it rears up and brings both fists down;
/// it topples forward onto its face.
fn longarm() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let s = ph.sin();
            let mut q = Pose::default();
            q.turn(
                "chest",
                [
                    0.06 * k * (2.0 * ph).sin() + 0.04 * wave(t, 0.25, 0.0),
                    0.12 * k * s,
                    0.08 * k * s,
                ],
            )
            .turn("arm_l", [0.45 * k * s, 0.0, 0.0])
            .turn("arm_r", [-0.45 * k * s, 0.0, 0.0])
            .turn("arm_1_l", [0.25 * k * (-s).max(0.0), 0.0, 0.0])
            .turn("arm_1_r", [0.25 * k * s.max(0.0), 0.0, 0.0])
            .turn("leg_l", [-0.45 * k * s, 0.0, 0.0])
            .turn("leg_r", [0.45 * k * s, 0.0, 0.0])
            .turn("leg_1_l", [0.5 * k * s.max(0.0), 0.0, 0.0])
            .turn("leg_1_r", [0.5 * k * (-s).max(0.0), 0.0, 0.0])
            .turn(
                "head",
                [
                    -0.1 + 0.12 * wave(t, 0.4, 0.0) * (1.0 - k.min(1.0)),
                    0.4 * wave(t, 0.13, 1.0) * (1.0 - k.min(1.0)),
                    0.1 * k * s,
                ],
            )
            .lift([0.0, 0.1 * k * (2.0 * ph).cos().abs(), 0.0]);
            q
        },
        (1.8, 4.2),
        |t| {
            let rear = hump(t, 0.0, 0.35, 0.45, 0.55);
            let slam = hump(t, 0.45, 0.58, 0.7, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.45 * rear + 0.15 * slam, 0.0, 0.0])
                .turn("chest", [-0.3 * rear + 0.35 * slam, 0.0, 0.0])
                .both("arm", [-2.4 * rear + 0.4 * slam, 0.0, 0.0])
                .both("arm_1", [-0.4 * rear, 0.0, 0.0])
                .turn("head", [0.3 * rear, 0.0, 0.0])
                .lift([0.0, 0.5 * rear, 0.0]);
            q
        },
        |t| {
            let fall = ease(t / 2.0 / 0.5);
            let mut q = Pose::default();
            q.turn("pelvis", [0.5 * fall, 0.0, 0.0])
                .both("arm", [0.0, 0.0, 1.2 * fall])
                .both("leg", [-0.6 * fall, 0.0, 0.0])
                .turn("head", [0.2 * fall, 0.7 * fall, 0.0])
                .lift([0.0, -1.5 * fall, 0.0]);
            q
        },
    )
}

/// It crawls very slowly, one stump at a time, its whole ridge of a back rolling, the trees on it
/// swaying; at rest it breathes, its head turning; it lifts a front stump and stamps; it settles
/// to the ground and is still, a hill again.
fn elder() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let mut q = Pose::default();
            let breathe = 1.0 + 0.015 * wave(t, 0.15, 0.0);
            q.stretch("chest", [breathe, breathe, 1.0])
                .turn("chest", [0.0, 0.05 * k * ph.sin(), 0.06 * k * ph.sin()])
                .turn("pelvis", [0.0, -0.04 * k * ph.sin(), -0.05 * k * ph.sin()])
                .turn("head", [0.08 * wave(t, 0.1, 0.0), 0.35 * wave(t, 0.07, 1.0), 0.0]);
            // One stump at a time, round in the order a four-legged walker sets them down.
            for (leg, p) in [("leg_l", 0.0), ("arm_l", 0.25), ("leg_r", 0.5), ("arm_r", 0.75)] {
                let a = ph - TAU * p;
                let lifted = a.cos().max(0.0).powi(2);
                let base = leg.trim_end_matches("_l").trim_end_matches("_r");
                let s = &leg[leg.len() - 1..];
                q.turn(leg, [0.3 * k * a.sin(), 0.0, 0.0])
                    .turn(&format!("{base}_1_{s}"), [0.4 * k * lifted, 0.0, 0.0]);
            }
            for i in 0..TREES.len() {
                q.turn(
                    &format!("tree_{i}"),
                    [
                        0.05 * wave(t, 0.3 + 0.07 * i as f64, i as f64) + 0.04 * k * ph.sin(),
                        0.0,
                        0.05 * wave(t, 0.23 + 0.05 * i as f64, 2.0 * i as f64),
                    ],
                );
            }
            q.lift([0.0, 0.04 * k * (2.0 * ph).cos().abs(), 0.0]);
            q
        },
        (0.5, 0.9),
        |t| {
            let up = hump(t, 0.0, 0.4, 0.5, 0.6);
            let down = hump(t, 0.5, 0.6, 0.75, 1.0);
            let mut q = Pose::default();
            q.turn("chest", [-0.15 * up + 0.08 * down, 0.0, 0.08 * up])
                .turn("arm_l", [-up + 0.2 * down, 0.0, 0.0])
                .turn("arm_1_l", [0.6 * up, 0.0, 0.0])
                .turn("head", [0.2 * up - 0.1 * down, 0.0, 0.0]);
            q
        },
        |t| {
            let fall = ease(t / 2.0 / 0.7);
            let mut q = Pose::default();
            q.both("arm", [0.0, 0.0, 0.7 * fall])
                .both("leg", [0.0, 0.0, 0.7 * fall])
                .turn("head", [0.4 * fall, 0.0, 0.0])
                .lift([0.0, -1.6 * fall, 0.0]);
            q
        },
    )
}

pub fn roles(_look: &Look, _bodies: &Bodies) -> Roles {
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", Some("Walk_Loop")),
        ("attack", Some("Attack")),
        ("bigAttack", Some("Attack")),
        ("cast", Some("Attack")),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Attack")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_giants_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["giant"]);
}

#[cfg(test)]
#[test]
fn every_giant_kind_is_its_own() {
    let kinds: Vec<Kind> = KINDS.iter().map(|n| Kind::of(n)).collect();
    for (i, k) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(k), "{} is another kind", KINDS[i]);
    }
}
