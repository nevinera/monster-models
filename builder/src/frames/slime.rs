//! Slimes: jelly that squashes and stretches as it moves, gliding along the ground, built on the
//! new bodies. Its `body` bone sits at the middle of its base, so stretching it squashes the slime
//! onto the ground; its `top` bone sways the upper half. Under it, `front` and `back`, at the same
//! place, carry the front and back halves of its foot, so stretching one reaches that half out or
//! draws it in.
//!
//! A wisp is a glowing orb on the same bones, floating, motes of light circling it on an `orbit`
//! bone. It's drawn glowing.
//!
//! A look gives its height (to the top of the dome, or the wisp's float), build (wider or
//! narrower) and its coloration. Shapes are in the slime's own feet, a slime 1ft tall, scaled to
//! the look's height. It faces +z.

use std::f64::consts::PI;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::mesh::{MeshOut, PathOpts, Ring, TubeOpts, bone};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, index_of, joint, mirrored, scaled, shape_of, tag};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[("everything", &["jelly", "eyes", "dark", "eyeWhites"])];

/// How high a wisp's middle floats, in the wisp's own feet.
const FLOAT: f64 = 0.55;

/// Whether a look's body is a wisp.
fn is_wisp(look: &Look, bodies: &Bodies) -> bool {
    shape_of(bodies, &look.body, &["slime"], "slime").is_some_and(|sp| sp.truthy("wisp"))
}

fn joints(wisp: bool) -> Vec<Joint> {
    if wisp {
        return vec![
            joint("root", None, [0.0, 0.0, 0.0]),
            joint("pelvis", Some("root"), [0.0, FLOAT, 0.0]),
            joint("body", Some("pelvis"), [0.0, FLOAT, 0.0]),
            joint("top", Some("body"), [0.0, FLOAT + 0.1, 0.0]),
            joint("orbit", Some("pelvis"), [0.0, FLOAT, 0.0]),
        ];
    }
    vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, 0.0, 0.0]),
        joint("body", Some("pelvis"), [0.0, 0.0, 0.0]),
        joint("top", Some("body"), [0.0, 0.45, 0.0]),
        joint("front", Some("body"), [0.0, 0.0, 0.0]),
        joint("back", Some("body"), [0.0, 0.0, 0.0]),
    ]
}

/// The foot's corners moved from `body` onto `front` or `back`, by the half they're in. Both sit
/// where `body` does, so a corner on the line between moves the same on either.
fn split_foot(mut mesh: BodyMesh) -> BodyMesh {
    let bone = |name: &str| mesh.bones.iter().position(|b| b.name == name).map(|i| i as u16);
    let (Some(body), Some(front), Some(back)) = (bone("body"), bone("front"), bone("back")) else {
        return mesh;
    };
    for c in 0..mesh.positions.len() / 3 {
        let half = if mesh.positions[c * 3 + 2] >= 0.0 {
            front
        } else {
            back
        };
        for w in c * 4..c * 4 + 4 {
            if mesh.skin_index[w] == body && mesh.skin_weight[w] > 0.0 {
                mesh.skin_index[w] = half;
            }
        }
    }
    mesh
}

/// The mesh of a look, its scale the look's height: a wisp, or one of the slimes the body's
/// `style` names (`jelly`, `ooze`, or else a `slime`).
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = shape_of(bodies, &look.body, &["slime"], "slime")?;
    let wisp = sp.truthy("wisp");
    let s = look.height;
    let canonical = mirrored(&joints(wisp), 1.0);
    let wide = 0.8 + 0.4 * look.build;
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    if wisp {
        let mut out = MeshOut::painted(index_of(&canonical), painter);
        wisp_body(&mut out, wide);
        return Some(scaled(out, &canonical, s, true));
    }
    let style = sp.text("style").unwrap_or("slime");
    let shape = crate::frames::beast::slime::SlimeShape {
        style: style.to_string(),
        wide: wide as f32,
        s: s / crate::frames::beast::slime::tall(style),
    };
    Some(split_foot(crate::frames::beast::slime::mesh(
        &shape, &painter, &canonical,
    )))
}

/// A ball of light: a pale core inside a shell of the glow color, wisps of it trailing below, and
/// three motes circling.
fn wisp_body(out: &mut MeshOut, wide: f64) {
    let ball = |out: &mut MeshOut, y0: f64, r: f64, color: &str, bones: &str, bands: usize| {
        let rows: Vec<Ring> = (0..=bands)
            .map(|i| {
                let a = (PI * i as f64) / bands as f64;
                let w = (r * a.sin()).max(0.01);
                Ring::new([0.0, y0 - r * a.cos(), 0.0], [0.0, 1.0, 0.0], w, w, bone(bones))
            })
            .collect();
        let color = tag(color);
        out.tube(
            &rows,
            10,
            &|band, _| color.shade_clamped(1.0 + 0.08 * (band as f64).sin()),
            &TubeOpts::default(),
        );
    };
    ball(out, FLOAT, 0.2 * wide, "jelly", "body", 8);
    ball(out, FLOAT + 0.02, 0.1 * wide, "eyes", "top", 6);
    // Trailing flames below, thinning to points.
    for [x, z, len] in [[0.0, 0.0, 0.3], [0.07, 0.04, 0.22], [-0.06, -0.05, 0.24]] {
        out.path(
            &[
                [x, FLOAT - 0.1, z],
                [x * 1.3, FLOAT - 0.1 - len / 2.0, z * 1.3],
                [x * 1.6, FLOAT - 0.1 - len, z * 1.6],
            ],
            &[0.09, 0.05, 0.01].map(|r| r * wide),
            6,
            &|_, _| tag("jelly").shade_clamped(0.85),
            &|_| bone("body"),
            &PathOpts::capped(),
        );
    }
    for i in 0..3 {
        let a = (TAU * i as f64) / 3.0;
        out.gem(
            [0.34 * a.cos(), FLOAT + 0.08 * (2.0 * a).sin(), 0.34 * a.sin()],
            0.045,
            &tag("eyes"),
            &bone("orbit"),
        );
    }
}

/// Squashed by `k` (positive flatter and wider, negative taller and thinner), keeping its volume.
fn squash(pose: &mut Pose, k: f64) {
    let y = 1.0 - k;
    let across = 1.0 / y.max(0.05).sqrt();
    pose.stretch("body", [across, y, across]);
}

/// A glide at phase `u`, never leaving the ground: its front reaches out ahead, its back draws
/// up after it a beat behind, and its top rolls forward over them, swelling as the front reaches
/// and settling as the back catches up. `reach` is how far, against its own length.
fn glide(u: f64, reach: f64) -> Pose {
    let wave = |lag: f64| 0.5 - 0.5 * (TAU * (u - lag)).cos();
    let (out, up, over) = (wave(0.0), wave(0.3), wave(0.15));
    let mut q = Pose::default();
    q.stretch("front", [1.0 - 0.15 * reach * out, 1.0, 1.0 + reach * out]);
    q.stretch("back", [1.0, 1.0, 1.0 - 0.6 * reach * up]);
    q.turn("top", [0.35 * reach * (over - 0.5), 0.0, 0.0]);
    squash(&mut q, 0.4 * reach * (up - over));
    q.lift([0.0, 0.0, 0.25 * reach * (over - 0.5)]);
    q
}

fn slime_poses() -> Vec<Posed> {
    vec![
        Posed::new("Idle_Loop", 2.5, 0.0, |t| {
            let u = t / 2.5;
            let mut q = Pose::default();
            q.turn("top", [0.06 * (TAU * u * 2.0).sin(), 0.0, 0.08 * (TAU * u).sin()]);
            squash(&mut q, 0.06 * (TAU * u).sin());
            q
        }),
        Posed::new("Walk_Loop", 1.0, 1.4, |t| glide(t / 1.0, 0.45)),
        Posed::new("Run_Fwd_Loop", 0.6, 3.5, |t| glide(t / 0.6, 0.7)),
        // Up tall, then over and down onto what's ahead.
        Posed::new("Engulf", 1.2, 0.0, |t| {
            let u = t / 1.2;
            let rise = hump(u, 0.0, 0.3, 0.35, 0.5);
            let over = hump(u, 0.35, 0.55, 0.75, 1.0);
            let mut q = Pose::default();
            q.turn("top", [0.9 * over, 0.0, 0.0])
                .turn("body", [0.2 * over, 0.0, 0.0]);
            squash(&mut q, -0.45 * rise + 0.3 * over);
            q.lift([0.0, 0.0, 0.45 * over]);
            q
        }),
        // Squashed flat, a leap high, and down hard, spreading wide.
        Posed::new("Slam", 1.6, 0.0, |t| {
            let u = t / 1.6;
            let crouch = hump(u, 0.0, 0.2, 0.25, 0.3);
            let air = hump(u, 0.25, 0.45, 0.5, 0.65);
            let splat = hump(u, 0.62, 0.68, 0.8, 1.0);
            let mut q = Pose::default();
            q.turn("top", [0.2 * air, 0.0, 0.0]);
            squash(&mut q, 0.35 * crouch - 0.35 * air + 0.55 * splat);
            q.lift([0.0, 2.2 * air, 0.8 * ease((u - 0.25) / 0.4)]);
            q
        }),
        // Swelling up, shaking all over.
        Posed::new("Quiver", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.2, 0.75, 1.0);
            let shake = (TAU * u * 10.0).sin() * up;
            let swell = 1.0 + 0.3 * up;
            let mut q = Pose::default();
            q.turn("top", [0.12 * shake, 0.0, 0.15 * shake]).stretch(
                "body",
                [
                    swell * (1.0 + 0.05 * shake),
                    swell * (1.0 - 0.05 * shake),
                    swell * (1.0 + 0.05 * shake),
                ],
            );
            q
        }),
        Posed::new("Hit", 0.5, 0.0, |t| {
            let q0 = hump(t / 0.5, 0.0, 0.15, 0.3, 1.0);
            let wobble = (TAU * (t / 0.5) * 3.0).sin() * (1.0 - t / 0.5);
            let mut q = Pose::default();
            q.turn("top", [-0.4 * q0, 0.0, 0.1 * wobble]);
            squash(&mut q, 0.25 * q0 - 0.1 * wobble);
            q.lift([0.0, 0.0, -0.15 * q0]);
            q
        }),
        // Melting into a puddle.
        Posed::new("Death", 2.2, 0.0, |t| {
            let u = t / 2.2;
            let melt = ease(u / 0.85);
            let shake = hump(u, 0.0, 0.1, 0.25, 0.4) * (TAU * u * 8.0).sin();
            let mut q = Pose::default();
            q.turn("top", [0.15 * shake, 0.0, 0.0])
                .stretch("body", [1.0 + 1.1 * melt, 1.0 - 0.9 * melt, 1.0 + 1.1 * melt]);
            q
        }),
    ]
}

/// A wisp bobs and drifts, its motes circling; `spin` turns them faster.
fn drift(u: f64, bob: f64, spin: f64, lean: f64) -> Pose {
    let mut q = Pose::default();
    q.turn("orbit", [0.0, TAU * spin * u, 0.0])
        .turn("body", [lean, 0.0, 0.0])
        .lift([0.0, bob * (TAU * u).sin(), 0.0]);
    q
}

fn wisp_poses() -> Vec<Posed> {
    let even = |v: f64| [v, v, v];
    vec![
        Posed::new("Idle_Loop", 2.0, 0.0, move |t| {
            let mut q = drift(t / 2.0, 0.06, 1.0, 0.0);
            q.stretch("body", even(1.0 + 0.05 * (TAU * (t / 2.0) * 2.0).sin()));
            q
        }),
        Posed::new("Walk_Loop", 1.5, 1.6, |t| drift(t / 1.5, 0.05, 1.0, 0.15)),
        Posed::new("Run_Fwd_Loop", 1.0, 4.0, |t| drift(t, 0.04, 2.0, 0.3)),
        // A dart forward to touch, flaring, and back.
        Posed::new("Touch", 0.9, 0.0, move |t| {
            let u = t / 0.9;
            let dart = hump(u, 0.15, 0.4, 0.5, 0.85);
            let mut q = drift(u, 0.03, 1.5, 0.4 * dart);
            let bob = q.pelvis.unwrap_or_default()[1];
            q.stretch("body", even(1.0 + 0.35 * hump(u, 0.35, 0.45, 0.5, 0.7)))
                .lift([0.0, bob, 0.5 * dart]);
            q
        }),
        // Drawing in small and dim, then bursting wide, the motes flung out.
        Posed::new("Flare", 1.5, 0.0, move |t| {
            let u = t / 1.5;
            let draw = hump(u, 0.0, 0.35, 0.45, 0.55);
            let burst = hump(u, 0.45, 0.55, 0.7, 1.0);
            let k = 1.0 - 0.35 * draw + 0.9 * burst;
            let mut q = drift(u, 0.02, 3.0, 0.0);
            q.stretch("body", [k, k, k])
                .stretch("orbit", even(1.0 + 1.2 * burst));
            q
        }),
        // The motes whirling fast, the orb pulsing.
        Posed::new("Whirl", 1.6, 0.0, move |t| {
            let u = t / 1.6;
            let up = hump(u, 0.0, 0.15, 0.8, 1.0);
            let mut q = drift(u, 0.1 * up, 1.0 + 5.0 * up, 0.0);
            q.stretch("body", even(1.0 + 0.15 * up * (TAU * u * 6.0).sin()))
                .lift([0.0, 0.25 * up, 0.0]);
            q
        }),
        Posed::new("Hit", 0.5, 0.0, move |t| {
            let u = t / 0.5;
            let q0 = hump(u, 0.0, 0.15, 0.3, 1.0);
            let mut q = drift(u, 0.0, 0.5, -0.4 * q0);
            q.stretch("body", even(1.0 - 0.3 * q0))
                .lift([0.0, 0.0, -0.2 * q0]);
            q
        }),
        // Guttering and sinking to an ember on the ground, its motes settled round it, so there's a
        // body to loot.
        Posed::new("Death", 2.0, 0.0, move |t| {
            let u = t / 2.0;
            let fade = ease(u / 0.9);
            let flicker = 1.0 + 0.2 * (TAU * u * 9.0).sin() * (1.0 - fade);
            let [wide, tall] = [1.0 - 0.3 * fade, 1.0 - 0.7 * fade].map(|k| k * flicker);
            let mut q = drift(u, 0.0, 0.5, 0.0);
            q.stretch("body", [wide, tall, wide])
                .stretch("orbit", [1.0 + 0.3 * fade, 1.0 - 0.7 * fade, 1.0 + 0.3 * fade])
                .lift([0.0, -0.45 * fade, 0.0]);
            q
        }),
    ]
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    if is_wisp(look, bodies) {
        wisp_poses()
    } else {
        slime_poses()
    }
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    if is_wisp(look, bodies) {
        return vec![
            ("idle", Some("Idle_Loop")),
            ("walk", Some("Walk_Loop")),
            ("run", Some("Run_Fwd_Loop")),
            ("fly", Some("Walk_Loop")),
            ("attack", Some("Touch")),
            ("bigAttack", Some("Flare")),
            ("cast", None),
            ("shoot", None),
            ("breath", None),
            ("battleCry", Some("Whirl")),
            ("hit", Some("Hit")),
            ("death", Some("Death")),
        ];
    }
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", None),
        ("attack", Some("Engulf")),
        ("bigAttack", Some("Slam")),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Quiver")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn slimes_are_built_and_posed_as_the_old_client_did() {
    super::tests::check(&["slime"]);
}

#[cfg(test)]
#[test]
fn every_slimes_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["slime"]);
}
