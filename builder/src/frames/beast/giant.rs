//! Big folk that don't stand as a person does, on the new bodies (frames/giant.rs): skin is the
//! hide, moss, leaves and shag the mouth's color, tusks, nails and the elder's tree trunks the
//! teeth's.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::frames::giant::{Kind, TREES};
use super::super::super::paint::Painter;
use super::finish;
use super::shaug::{Kit, paint};

pub fn mesh(kind: Kind, build: f32, s: f64, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let mut k = Kit::new(bones);
    let thick = 0.85 + 0.3 * build;
    match kind {
        Kind::LongArm => longarm(&mut k, thick),
        Kind::Elder => elder(&mut k, thick),
    }
    let coats = paint(&k.b);
    finish(k.b, bones, s, painter, None, &coats)
}

/// A troll's head round `c`, `r` across, facing `fwd`: a heavy brow over small eyes, a long nose
/// drooping to a lump past the mouth, a wide mouth with tusks up out of it, ears out to the
/// sides `ears` long, and a tuft of shag on top.
fn troll_head(k: &mut Kit, c: Vec3, r: f32, fwd: Vec3, bone: u16, ears: f32) {
    let fwd = fwd.normalize();
    let side = Vec3::Y.cross(fwd).normalize();
    let up = fwd.cross(side).normalize();
    k.egg(
        c,
        Vec3::new(r * 0.85, r, r * 0.9),
        side,
        up,
        0.2,
        bone,
        "body",
        12,
    );
    // The brow, a shelf over the eyes.
    k.egg(
        c + fwd * (r * 0.62) + up * (r * 0.28),
        Vec3::new(r * 0.7, r * 0.2, r * 0.3),
        side,
        up,
        0.0,
        bone,
        "skin",
        8,
    );
    for s in [-1.0f32, 1.0] {
        let e = c + fwd * (r * 0.78) + side * (s * r * 0.3) + up * (r * 0.1);
        k.ball(e, Vec3::splat(r * 0.12), bone, "dark", 6);
        k.ball(e + fwd * (r * 0.06), Vec3::splat(r * 0.06), bone, "eyes", 6);
        // An ear out to the side and back.
        let root = c + side * (s * r * 0.8);
        k.cone(
            root,
            root + (side * s * 1.0 + up * 0.25 - fwd * 0.35).normalize() * (r * ears),
            r * 0.22,
            bone,
            "body",
        );
        // A tusk up out of the lower jaw.
        let t = c + fwd * (r * 0.7) + side * (s * r * 0.35) - up * (r * 0.55);
        k.cone(
            t,
            t + up * (r * 0.4) + side * (s * r * 0.08),
            r * 0.08,
            bone,
            "teeth",
        );
    }
    // The nose, out from between the eyes and down to a great lump.
    let root = c + fwd * (r * 0.85);
    let tip = c + fwd * (r * 1.45) - up * (r * 0.45);
    k.seg(root, tip, r * 0.16, r * 0.24, bone, "body", 8);
    k.ball(tip, Vec3::new(r * 0.3, r * 0.27, r * 0.28), bone, "body", 8);
    k.egg(
        c + fwd * (r * 0.72) - up * (r * 0.5),
        Vec3::new(r * 0.5, r * 0.08, r * 0.2),
        side,
        up,
        0.0,
        bone,
        "dark",
        8,
    );
    for i in 0..5 {
        let a = (i as f32 / 4.0 - 0.5) * 1.6;
        let base = c + up * (r * 0.9) + side * (a * r * 0.35) - fwd * (r * 0.1);
        k.cone(
            base,
            base + (up + side * (a * 0.5) - fwd * 0.6).normalize() * (r * 0.6),
            r * 0.16,
            bone,
            "threads",
        );
    }
}

/// A hunched body on short legs, knuckle-walking on arms twice their length, shag down its back.
fn longarm(k: &mut Kit, thick: f32) {
    let (pb, cb, hb) = (k.ix("pelvis"), k.ix("chest"), k.ix("head"));
    let (pelvis, chest, head) = (k.at("pelvis"), k.at("chest"), k.at("head"));
    k.egg(
        pelvis,
        Vec3::new(0.75, 0.6, 0.6) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        pb,
        "body",
        12,
    );
    k.seg(pelvis, chest, 0.62 * thick, 0.85 * thick, pb, "body", 10);
    let lean = (chest - pelvis).normalize();
    k.egg(
        chest,
        Vec3::new(1.05, 0.95, 0.8) * thick,
        Vec3::X,
        lean,
        0.1,
        cb,
        "body",
        14,
    );
    // A hump of shoulders over the chest, a sagging belly under it.
    k.egg(
        chest + Vec3::new(0.0, 0.45, -0.2),
        Vec3::new(0.95, 0.5, 0.7) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        cb,
        "body",
        12,
    );
    k.egg(
        (chest + pelvis) / 2.0 + Vec3::new(0.0, -0.3, 0.35),
        Vec3::new(0.7, 0.55, 0.55) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        pb,
        "belly",
        12,
    );
    // Shag down the hump and back.
    for i in 0..18 {
        let f = (i % 6) as f32 / 5.0;
        let row = (i / 6) as f32;
        let x = (f - 0.5) * 1.4 * thick;
        let base = chest + Vec3::new(x, 0.85 - 0.45 * row, -0.45 - 0.35 * row);
        let on = if row < 2.0 { cb } else { pb };
        k.cone(base, base + Vec3::new(x * 0.2, -0.45, -0.35), 0.2, on, "threads");
    }
    troll_head(
        k,
        head + Vec3::new(0.0, 0.05, 0.1),
        0.5,
        Vec3::new(0.0, -0.25, 1.0),
        hb,
        0.95,
    );
    for s in ["l", "r"] {
        let names = ["arm", "arm_1", "arm_2", "leg", "leg_1", "leg_2"];
        let [a0, a1, a2, l0, l1, l2] = names.map(|b| k.ix(&format!("{b}_{s}")));
        let spots = names.map(|b| k.at(&format!("{b}_{s}")));
        let at = |b: &str| spots[names.iter().position(|n| *n == b).unwrap_or(0)];
        k.seg(at("arm"), at("arm_1"), 0.34 * thick, 0.27 * thick, a0, "body", 8);
        k.ball(at("arm_1"), Vec3::splat(0.27 * thick), a1, "body", 8);
        k.seg(at("arm_1"), at("arm_2"), 0.3 * thick, 0.25 * thick, a1, "body", 8);
        // A fist on its knuckles.
        let fist = at("arm_2") - Vec3::Y * 0.2;
        k.mitt(fist, Vec3::Z * 0.4 - Vec3::Y, Vec3::Z, 0.42 * thick, a2, "body");
        k.seg(at("leg"), at("leg_1"), 0.34 * thick, 0.27 * thick, l0, "body", 8);
        k.seg(
            at("leg_1"),
            at("leg_2"),
            0.27 * thick,
            0.22 * thick,
            l1,
            "body",
            8,
        );
        let foot = at("leg_2") + Vec3::new(0.0, -0.02, 0.3);
        k.egg(
            foot,
            Vec3::new(0.28, 0.14, 0.5) * thick,
            Vec3::X,
            Vec3::Y,
            0.0,
            l2,
            "skin",
            8,
        );
        for t in 0..3 {
            let x = (t as f32 - 1.0) * 0.14;
            let toe = foot + Vec3::new(x, -0.02, 0.45 * thick);
            k.cone(toe, toe + Vec3::new(x * 0.3, -0.05, 0.18), 0.06, l2, "claws");
        }
    }
}

/// A back like a ridge over four stumps: rocks breaking through it, moss over it, trees growing
/// on it, and a tiny head low at its front.
fn elder(k: &mut Kit, thick: f32) {
    let (pb, cb, hb) = (k.ix("pelvis"), k.ix("chest"), k.ix("head"));
    let (pelvis, chest, head) = (k.at("pelvis"), k.at("chest"), k.at("head"));
    // The mound: eggs overlapping from tail to brow, highest in the middle, each on the bone
    // nearer it, a paler underside below.
    let _ = (pelvis, chest);
    for (z, ry, rx) in [
        (-3.5f32, 1.5f32, 2.0f32),
        (-2.1, 2.0, 2.45),
        (-0.7, 2.25, 2.65),
        (0.7, 2.25, 2.65),
        (2.1, 2.0, 2.45),
        (3.4, 1.55, 2.0),
    ] {
        let on = if z > 0.0 { cb } else { pb };
        let c = Vec3::new(0.0, 2.85, z);
        k.egg(
            c,
            Vec3::new(rx, ry, 2.2) * thick,
            Vec3::X,
            Vec3::Y,
            0.15,
            on,
            "body",
            14,
        );
        k.egg(
            c - Vec3::Y * (ry * 0.45),
            Vec3::new(rx * 0.8, ry * 0.5, 1.5) * thick,
            Vec3::X,
            Vec3::Y,
            0.0,
            on,
            "belly",
            10,
        );
    }
    // Rocks breaking through along the ridge, and moss in their lee.
    for i in 0..9 {
        let f = i as f32 / 8.0;
        let z = 3.2 - 6.6 * f;
        let x = 0.6 * (i as f32 * 2.1).sin();
        let y = 2.85 + 2.25 * thick * (1.0 - (z / 4.6).powi(2)).max(0.0).sqrt() - 0.1;
        let on = if z > 0.0 { cb } else { pb };
        let r = 0.4 + 0.2 * ((i * 3) % 4) as f32 / 3.0;
        k.egg(
            Vec3::new(x, y, z),
            Vec3::new(r, r * 1.1, r * 0.9),
            Vec3::X,
            Vec3::new(x * 0.2, 1.0, 0.1).normalize(),
            0.3,
            on,
            "skin",
            7,
        );
        k.egg(
            Vec3::new(-x * 0.9 + 0.5 * (i as f32).cos(), y - 0.3, z - 0.35),
            Vec3::new(1.2, 0.3, 1.0),
            Vec3::X,
            Vec3::Y,
            0.0,
            on,
            "threads",
            8,
        );
    }
    // Trees on the back, each on a bone of its own so it sways.
    for (i, t) in TREES.iter().enumerate() {
        let tb = k.ix(&format!("tree_{i}"));
        let base = Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32);
        let tall = 1.6 + 0.4 * (i % 2) as f32;
        let top = base + Vec3::new(0.15, tall, -0.1);
        k.seg(base - Vec3::Y * 0.3, top, 0.16, 0.08, tb, "claws", 6);
        for (off, r) in [
            (Vec3::new(0.0, 0.5, 0.0), 0.75),
            (Vec3::new(0.4, 0.0, 0.2), 0.55),
            (Vec3::new(-0.35, 0.1, -0.25), 0.5),
            (Vec3::new(0.0, -0.4, 0.3), 0.45),
        ] {
            k.ball(top + off, Vec3::new(r, r * 0.8, r), tb, "threads", 8);
        }
    }
    // A tiny head, low at the front, older than the trees.
    troll_head(k, head, 0.85, Vec3::new(0.0, -0.1, 1.0), hb, 0.8);
    for s in ["l", "r"] {
        for (limb, front) in [("arm", true), ("leg", false)] {
            let names = [limb.to_string(), format!("{limb}_1"), format!("{limb}_2")];
            let [b0, b1, b2] = names.clone().map(|b| k.ix(&format!("{b}_{s}")));
            let [p0, p1, p2] = names.map(|b| k.at(&format!("{b}_{s}")));
            k.seg(p0, p1, 0.85 * thick, 0.7 * thick, b0, "body", 10);
            k.seg(p1, p2, 0.65 * thick, 0.6 * thick, b1, "body", 10);
            k.egg(
                p2 + Vec3::new(0.0, 0.0, 0.2),
                Vec3::new(0.7, 0.25, 0.8) * thick,
                Vec3::X,
                Vec3::Y,
                0.0,
                b2,
                "skin",
                10,
            );
            let nails = if front { 4 } else { 3 };
            for t in 0..nails {
                let x = (t as f32 - (nails - 1) as f32 / 2.0) * 0.3;
                let toe = p2 + Vec3::new(x, -0.05, 0.85 * thick);
                k.cone(toe, toe + Vec3::new(x * 0.2, -0.05, 0.25), 0.1, b2, "claws");
            }
        }
    }
}
