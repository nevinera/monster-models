//! SPIKE: eyeshaugs on the new bodies: a floating ball of hide with a dozen eyeballs of every
//! size set into it, each bulging from a fleshy socket and looking its own way, and tentacles
//! hanging beneath like a jellyfish's: a few broad frilled arms and many long thin threads.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::{Coat, area, finish, v};

/// What an eyeshaug is shaped like.
pub struct EyeshaugShape {
    /// Its centre's height and its radius, in its own units.
    pub hover: f32,
    pub r: f32,
    /// The tentacles' bones: each root's angle round the underside.
    pub stalks: Vec<f32>,
    pub s: f64,
}

/// The eyes: which way each looks out of the ball, and its size against the ball's radius.
const EYES: [([f32; 3], f32); 12] = [
    ([0.38, 0.22, 0.9], 0.27),
    ([-0.5, 0.05, 0.86], 0.2),
    ([-0.1, 0.62, 0.78], 0.15),
    ([0.62, 0.62, 0.45], 0.13),
    ([-0.72, 0.5, 0.45], 0.14),
    ([0.05, -0.38, 0.92], 0.11),
    ([0.9, 0.05, 0.3], 0.17),
    ([-0.94, -0.08, 0.15], 0.12),
    ([0.15, 0.95, 0.05], 0.1),
    ([0.62, 0.42, -0.62], 0.12),
    ([-0.45, 0.62, -0.6], 0.16),
    ([0.0, 0.3, -0.95], 0.1),
];

/// An eyeball half sunk in a socket at the ball's surface along `d`: a white, an iris and pupil
/// turned toward `look`, a catchlight, and a fleshy lid swelling round it.
#[allow(clippy::too_many_arguments)]
pub(super) fn eyeball(b: &mut Build, c: Vec3, r: f32, d: Vec3, look: Vec3, er: f32, bone: u16) {
    let x = if d.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let side = x.cross(d).normalize();
    let ball = c + d * (r + er * 0.3);
    b.part = area("sclera");
    b.ball(ball, Vec3::splat(er), 0.0, [0.5; 3], bone, 12);
    b.part = area("rim");
    b.egg(
        c + d * (r - er * 0.05),
        Vec3::new(er * 1.32, er * 0.6, er * 1.32),
        side,
        d,
        0.0,
        [0.5; 3],
        bone,
        12,
    );
    let ls = if look.x.abs() < 0.9 { Vec3::X } else { Vec3::Y }
        .cross(look)
        .normalize();
    b.part = area("eyes");
    b.egg(
        ball + look * (er * 0.9),
        Vec3::new(er * 0.58, er * 0.16, er * 0.58),
        ls,
        look,
        0.0,
        [0.5; 3],
        bone,
        12,
    );
    b.part = area("pupils");
    b.egg(
        ball + look * (er * 1.0),
        Vec3::new(er * 0.27, er * 0.1, er * 0.27),
        ls,
        look,
        0.0,
        [0.5; 3],
        bone,
        8,
    );
    b.part = area("keep");
    let up = look.cross(ls).normalize();
    b.egg(
        ball + look * (er * 1.02) + up * (er * 0.25) - ls * (er * 0.22),
        Vec3::splat(er * 0.1),
        ls,
        look,
        0.0,
        [1.0; 3],
        bone,
        4,
    );
}

pub fn mesh(sp: &EyeshaugShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    // The ball's size and its eyes', big.
    let (body_k, eye_k) = (1.0, 1.3);
    let r = sp.r * body_k;
    let c = at("body");
    let bb = ix("body");

    // The ball, paler beneath.
    b.part = area("body");
    b.ball(c, Vec3::splat(r), 0.0, [0.5; 3], bb, 20);

    // The eyes, each looking a little its own way, most of them forward.
    for (i, ([dx, dy, dz], k)) in EYES.iter().enumerate() {
        let d = Vec3::new(*dx, *dy, *dz).normalize();
        let wander = Vec3::new((i as f32 * 2.3).sin(), (i as f32 * 1.7).cos(), 0.0) * 0.25;
        let look = (d + Vec3::Z * 0.35 + wander).normalize();
        eyeball(&mut b, c, r, d, look, k * r * eye_k, bb);
    }

    // Tentacles round the underside, each on its nearest bones: the root on the body, the rest
    // shared out down the stalk's two bones.
    let n = sp.stalks.len();
    let near = |ang: f32| -> usize {
        (0..n)
            .min_by(|&a, &b| {
                let d = |i: usize| {
                    let t = (sp.stalks[i] - ang).rem_euclid(std::f32::consts::TAU);
                    t.min(std::f32::consts::TAU - t)
                };
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(0)
    };
    let tentacle =
        |b: &mut Build, ang: f32, ring: f32, len: f32, r0: f32, r1: f32, wave: f32, frill: bool| {
            let i = near(ang);
            let (k1, k2) = (ix(&format!("stalk_{i}")), ix(&format!("stalk_{i}_tip")));
            let out = Vec3::new(ang.sin(), 0.0, ang.cos());
            let root = c + out * (r * ring) - Vec3::Y * (r * (1.0 - ring * ring).sqrt() - 0.02);
            let across = Vec3::Y.cross(out).normalize();
            let steps = 10;
            let pts: Vec<Vec3> = (0..=steps)
                .map(|k| {
                    let f = k as f32 / steps as f32;
                    let sway = (f * 6.0 + ang * 3.0).sin() * wave * f;
                    root + out * (0.12 * len * f) - Vec3::Y * (len * f) + across * sway
                })
                .collect();
            let skin = move |f: f32| -> Skin {
                if f < 0.08 {
                    two(bb, k1, 1.0 - f / 0.08)
                } else if f < 0.5 {
                    two(k1, k2, 1.0 - (f - 0.08) / 0.42)
                } else {
                    one(k2)
                }
            };
            b.part = area(if frill { "arms" } else { "threads" });
            for w in 0..steps {
                let (fa, fz) = (w as f32 / steps as f32, (w + 1) as f32 / steps as f32);
                let (ra, rz) = (r0 + (r1 - r0) * fa, r0 + (r1 - r0) * fz);
                let (a, z) = (pts[w], pts[w + 1]);
                let flat = if frill { 2.6 } else { 1.0 };
                b.tube(
                    a,
                    z,
                    across,
                    if frill { 6 } else { 5 },
                    &[0.0, 1.0],
                    move |t| {
                        let rr = ra + (rz - ra) * t;
                        let ripple = if frill {
                            1.0 + 0.35 * ((fa + (fz - fa) * t) * 22.0).sin()
                        } else {
                            1.0
                        };
                        (rr * flat * ripple, rr)
                    },
                    |_| [0.5; 3],
                    move |t| skin(fa + (fz - fa) * t),
                    w + 1 == steps,
                );
                if w > 0 {
                    let (bs, ws) = skin(fa);
                    b.ball(
                        a,
                        Vec3::new(ra * flat, ra, ra),
                        0.0,
                        [0.5; 3],
                        if ws[0] >= 0.5 { bs[0] } else { bs[1] },
                        5,
                    );
                }
            }
        };
    // Broad frilled arms close in under the middle.
    for j in 0..5 {
        let ang = j as f32 / 5.0 * std::f32::consts::TAU + 0.3;
        tentacle(&mut b, ang, 0.3, r * 1.5, r * 0.07, r * 0.025, r * 0.12, true);
    }
    // Long thin threads in a ring round the rim of the underside.
    for j in 0..14 {
        let ang = j as f32 / 14.0 * std::f32::consts::TAU;
        let len = r * (1.7 + 0.35 * (j as f32 * 1.9).sin());
        tentacle(&mut b, ang, 0.72, len, r * 0.03, r * 0.008, r * 0.18, false);
    }

    let coats = paint(&b, c);
    finish(b, bones, sp.s, painter, None, &coats)
}

fn paint(b: &Build, c: Vec3) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        let mut shade = 1.0;
        let name = match super::AREAS[part] {
            "body" if mid.y < c.y - 0.2 * (mid - c).length() => {
                shade = 1.2;
                "hide"
            }
            "body" => "hide",
            "rim" => {
                shade = 0.8;
                "hide"
            }
            "sclera" => "eyeWhites",
            "arms" => {
                shade = 1.3;
                "hide"
            }
            "threads" => "mouth",
            "pupils" => "dark",
            a => a,
        };
        coats[t] = Some(Coat::of(name, shade));
    }
    coats
}
