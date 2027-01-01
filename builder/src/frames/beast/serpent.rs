//! SPIKE: serpents on the new bodies: a full round body, thickest behind the neck and tapering
//! along a long tail, a paler belly, and a head clearly wider than the neck behind it, a rounded
//! wedge with eyes high on its sides under a heavy brow, a jaw on its own bone and small fangs.
//! A cobra spreads a hood, a centipede runs on banded legs with fangs curling under its head, an
//! eel has a fin down its back, a coatl has feathered wings and a crest, and a great worm's head
//! is a round mouth ringed with teeth. A grub is fat and round in rings all along, its tail
//! blunt, with a small round head, little mandibles, three pairs of pointed legs under its front
//! and stubby feet along its belly.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, one, two};
use super::{Coat, Pupil, area, chain, cone, eye, finish, pyramid, v};

/// What a serpent is shaped like, from its species.
pub struct SerpentShape {
    pub r: f32,
    pub build: f32,
    /// The head's size.
    pub big: f32,
    pub markings: String,
    pub hood: bool,
    pub legs: bool,
    pub fangs: bool,
    pub fin: bool,
    pub wings: bool,
    pub crest: bool,
    pub maw: bool,
    pub grub: bool,
    /// The scale from the species' feet to the look's.
    pub s: f64,
}

const BODY: [&str; 10] = [
    "body_01", "body_02", "body_03", "body_04", "body_05", "body_06", "body_07", "body_08", "body_09",
    "body_10",
];

pub fn mesh(sp: &SerpentShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up) = (Vec3::X, Vec3::Y);
    // Heavy: a thick body, a big head and big eyes.
    let (body_k, head_k, eye_k) = (1.45, 1.55, 1.25);
    let r = sp.r * sp.build * body_k;
    let hs = sp.big * head_k;

    // The spine, tail tip to head: each joint, the bone that owns the stretch after it, and how
    // many joints it is ahead of the pelvis (behind it, negative).
    let mut spine: Vec<(Vec3, u16, f32)> = Vec::new();
    spine.push((at("tail_end"), ix("body_10"), -11.0));
    for (i, n) in BODY.iter().enumerate().rev() {
        spine.push((at(n), ix(n), -(i as f32 + 1.0)));
    }
    spine.push((at("pelvis"), ix("pelvis"), 0.0));
    for (i, n) in ["neck_01", "neck_02", "neck_03"].iter().enumerate() {
        spine.push((at(n), ix(n), i as f32 + 1.0));
    }
    spine.push((at("head"), ix("head"), 4.0));
    // Its girth k joints along: full from the neck's base back past the middle, narrowing a
    // little up the neck, and tapering down the tail to a point.
    let grub = sp.grub;
    let girth = move |k: f32| {
        if grub {
            // Fat all along, a little narrower toward the head, the tail blunt.
            return r * if k >= 0.0 {
                1.0 - 0.07 * k
            } else if k > -10.0 {
                1.0
            } else {
                1.0 - 0.6 * (-k - 10.0).powi(2)
            };
        }
        r * if k >= 0.0 {
            1.0 - 0.07 * k
        } else if k > -3.0 {
            1.0
        } else {
            (1.0 - (-k - 3.0) / 8.4).max(0.04).powf(0.85)
        }
    };
    b.part = area("body");
    for w in spine.windows(2) {
        let ((a, ba, ka), (z, bz, kz)) = (w[0], w[1]);
        // The stretch between two joints follows the bone nearer the pelvis, shared half and half
        // at the joints.
        let (own, other) = if kz <= 0.0 { (bz, ba) } else { (ba, bz) };
        let side = if (z - a).normalize().x.abs() < 0.9 { x } else { up };
        let toward_a = kz <= 0.0;
        // A grub's body is in rings, each swelling between the joints.
        let (rings, pinch): (&[f32], f32) = if grub {
            (&[0.0, 0.2, 0.5, 0.8, 1.0], 0.86)
        } else {
            (&[0.0, 0.5, 1.0], 1.0)
        };
        b.tube(
            a,
            z,
            side,
            12,
            rings,
            move |f| {
                let g = girth(ka + (kz - ka) * f) * (pinch + (1.0 - pinch) * (PI * f).sin());
                (g, g * 0.92)
            },
            |_| [0.5; 3],
            move |f| {
                let near_other = if toward_a { 1.0 - f } else { f };
                two(own, other, 1.0 - 0.5 * near_other.powi(2))
            },
            false,
        );
        if kz < 4.0 {
            let g = girth(kz) * pinch;
            b.ball(z, Vec3::new(g, g * 0.92, g), 0.0, [0.5; 3], bz, 12);
        }
    }

    // The head: back of the skull, wide temples, a rounded snout; the jaw under it.
    let head = at("head");
    let face = Vec3::new(0.0, -0.15, 1.0).normalize();
    let side_v = face.cross(up).normalize() * -1.0;
    let top = face.cross(side_v).normalize();
    let (jh, jj) = (ix("head"), ix("jaw"));
    let hp = |sx: f32, dy: f32, dz: f32| head + (side_v * sx + top * dy + face * dz) * hs;
    if grub {
        // The tail's blunt end.
        let g = girth(-11.0);
        b.ball(
            at("tail_end"),
            Vec3::new(g, g * 0.92, g),
            0.0,
            [0.5; 3],
            ix("body_10"),
            10,
        );
    }
    if grub {
        grub_head(&mut b, &hp, hs, eye_k, jh, jj);
        grub_legs(&mut b, &at, &ix, &girth);
    } else if sp.maw {
        // A great worm: the body flares into a round mouth, dark within, ringed with teeth.
        b.part = area("body");
        let (back, front) = (hp(0.0, 0.0, -0.4), hp(0.0, 0.0, 0.5));
        b.tube(
            back,
            front,
            side_v,
            16,
            &[0.0, 0.4, 0.8, 1.0],
            move |f| {
                let w = hs * (0.5 + 0.22 * f.powf(0.7));
                (w, w)
            },
            |_| [0.5; 3],
            move |_| one(jh),
            false,
        );
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let (cx, cy) = (a.cos(), a.sin());
            b.part = area("body");
            b.egg(
                hp(cx * 0.66, cy * 0.66, 0.5),
                Vec3::splat(hs * 0.15),
                x,
                up,
                0.0,
                [0.5; 3],
                jh,
                10,
            );
            b.part = area("teeth");
            cone(
                &mut b,
                hp(cx * 0.62, cy * 0.62, 0.48),
                hp(cx * 0.32, cy * 0.32, 0.62),
                0.07 * hs,
                jj,
            );
            cone(
                &mut b,
                hp(cx * 0.45, cy * 0.45, 0.4),
                hp(cx * 0.2, cy * 0.2, 0.5),
                0.05 * hs,
                jj,
            );
        }
        b.part = area("dark");
        b.egg(
            hp(0.0, 0.0, 0.42),
            Vec3::new(0.6 * hs, 0.6 * hs, 0.12 * hs),
            side_v,
            top,
            0.0,
            [0.5; 3],
            jh,
            14,
        );
        // Small eyes, deep in the folds behind the mouth.
        for s3 in [-1.0f32, 1.0] {
            eye(
                &mut b,
                hp(s3 * 0.6, 0.34, 0.05),
                side_v * s3 + top * 0.5 + face * 0.3,
                0.09 * hs * eye_k,
                Pupil::Round,
                0.0,
                jh,
                jh,
            );
        }
    } else {
        b.part = area("head");
        let eel = sp.fin;
        let bug = sp.legs;
        b.tube(
            hp(0.0, 0.02, -0.38),
            hp(0.0, -0.02, 1.0),
            side_v,
            12,
            &[0.0, 0.04, 0.12, 0.3, 0.5, 0.7, 0.84, 0.93, 0.98, 1.0],
            move |f| {
                // Widest at the temples, a third of the way along.
                let w = if f < 0.3 {
                    0.42 + 0.2 * (f / 0.3).powf(0.5)
                } else {
                    0.62 - 0.36 * ((f - 0.3) / 0.7).powf(1.6)
                };
                let d = if f < 0.3 {
                    0.3 + 0.06 * (f / 0.3)
                } else {
                    0.36 - 0.16 * ((f - 0.3) / 0.7).powf(1.3)
                };
                let k = if eel {
                    0.85
                } else if bug {
                    1.05
                } else {
                    1.0
                };
                // Rounded off at the snout and the back of the skull.
                let end = |e: f32| (1.0 - e * e).max(0.0).sqrt();
                let round = if f > 0.8 {
                    end((f - 0.8) / 0.2)
                } else if f < 0.12 {
                    0.55 + 0.45 * end(1.0 - f / 0.12)
                } else {
                    1.0
                };
                (
                    w * hs * k * round.max(0.05),
                    d * hs
                        * round.max(0.05)
                        * if eel {
                            1.15
                        } else if bug {
                            0.6
                        } else {
                            1.0
                        },
                )
            },
            |_| [0.5; 3],
            move |_| one(jh),
            true,
        );
        // The jaw, a shallow scoop under the skull.
        b.part = area("jaw");
        b.tube(
            hp(0.0, -0.22, -0.2),
            hp(0.0, -0.24, 0.8),
            side_v,
            10,
            &[0.0, 0.3, 0.7, 1.0],
            move |f| {
                let w = 0.48 - 0.26 * f.powf(1.4);
                (w * hs, 0.13 * hs)
            },
            |_| [0.5; 3],
            move |_| one(jj),
            true,
        );
        for s3 in [-1.0f32, 1.0] {
            // Eyes high on the sides, a heavy scale over each.
            if bug {
                // A centipede: a cluster of beady eyes and long feelers.
                b.part = area("dark");
                for [ex, ez, er] in [[0.4f32, 0.62, 0.07], [0.48, 0.5, 0.055], [0.36, 0.48, 0.05]] {
                    b.egg(
                        hp(s3 * ex, 0.14, ez),
                        Vec3::splat(er * hs * eye_k),
                        x,
                        up,
                        0.0,
                        [0.5; 3],
                        jh,
                        6,
                    );
                }
                b.part = area("legs");
                chain(
                    &mut b,
                    &[
                        hp(s3 * 0.2, 0.12, 0.9),
                        hp(s3 * 0.55, 0.5, 1.5),
                        hp(s3 * 0.9, 0.7, 2.3),
                        hp(s3 * 1.3, 0.6, 2.9),
                    ],
                    0.06 * hs,
                    0.015 * hs,
                    jh,
                );
            } else {
                let c = hp(s3 * 0.55, 0.16, 0.36);
                eye(
                    &mut b,
                    c,
                    side_v * s3 * 1.0 + top * 0.4 + face * 0.3,
                    0.15 * hs * eye_k,
                    Pupil::Slit,
                    0.0,
                    jh,
                    jh,
                );
                b.part = area("head");
                b.egg(
                    hp(s3 * 0.36, 0.3, 0.36),
                    Vec3::new(0.12 * hs, 0.06 * hs, 0.2 * hs),
                    side_v,
                    top,
                    0.0,
                    [0.5; 3],
                    jh,
                    8,
                );
            }
            // Nostrils.
            b.part = area("dark");
            b.egg(
                hp(s3 * 0.11, 0.1, 0.99),
                Vec3::splat(0.025 * hs),
                x,
                up,
                0.0,
                [0.5; 3],
                jh,
                4,
            );
            // Small fangs.
            if !eel && !bug {
                b.part = area("teeth");
                cone(
                    &mut b,
                    hp(s3 * 0.15, -0.16, 0.8),
                    hp(s3 * 0.15, -0.36, 0.82),
                    0.03 * hs,
                    jh,
                );
            }
            if sp.fangs {
                // A centipede's fangs, curling forward and in under its head.
                b.part = area("markings");
                chain(
                    &mut b,
                    &[
                        hp(s3 * 0.35, -0.12, 0.3),
                        hp(s3 * 0.6, -0.2, 0.8),
                        hp(s3 * 0.45, -0.22, 1.2),
                        hp(s3 * 0.12, -0.24, 1.35),
                    ],
                    0.13 * hs,
                    0.012 * hs,
                    jj,
                );
            }
        }
    }
    if sp.crest {
        b.part = area("markings");
        for [cx, len] in [[0.0f32, 1.1], [-0.17, 0.85], [0.17, 0.85]] {
            pyramid(
                &mut b,
                hp(cx, 0.2, 0.05),
                hp(cx * 1.8, 0.62, -0.9 * len),
                side_v,
                0.1 * hs,
                0.03 * hs,
                jh,
            );
        }
    }

    if sp.hood {
        // A hood: a broad flat flap around the upper neck, widest behind the head.
        let (n2, n3, h) = (at("neck_02"), at("neck_03"), at("head"));
        // Upright behind the head, from partway up the neck to the top of the skull.
        let base = n2.lerp(n3, 0.35);
        let tip = Vec3::new(base.x, h.y + 0.15 * hs, base.z + (h.z - base.z) * 0.35);
        let hside = x;
        let (k2, k3) = (ix("neck_02"), ix("neck_03"));
        b.part = area("hood");
        b.tube(
            base,
            tip,
            hside,
            14,
            &[0.0, 0.2, 0.45, 0.7, 0.9, 1.0],
            move |f| {
                let w = r * (0.85 + 2.5 * (PI * f.powf(0.65)).sin().max(0.0).powf(0.6));
                (w, r * 0.32)
            },
            |_| [0.5; 3],
            move |f| if f < 0.4 { two(k2, k3, 1.0 - f) } else { one(k3) },
            true,
        );
    }

    if sp.legs {
        for i in 0..10 {
            for side in ["l", "r"] {
                let s3 = if side == "l" { 1.0f32 } else { -1.0 };
                let kl = ix(&format!("leg_{i}_{side}"));
                let hip = at(&format!("leg_{i}_{side}"));
                let k = 1.0 - 0.05 * i as f32;
                let knee = hip + Vec3::new(s3 * r * 1.6 * k, r * 0.75, 0.15);
                let foot = Vec3::new(hip.x + s3 * r * 2.6 * k, 0.0, hip.z + 0.45);
                b.part = area("legs");
                b.tube(
                    hip,
                    knee,
                    x,
                    6,
                    &[0.0, 1.0],
                    move |f| {
                        let w = r * 0.24 * k * (1.0 - 0.25 * f);
                        (w, w)
                    },
                    |_| [0.5; 3],
                    move |_| one(kl),
                    false,
                );
                b.part = area("markings");
                b.ball(knee, Vec3::splat(r * 0.2 * k), 0.0, [0.5; 3], kl, 6);
                b.tube(
                    knee,
                    foot,
                    x,
                    6,
                    &[0.0, 1.0],
                    move |f| {
                        let w = r * 0.18 * k * (1.0 - 0.9 * f);
                        (w, w)
                    },
                    |_| [0.5; 3],
                    move |_| one(kl),
                    true,
                );
            }
        }
    }

    if sp.fin {
        // A fin along the back, behind the head to the tail, a thin raised blade.
        let mut along = vec!["neck_01", "pelvis"];
        along.extend(BODY);
        b.part = area("fin");
        for i in 0..along.len() - 1 {
            let (pa, pz) = (at(along[i]), at(along[i + 1]));
            let (ka, kz) = (ix(along[i]), ix(along[i + 1]));
            let k0 = if i == 0 { 1.0 } else { -(i as f32 - 1.0) };
            let (ga, gz) = (girth(k0), girth(k0 - 1.0));
            let (ha, hz) = (r * (0.75 - 0.04 * i as f32), r * (0.75 - 0.04 * (i + 1) as f32));
            let a0 = pa + up * (ga * 0.85);
            let z0 = pz + up * (gz * 0.85);
            let quad = [a0, z0, z0 + up * hz, a0 + up * ha];
            for t in [[0, 1, 2], [0, 2, 3]] {
                let p = t.map(|j| quad[j]);
                let s = t.map(|j| if j == 1 || j == 2 { one(kz) } else { one(ka) });
                b.tri(p, [0.5; 3], s);
                b.tri([p[0], p[2], p[1]], [0.5; 3], [s[0], s[2], s[1]]);
            }
        }
    }

    if sp.wings {
        // Feathered wings: an arm to the wrist and hand, a fan of long feathers back from it.
        for side in ["l", "r"] {
            let s3 = if side == "l" { 1.0f32 } else { -1.0 };
            let (k1, k2) = (ix(&format!("wing_01_{side}")), ix(&format!("wing_02_{side}")));
            let (sh, w) = (at(&format!("wing_01_{side}")), at(&format!("wing_02_{side}")));
            let tip = w + Vec3::new(s3 * 2.4, 0.4, -0.6);
            b.part = area("wings");
            chain(&mut b, &[sh, w], 0.22 * r / sp.r, 0.15, k1);
            chain(&mut b, &[w, tip], 0.15, 0.05, k2);
            for k in 0..9 {
                let t = k as f32 / 8.0;
                let root = if t < 0.5 {
                    tip.lerp(w, t * 2.0)
                } else {
                    w.lerp(sh, (t - 0.5) * 2.0)
                };
                let end = root + Vec3::new(s3 * (0.9 - 0.8 * t), -0.3 - 0.4 * t, -2.8 + 0.8 * t);
                let kk = if t < 0.5 { k2 } else { k1 };
                b.part = area(if k % 2 == 1 { "markings" } else { "wings" });
                pyramid(
                    &mut b,
                    root,
                    end,
                    (end - root)
                        .cross(up)
                        .normalize_or(x)
                        .cross(end - root)
                        .normalize_or(up),
                    0.05,
                    0.36,
                    kk,
                );
            }
        }
    }

    let coats = paint(&b, &spine, sp);
    let laid: Vec<f32> = b
        .corners
        .iter()
        .flat_map(|p| (laid_out(&spine, *p) * sp.s as f32).to_array())
        .collect();
    let mut mesh = finish(b, bones, sp.s, painter, None, &coats);
    mesh.pattern_at = laid;
    mesh
}

/// A grub's head: small and round, low at the front, with small simple eyes and a pair of
/// mandibles on the jaw.
fn grub_head(b: &mut Build, hp: &dyn Fn(f32, f32, f32) -> Vec3, hs: f32, eye_k: f32, jh: u16, jj: u16) {
    b.part = area("head");
    b.egg(
        hp(0.0, -0.02, 0.15),
        Vec3::new(0.55 * hs, 0.5 * hs, 0.5 * hs),
        Vec3::X,
        Vec3::Y,
        0.0,
        [0.5; 3],
        jh,
        12,
    );
    for s3 in [-1.0f32, 1.0] {
        b.part = area("eyes");
        b.egg(
            hp(s3 * 0.34, 0.1, 0.5),
            Vec3::splat(0.08 * hs * eye_k),
            Vec3::X,
            Vec3::Y,
            0.0,
            [0.5; 3],
            jh,
            6,
        );
        b.part = area("dark");
        chain(
            b,
            &[
                hp(s3 * 0.16, -0.3, 0.52),
                hp(s3 * 0.14, -0.34, 0.66),
                hp(s3 * 0.04, -0.34, 0.72),
            ],
            0.08 * hs,
            0.02 * hs,
            jj,
        );
    }
}

/// A grub's legs: three pairs of small pointed ones under its front, and stubby round feet
/// under its belly, four pairs in the middle and one at the tail.
fn grub_legs(b: &mut Build, at: &dyn Fn(&str) -> Vec3, ix: &dyn Fn(&str) -> u16, girth: &dyn Fn(f32) -> f32) {
    for (n, k) in [("neck_01", 1.0f32), ("neck_02", 2.0), ("neck_03", 3.0)] {
        let (c, bone, g) = (at(n), ix(n), girth(k));
        for s3 in [-1.0f32, 1.0] {
            let base = c + Vec3::new(s3 * 0.45 * g, -0.6 * g, 0.0);
            let tip = Vec3::new(
                c.x + s3 * 0.62 * g,
                (0.06 * g).max(c.y - 1.15 * g),
                c.z + 0.15 * g,
            );
            b.part = area("dark");
            cone(b, base, tip, 0.17 * g, bone);
        }
    }
    for (n, k) in [
        ("body_03", -3.0f32),
        ("body_04", -4.0),
        ("body_05", -5.0),
        ("body_06", -6.0),
        ("body_10", -10.0),
    ] {
        let (c, bone, g) = (at(n), ix(n), girth(k));
        for s3 in [-1.0f32, 1.0] {
            let top = c + Vec3::new(s3 * 0.42 * g, -0.6 * g, 0.0);
            let foot = Vec3::new(top.x + s3 * 0.05 * g, 0.12 * g, top.z);
            b.part = area("legs");
            b.tube(
                top,
                foot,
                Vec3::X,
                8,
                &[0.0, 1.0],
                move |f| {
                    let w = g * (0.26 - 0.06 * f);
                    (w, w)
                },
                |_| [0.5; 3],
                move |_| one(bone),
                false,
            );
            b.part = area("dark");
            b.ball(
                foot,
                Vec3::new(0.22 * g, 0.12 * g, 0.22 * g),
                0.0,
                [0.5; 3],
                bone,
                8,
            );
        }
    }
}

/// Where a point would be were the body laid out straight along +z from the tail: across it,
/// up from it and along it, so marks band round the body and follow it up the neck.
fn laid_out(spine: &[(Vec3, u16, f32)], p: Vec3) -> Vec3 {
    let mut best = (f32::MAX, Vec3::ZERO);
    let mut walked = 0.0f32;
    let last = spine.len() - 2;
    for (i, w) in spine.windows(2).enumerate() {
        let ((a, _, _), (z, _, _)) = (w[0], w[1]);
        let d = z - a;
        let len = d.length();
        // The head reaches on past the last joint.
        let f = (p - a).dot(d) / (len * len);
        let f = if i == last { f.max(0.0) } else { f.clamp(0.0, 1.0) };
        let q = a + d * f;
        let dist = (p - q).length();
        if dist < best.0 {
            let axis = d / len;
            let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
            let topv = side.cross(axis).normalize();
            let off = p - q;
            best = (dist, Vec3::new(-off.dot(side), off.dot(topv), walked + len * f));
        }
        walked += len;
    }
    best.1
}

/// How far along the spine a point lies, in joints from the pelvis, and how far round the body
/// it is from the top (0) to the belly (PI).
fn place(spine: &[(Vec3, u16, f32)], p: Vec3) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0f32, 0.0f32);
    for w in spine.windows(2) {
        let ((a, _, ka), (z, _, kz)) = (w[0], w[1]);
        let d = z - a;
        let f = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        let q = a + d * f;
        let dist = (p - q).length();
        if dist < best.0 {
            let axis = d.normalize();
            let side = axis.cross(Vec3::Y).normalize_or(Vec3::X);
            let topv = side.cross(axis).normalize();
            let out = (p - q).normalize_or_zero();
            let round = out.dot(topv).clamp(-1.0, 1.0).acos();
            best = (dist, ka + (kz - ka) * f, round);
        }
    }
    (best.1, best.2)
}

fn paint(b: &Build, spine: &[(Vec3, u16, f32)], sp: &SerpentShape) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        let mut shade = 1.0;
        // A coloration marking the scales itself, as a coral's rings, leaves off the body's own
        // markings: its scales go plain. Speckle doesn't: only patches and stripes do.
        let mut plain = None;
        let name = match super::AREAS[part] {
            "body" => {
                let (k, round) = place(spine, mid);
                // Joints are a body length apart on the species: work in steps along it.
                let u = k * 2.0;
                if round > 2.1 {
                    "belly"
                } else {
                    plain = Some("scales");
                    match sp.markings.as_str() {
                        "bands" if (u.rem_euclid(2.0)) < 0.9 => "markings",
                        "rings" => {
                            if u.rem_euclid(1.0) < 0.5 {
                                shade = 0.85;
                            }
                            "scales"
                        }
                        "diamonds" => {
                            // A chain of diamonds down the back.
                            let f = (u.rem_euclid(1.4) / 1.4 - 0.5).abs() * 2.0;
                            if round < 1.25 * (1.0 - f) {
                                "markings"
                            } else {
                                "scales"
                            }
                        }
                        "none" | "" if round < 0.6 => "markings",
                        _ => "scales",
                    }
                }
            }
            "head" if sp.grub => {
                shade = 0.8;
                "scales"
            }
            "head" if n.y < -0.5 => "belly",
            "head" => "scales",
            "jaw" if n.y < -0.2 => "belly",
            "jaw" => "scales",
            // A hood's front pale, its back marked.
            "hood" if n.z > 0.3 && mid.x.abs() < sp.r * 1.1 => "belly",
            "hood" if n.z < -0.6 => "markings",
            "hood" => "scales",
            "legs" if sp.grub => "belly",
            "legs" => "scales",
            "fin" => "markings",
            "wings" => "belly",
            "pupils" => "dark",
            a => a,
        };
        coats[t] = Some(Coat {
            plain,
            ..Coat::of(name, shade)
        });
    }
    coats
}
