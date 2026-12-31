//! Bats, a port of the old client's `character/bat.js`: a small furred body hanging between two
//! wide wings, always in the air. Each wing is an arm (shoulder, elbow, wrist) with four long
//! fingers and skin between them, back to the feet, which hang below. A `mouth` bone sits at the
//! tip of the snout.
//!
//! A look gives its height (for a bat, across its wings), build (thicker or thinner), head (its
//! head's and ears' size) and its coloration. Shapes are in the bat's own feet, a bat 10ft across,
//! scaled to the look's height. It faces +z, its left toward +x, its body tipped up, hovering.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::V3;
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] =
    &[("everything", &["fur", "wings", "claws", "eyes", "dark", "teeth"])];

const HOVER: f64 = 4.0;
const SPAN: f64 = 10.0;

/// The skeleton, in its own feet.
fn joints() -> Vec<Joint> {
    let y = HOVER;
    vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, y, 0.0]),
        joint("spine_01", Some("pelvis"), [0.0, y + 0.6, 0.3]),
        joint("head", Some("spine_01"), [0.0, y + 1.15, 0.55]),
        joint("jaw", Some("head"), [0.0, y + 1.0, 0.75]),
        joint("mouth", Some("head"), [0.0, y + 1.0, 1.15]),
        joint("wing_01_l", Some("spine_01"), [0.3, y + 0.85, 0.35]),
        joint("wing_02_l", Some("wing_01_l"), [1.6, y + 1.3, 0.1]),
        joint("wing_03_l", Some("wing_02_l"), [3.0, y + 1.05, 0.3]),
        joint("thigh_l", Some("pelvis"), [0.25, y - 0.1, -0.05]),
        joint("foot_l", Some("thigh_l"), [0.35, y - 0.95, -0.25]),
    ]
}

/// The finger tips, out from the wrist, before the clips turn them.
const FINGERS: [V3; 4] = [
    [2.0, 0.45, -0.7],
    [1.7, -0.75, -1.4],
    [0.7, -1.55, -1.25],
    [-0.6, -1.9, -0.75],
];

/// The mesh of a look, scaled from a bat 10ft across to its height.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let s = look.height / SPAN;
    let canonical = mirrored(&joints(), 1.0);
    let build = 0.8 + 0.4 * look.build;
    let big = 0.8 + 0.4 * look.head;
    let shape = crate::frames::beast::bat::BatShape {
        fingers: FINGERS.map(|f| glam::Vec3::new(f[0] as f32, f[1] as f32, f[2] as f32)),
        build: build as f32,
        big: big as f32,
        s,
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, look.height / s);
    Some(crate::frames::beast::bat::mesh(&shape, &painter, &canonical))
}

/// The wings beating at phase `u`, `amount` radians each way: the arm leads, the hand lags, and
/// the wing folds back a little on the way up.
fn flap(q: &mut Pose, u: f64, amount: f64, spread: f64) {
    let a = (TAU * u).sin();
    let fold = 0.25 * amount * (TAU * u).cos().max(0.0);
    q.both("wing_01", [0.0, fold, amount * a + spread]);
    q.both("wing_02", [0.0, fold, 0.6 * amount * (TAU * u - 0.6).sin()]);
    q.both("wing_03", [0.0, -fold, 0.5 * amount * (TAU * u - 1.2).sin()]);
}

/// The wings drawn in along the body: 0 spread, 1 folded.
fn folded(q: &mut Pose, k: f64) {
    q.both("wing_01", [0.0, 0.6 * k, -0.9 * k]);
    q.both("wing_02", [0.0, 1.4 * k, 0.4 * k]);
    q.both("wing_03", [0.0, 1.2 * k, -0.6 * k]);
}

/// Hovering at phase `u`, the wings beating `amount`, the body tipped by `pitch`.
fn hover(u: f64, amount: f64, pitch: f64) -> Pose {
    let mut q = Pose::default();
    flap(&mut q, u, amount, 0.0);
    q.turn("pelvis", [pitch, 0.0, 0.0])
        .turn("head", [-0.6 * pitch, 0.0, 0.0]);
    q.both("thigh", [0.3 * pitch, 0.0, 0.0]);
    q.lift([0.0, -0.25 * (TAU * u).sin(), 0.0]);
    q
}

/// A look's clips.
pub fn clips(_look: &Look, _bodies: &Bodies) -> Vec<Posed> {
    vec![
        Posed::new("Hover_Loop", 0.7, 0.0, |t| hover(t / 0.7, 0.75, 0.0)),
        Posed::new("Fly_Slow_Loop", 0.6, 7.0, |t| hover(t / 0.6, 0.8, 0.5)),
        Posed::new("Fly_Loop", 0.45, 18.0, |t| hover(t / 0.45, 0.85, 0.9)),
        // A dart forward, the head thrust out and the jaw wide, then back.
        Posed::new("Bite", 0.8, 0.0, |t| {
            let u = t / 0.8;
            let lunge = hump(u, 0.15, 0.4, 0.55, 0.9);
            let open = hump(u, 0.1, 0.3, 0.45, 0.55);
            let mut q = hover(u * 2.0, 0.6, 0.6 * lunge);
            let bob = q.pelvis.unwrap_or_default()[1];
            q.turn("jaw", [0.8 * open, 0.0, 0.0])
                .lift([0.0, bob, 1.6 * lunge]);
            q
        }),
        // Up high, then wings swept back and down through what's ahead, and round back up.
        Posed::new("Swoop", 1.8, 0.0, |t| {
            let u = t / 1.8;
            let rise = hump(u, 0.0, 0.3, 0.35, 0.5);
            let dive = hump(u, 0.35, 0.55, 0.6, 1.0);
            let open = hump(u, 0.4, 0.5, 0.6, 0.65);
            let mut q = Pose::default();
            flap(&mut q, u * 3.0, 0.8 * (1.0 - dive), 0.0);
            if dive > 0.0 {
                folded(&mut q, 0.6 * dive);
            }
            q.turn("pelvis", [-0.3 * rise + 1.0 * dive, 0.0, 0.0])
                .turn("head", [-0.6 * dive, 0.0, 0.0])
                .turn("jaw", [0.8 * open, 0.0, 0.0])
                .lift([0.0, 2.2 * rise - 1.6 * dive, 3.0 * dive]);
            q
        }),
        // Hanging still on wide-spread wings, trembling, the head back and the jaw wide.
        Posed::new("Screech", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.2, 0.8, 1.0);
            let shake = 0.06 * (TAU * u * 14.0).sin() * up;
            let mut q = Pose::default();
            flap(&mut q, u * 3.0, 0.75 * (1.0 - up) + 0.15 * up, 0.25 * up);
            q.turn("pelvis", [-0.2 * up, 0.0, 0.0])
                .turn("head", [-0.5 * up + shake, shake, 0.0])
                .turn("jaw", [0.9 * up, 0.0, 0.0])
                .lift([0.0, 0.6 * up, 0.0]);
            q
        }),
        Posed::new("Hit", 0.5, 0.0, |t| {
            let k = hump(t / 0.5, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            flap(&mut q, 0.75, 0.6 * k, 0.0);
            q.turn("pelvis", [-0.4 * k, 0.3 * k, 0.0])
                .turn("head", [-0.3 * k, 0.0, 0.0])
                .turn("jaw", [0.4 * k, 0.0, 0.0])
                .lift([0.0, 0.2 * k, -0.6 * k]);
            q
        }),
        // The wings crumple and it drops, turning over, to lie on the ground.
        Posed::new("Death", 1.8, 0.0, |t| {
            let u = t / 1.8;
            let fall = ease(u / 0.6);
            let flail = hump(u, 0.0, 0.1, 0.3, 0.5);
            let mut q = Pose::default();
            flap(&mut q, u * 4.0, 0.6 * flail, 0.0);
            folded(&mut q, 0.5 * fall);
            q.turn("pelvis", [1.4 * fall, 0.0, 0.8 * fall])
                .turn("head", [0.4 * fall, 0.0, 0.0])
                .turn("jaw", [0.3 * fall, 0.0, 0.0])
                .lift([0.0, -(HOVER - 0.5) * fall, 0.5 * fall]);
            q
        }),
    ]
}

/// The clip for each creature role.
pub fn roles(_look: &Look, _bodies: &Bodies) -> Roles {
    vec![
        ("idle", Some("Hover_Loop")),
        ("walk", Some("Fly_Slow_Loop")),
        ("run", Some("Fly_Loop")),
        ("fly", Some("Fly_Loop")),
        ("attack", Some("Bite")),
        ("bigAttack", Some("Swoop")),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Screech")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_bats_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["bat"]);
}
