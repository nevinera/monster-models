//! Eyeshaugs: a floating ball with a dozen eyes set in it and tentacles hanging beneath like a
//! jellyfish's. The `body` bone carries the ball and its eyes; the tentacles hang from six
//! stalks round the underside, each two bones, `stalk_N` and `stalk_N_tip` below it. A `jaw`
//! bone is kept for the clips that once opened a mouth, and `mouth` marks where effects come
//! from.
//!
//! A look gives its height (to its crown, hovering), build (rounder or smaller) and its
//! coloration. Shapes are in the eyeshaug's own units, a body 1 across, scaled so its crown is
//! at the look's height. It faces +z.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::{V3, add};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "mouth", "eyes", "eyeWhites", "dark", "teeth"],
)];

/// Its centre's height, floating over its tentacles, and its radius.
const HOVER: f64 = 1.75;
const R: f64 = 0.5;

/// How many stalks the tentacles hang from, evenly round the underside.
const STALKS: usize = 6;

/// Which side a stalk `x` across is on: 1 left, -1 right, 0 in the middle.
fn side_of(x: f64) -> f64 {
    if x.abs() < 1e-6 { 0.0 } else { x.signum() }
}

/// How far round the underside stalk `i` is, from the front.
fn stalk_angle(i: usize) -> f64 {
    TAU * i as f64 / STALKS as f64
}

fn joints() -> Vec<Joint> {
    let c = [0.0, HOVER, 0.0];
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), c),
        joint("body", Some("pelvis"), c),
        joint("jaw", Some("body"), add(c, [0.0, -0.2, 0.3])),
        joint("mouth", Some("body"), add(c, [0.0, 0.0, R])),
    ];
    for i in 0..STALKS {
        let (sx, sz) = (stalk_angle(i).sin(), stalk_angle(i).cos());
        let rr = 0.3;
        let root = add(c, [sx * rr, -(R * R - rr * rr).sqrt() + 0.03, sz * rr]);
        let name = format!("stalk_{i}");
        out.push(joint(name.clone(), Some("body"), root));
        out.push(joint(
            format!("stalk_{i}_tip"),
            Some(&name),
            add(root, [sx * 0.06, -0.4, sz * 0.06]),
        ));
    }
    out
}

/// The mesh of a look.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let canonical = mirrored(&joints(), 1.0);
    let r = R * (0.85 + 0.3 * look.build);
    let shape = crate::frames::beast::eyeshaug::EyeshaugShape {
        hover: HOVER as f32,
        r: r as f32,
        stalks: (0..STALKS).map(|i| stalk_angle(i) as f32).collect(),
        s: look.height / (HOVER + r),
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    Some(crate::frames::beast::eyeshaug::mesh(&shape, &painter, &canonical))
}

/// The stalks writhing at time `t`, `amount` radians, or all pointed ahead by `aim`.
fn writhe(q: &mut Pose, t: f64, amount: f64, aim: f64) {
    for i in 0..STALKS {
        let x = stalk_angle(i).sin();
        let p = 1.3 * i as f64;
        q.turn(
            &format!("stalk_{i}"),
            [
                amount * (TAU * t * 0.7 + p).sin() + 0.9 * aim,
                amount * (TAU * t * 0.5 + p).sin(),
                amount * (TAU * t * 0.6 + p).cos() + 0.4 * aim * side_of(x),
            ],
        );
        q.turn(
            &format!("stalk_{i}_tip"),
            [
                amount * 1.4 * (TAU * t * 0.9 + p + 1.0).sin() + 0.6 * aim,
                0.0,
                amount * (TAU * t * 0.8 + p).sin(),
            ],
        );
    }
}

/// A pose of the stalks writhing.
fn writhing(t: f64, amount: f64, aim: f64) -> Pose {
    let mut q = Pose::default();
    writhe(&mut q, t, amount, aim);
    q
}

fn bob(t: f64, k: f64) -> V3 {
    [0.0, 0.05 * k * (TAU * t * 0.5).sin(), 0.0]
}

/// A look's clips.
pub fn clips(_look: &Look, _bodies: &Bodies) -> Vec<Posed> {
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, |t| {
            let mut q = writhing(t, 0.25, 0.0);
            q.turn(
                "body",
                [0.05 * (TAU * t * 0.25).sin(), 0.15 * (TAU * t * 0.25).sin(), 0.0],
            )
            .turn("jaw", [0.05 + 0.05 * (TAU * t * 0.5).sin(), 0.0, 0.0])
            .lift(bob(t, 1.0));
            q
        }),
        Posed::new("Walk_Loop", 2.0, 0.9, |t| {
            let mut q = writhing(t, 0.3, 0.0);
            q.turn("body", [0.15, 0.0, 0.0]).lift(bob(t, 1.0));
            q
        }),
        Posed::new("Run_Fwd_Loop", 1.0, 2.4, |t| {
            let mut q = writhing(t * 2.0, 0.2, 0.0);
            q.turn("body", [0.3, 0.0, 0.0]).lift(bob(t * 2.0, 0.5));
            q
        }),
        // A lunge, the mouth wide, and a snap.
        Posed::new("Bite", 0.9, 0.0, |t| {
            let u = t / 0.9;
            let lunge = hump(u, 0.15, 0.4, 0.5, 0.85);
            let open = hump(u, 0.05, 0.3, 0.4, 0.5);
            let mut q = writhing(t, 0.2, 0.0);
            q.turn("body", [0.35 * lunge, 0.0, 0.0])
                .turn("jaw", [0.9 * open, 0.0, 0.0])
                .lift([0.0, -0.1 * lunge, 0.35 * lunge]);
            q
        }),
        // Every stalk turned ahead and the great eye swelling, trembling: a gaze that burns.
        Posed::new("Gaze", 1.8, 0.0, |t| {
            let u = t / 1.8;
            let on = hump(u, 0.05, 0.3, 0.75, 0.95);
            let shake = 0.04 * (TAU * u * 15.0).sin() * on;
            let swell = 1.0 + 0.1 * on;
            let mut q = writhing(t, 0.25 * (1.0 - on), on);
            q.turn("body", [-0.05 * on + shake, shake, 0.0])
                .stretch("body", [swell, swell, swell])
                .lift([0.0, 0.1 * on, -0.1 * on]);
            q
        }),
        // Risen up, stalks flung wide, the mouth gaping.
        Posed::new("Glare", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let mut q = writhing(t * 2.0, 0.25 + 0.3 * up, -0.6 * up);
            q.turn("body", [-0.25 * up, 0.0, 0.0])
                .turn("jaw", [0.8 * up, 0.0, 0.0])
                .lift([0.0, 0.25 * up, 0.0]);
            q
        }),
        Posed::new("Hit", 0.5, 0.0, |t| {
            let q0 = hump(t / 0.5, 0.0, 0.15, 0.3, 1.0);
            let mut q = writhing(t, 0.5 * q0, 0.0);
            q.turn("body", [-0.5 * q0, 0.2 * q0, 0.0])
                .turn("jaw", [0.3 * q0, 0.0, 0.0])
                .stretch("body", [1.0 + 0.05 * q0, 1.0 - 0.08 * q0, 1.0 + 0.05 * q0])
                .lift([0.0, 0.05 * q0, -0.2 * q0]);
            q
        }),
        // It sinks to the ground, rolls forward, and its stalks droop.
        Posed::new("Death", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let fall = ease(u / 0.6);
            let droop = ease((u - 0.3) / 0.6);
            let shake = hump(u, 0.0, 0.1, 0.25, 0.4) * (TAU * u * 10.0).sin();
            let mut q = Pose::default();
            for i in 0..STALKS {
                let x = stalk_angle(i).sin();
                let side = if side_of(x) == 0.0 { 1.0 } else { side_of(x) };
                q.turn(&format!("stalk_{i}"), [0.3 * shake, 0.0, 1.2 * droop * side]);
                q.turn(&format!("stalk_{i}_tip"), [0.0, 0.0, 0.8 * droop * side]);
            }
            q.turn("body", [0.7 * fall, 0.0, 0.2 * fall])
                .turn("jaw", [0.5 * fall, 0.0, 0.0])
                .lift([0.0, -(HOVER - R * 0.95) * fall, 0.1 * fall]);
            q
        }),
    ]
}

/// The clip for each creature role.
pub fn roles(_look: &Look, _bodies: &Bodies) -> Roles {
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", Some("Walk_Loop")),
        ("attack", Some("Bite")),
        ("bigAttack", Some("Gaze")),
        ("cast", Some("Gaze")),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Glare")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_eyeshaugs_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["eyeshaug"]);
}
