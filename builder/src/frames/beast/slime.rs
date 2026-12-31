//! Slimes on the new bodies, jelly on two bones: `body` at the middle of its base, which squashes
//! it onto the ground, and `top`, which sways its upper half. Three kinds: a jelly, a broad
//! rounded mound, its rim spreading in lobes and bubbles swelling at its skin; an ooze of fused
//! lumps with drips running down it, eyes on nubs; and a slime, a wide puddle risen in the
//! middle, eyes on two bumps.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::{Coat, area, finish, v};

/// What a slime is shaped like.
pub struct SlimeShape {
    /// `jelly`, `ooze` or `slime`.
    pub style: String,
    /// How wide against a plain one.
    pub wide: f32,
    pub s: f64,
}

/// How tall each style stands in its own units, the look's height its top.
pub fn tall(style: &str) -> f64 {
    match style {
        "ooze" => 0.82,
        "jelly" => 0.72,
        _ => 0.42,
    }
}

/// A dome from the ground up to `h`, `r` across at its foot, its rim pushed out in `lobes` by
/// `lobe` of its radius, skinned to the base below and the top above.
#[allow(clippy::too_many_arguments)]
fn dome(b: &mut Build, at: Vec3, h: f32, r: f32, round: f32, lobes: f32, lobe: f32, bb: u16, bt: u16) {
    b.push = Some(Box::new(move |f, d| {
        let angle = d.z.atan2(d.x);
        r * lobe * (1.0 - f).powi(3) * (lobes * angle + 0.7).cos().max(-0.4)
    }));
    let rings: Vec<f32> = (0..=12).map(|i| i as f32 / 12.0).collect();
    b.tube(
        at,
        at + Vec3::Y * h,
        Vec3::X,
        18,
        &rings,
        move |f| {
            let w = r * (1.0 - f.powf(round)).max(0.0).sqrt().max(0.02);
            (w, w)
        },
        |_| [0.5; 3],
        move |f| skin(f, bb, bt),
        true,
    );
}

/// The bones of a point `f` of the way up: the base's below, the top's above, both between.
fn skin(f: f32, bb: u16, bt: u16) -> Skin {
    if f < 0.3 {
        one(bb)
    } else if f < 0.65 {
        two(bb, bt, (0.65 - f) / 0.35)
    } else {
        one(bt)
    }
}

/// A small dark bead of an eye looking out along `out`, a glint on it.
fn bead(b: &mut Build, c: Vec3, out: Vec3, r: f32, bone: u16) {
    b.part = area("eyes");
    b.ball(c, Vec3::splat(r), 0.0, [0.5; 3], bone, 8);
    b.part = area("keep");
    b.ball(
        c + (out + Vec3::Y * 0.6 - Vec3::X * 0.3).normalize() * (r * 0.75),
        Vec3::splat(r * 0.3),
        0.0,
        [0.95; 3],
        bone,
        4,
    );
}

pub fn mesh(sp: &SlimeShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let ix = |n: &str| index[n];
    let at = |n: &str| v(bones[index[n] as usize].at);
    let (bb, bt) = (ix("body"), ix("top"));
    let base = at("body");
    let w = sp.wide;
    let mut b = Build::default();
    let fwd = Vec3::Z;
    let style = match sp.style.as_str() {
        "jelly" | "ooze" => sp.style.as_str(),
        _ => "slime",
    };
    match style {
        "ooze" => {
            // A low lump, a smaller one fused on top behind, and a third leaning out in front.
            b.part = area("body");
            dome(&mut b, base, 0.5, 0.55 * w, 1.8, 3.0, 0.12, bb, bt);
            b.part = area("body");
            b.ball(
                base + Vec3::new(0.07, 0.5, -0.06),
                Vec3::new(0.3, 0.32, 0.3) * w,
                0.0,
                [0.5; 3],
                bt,
                14,
            );
            b.ball(
                base + Vec3::new(-0.2, 0.38, 0.14),
                Vec3::new(0.2, 0.18, 0.2) * w,
                0.0,
                [0.5; 3],
                bt,
                12,
            );
            // Drips down its sides, each swelling at its foot.
            b.part = area("rim");
            for (i, a) in [0.6f32, 2.1, 3.3, 4.6, 5.6].iter().enumerate() {
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let top = base + d * (0.43 * w) + Vec3::Y * (0.32 + 0.05 * (i % 2) as f32);
                let foot = base + d * (0.56 * w) + Vec3::Y * 0.02;
                b.tube(
                    top,
                    foot,
                    d,
                    6,
                    &[0.0, 0.5, 1.0],
                    move |f| {
                        let r = 0.03 - 0.008 * f;
                        (r * w, r * w)
                    },
                    |_| [0.5; 3],
                    move |f| skin(0.5 - 0.4 * f, bb, bt),
                    true,
                );
                b.ball(
                    foot + Vec3::Y * 0.02,
                    Vec3::new(0.05, 0.035, 0.05) * w,
                    0.0,
                    [0.5; 3],
                    bb,
                    8,
                );
            }
            // Eyes on two short nubs off the front of the top lump.
            for x in [-1.0f32, 1.0] {
                let root = base + Vec3::new(0.09 * x + 0.05, 0.66, 0.14) * Vec3::new(w, 1.0, w);
                let tip = root + Vec3::new(0.04 * x, 0.12, 0.08);
                b.part = area("body");
                b.tube(
                    root,
                    tip,
                    Vec3::X,
                    6,
                    &[0.0, 1.0],
                    |f| (0.04 - 0.01 * f, 0.04 - 0.01 * f),
                    |_| [0.5; 3],
                    move |_| one(bt),
                    false,
                );
                bead(&mut b, tip, fwd, 0.045, bt);
            }
        }
        "slime" => {
            // A wide spread, low at its lobed rim and risen in the middle.
            b.part = area("body");
            dome(&mut b, base, 0.28, 0.82 * w, 0.7, 6.0, 0.16, bb, bt);
            b.ball(
                base + Vec3::new(0.0, 0.2, -0.04),
                Vec3::new(0.34, 0.22, 0.32) * w,
                0.0,
                [0.5; 3],
                bt,
                14,
            );
            // Eyes on two bumps at the front of the rise.
            for x in [-1.0f32, 1.0] {
                let c = base + Vec3::new(0.11 * x * w, 0.34, 0.16 * w);
                b.part = area("body");
                b.ball(c, Vec3::splat(0.07), 0.0, [0.5; 3], bt, 10);
                bead(&mut b, c + Vec3::new(0.01 * x, 0.04, 0.05), fwd, 0.04, bt);
            }
            b.part = area("rim");
            for (x, y, z, r) in [
                (0.4f32, 0.1f32, 0.3f32, 0.05f32),
                (-0.45, 0.09, -0.2, 0.06),
                (0.2, 0.16, -0.4, 0.04),
            ] {
                b.ball(
                    base + Vec3::new(x * w, y, z * w),
                    Vec3::splat(r),
                    0.0,
                    [0.5; 3],
                    bb,
                    8,
                );
            }
        }
        _ => {
            // A broad rounded mound, its rim spreading in lobes on the ground.
            b.part = area("body");
            dome(&mut b, base, 0.72, 0.6 * w, 1.7, 4.0, 0.06, bb, bt);
            // Bubbles swelling at its skin.
            b.part = area("rim");
            for (a, y, r) in [
                (0.9f32, 0.45f32, 0.05f32),
                (2.4, 0.3, 0.04),
                (3.9, 0.52, 0.055),
                (5.2, 0.2, 0.045),
                (1.7, 0.62, 0.035),
            ] {
                let up = y / 0.72;
                let rr = 0.6 * w * (1.0 - up.powf(1.7)).max(0.0).sqrt();
                let c = base + Vec3::new(a.cos() * rr, y, a.sin() * rr);
                b.ball(
                    c,
                    Vec3::splat(r),
                    0.0,
                    [0.5; 3],
                    if up < 0.4 { bb } else { bt },
                    8,
                );
            }
            // Two small eyes set in its front.
            for x in [-1.0f32, 1.0] {
                let (y, across): (f32, f32) = (0.5, 0.12 * x);
                let up = y / 0.72;
                let rr = 0.6 * w * (1.0 - up.powf(1.7)).max(0.0).sqrt();
                let d = Vec3::new(across / rr, 0.0, 1.0).normalize();
                bead(
                    &mut b,
                    base + Vec3::new(across, y, (rr * rr - across * across).max(0.0).sqrt() - 0.015),
                    d,
                    0.06,
                    bt,
                );
            }
        }
    }
    let coats = paint(&b, base);
    finish(b, bones, sp.s, painter, None, &coats)
}

/// Each face's coat: its jelly a little darker low down and paler at its bubbles and drips.
fn paint(b: &Build, base: Vec3) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let mid = (b.corners[t * 3] + b.corners[t * 3 + 1] + b.corners[t * 3 + 2]) / 3.0;
        let (name, shade) = match super::AREAS[part] {
            "body" => ("jelly", 0.82 + 0.35 * ((mid.y - base.y) / 0.7).clamp(0.0, 1.0)),
            "rim" => ("jelly", 1.25),
            "eyes" => ("eyes", 1.0),
            a => (a, 1.0),
        };
        coats[t] = Some(Coat::of(name, f64::from(shade)));
    }
    coats
}
