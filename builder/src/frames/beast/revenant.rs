//! The undead that aren't a person's shape, on the new bodies (frames/revenant.rs): flesh is
//! the hide, bone the teeth's color, wood and cloth the mouth's, eyes glowing in dark sockets.

use std::f32::consts::PI;

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::frames::revenant::{Kind, REACHING, SMALL_ARMS};
use super::super::super::paint::Painter;
use super::super::super::toon::one;
use super::finish;
use super::shaug::{Kit, paint};

pub fn mesh(kind: Kind, build: f32, s: f64, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let mut k = Kit::new(bones);
    let thick = 0.85 + 0.3 * build;
    match kind {
        Kind::Bloater => bloater(&mut k, thick),
        Kind::Crawler => crawler(&mut k, thick),
        Kind::Ossuary => ossuary(&mut k, thick),
        Kind::Coffin => coffin(&mut k, thick),
    }
    let coats = paint(&k.b);
    finish(k.b, bones, s, painter, None, &coats)
}

/// A dead face on an egg round `c`, `r` across, facing `fwd`: sunken glowing eyes and a slack
/// dark mouth.
fn dead_head(k: &mut Kit, c: Vec3, r: f32, fwd: Vec3, bone: u16, part: &str) {
    let fwd = fwd.normalize();
    let side = Vec3::Y.cross(fwd).normalize();
    k.egg(
        c,
        Vec3::new(r * 0.82, r, r * 0.88),
        side,
        Vec3::Y,
        0.3,
        bone,
        part,
        12,
    );
    for s in [-1.0f32, 1.0] {
        let e = c + fwd * (r * 0.72) + side * (s * r * 0.33) + Vec3::Y * (r * 0.12);
        k.egg(
            e,
            Vec3::new(r * 0.22, r * 0.2, r * 0.14),
            side,
            Vec3::Y,
            0.0,
            bone,
            "dark",
            8,
        );
        k.b.glowing = true;
        k.ball(e + fwd * (r * 0.1), Vec3::splat(r * 0.07), bone, "eyes", 6);
        k.b.glowing = false;
    }
    k.egg(
        c + fwd * (r * 0.74) - Vec3::Y * (r * 0.42),
        Vec3::new(r * 0.22, r * 0.2, r * 0.12),
        side,
        Vec3::Y,
        0.0,
        bone,
        "dark",
        8,
    );
}

/// A skull round `c`, `r` across, facing `fwd`: a cranium, dark sockets with a pinpoint each,
/// a nose hole and a row of teeth.
fn skull(k: &mut Kit, c: Vec3, r: f32, fwd: Vec3, bone: u16) {
    let fwd = fwd.normalize();
    let side = Vec3::Y.cross(fwd).normalize_or(Vec3::X);
    let up = fwd.cross(side).normalize();
    k.egg(
        c,
        Vec3::new(r * 0.85, r * 0.9, r),
        side,
        up,
        0.2,
        bone,
        "teeth",
        10,
    );
    k.egg(
        c + fwd * (r * 0.35) - up * (r * 0.55),
        Vec3::new(r * 0.6, r * 0.35, r * 0.55),
        side,
        up,
        0.2,
        bone,
        "teeth",
        8,
    );
    for s in [-1.0f32, 1.0] {
        let e = c + fwd * (r * 0.75) + side * (s * r * 0.33) - up * (r * 0.05);
        k.egg(
            e,
            Vec3::new(r * 0.25, r * 0.27, r * 0.16),
            side,
            up,
            0.0,
            bone,
            "dark",
            8,
        );
        k.b.glowing = true;
        k.ball(e + fwd * (r * 0.08), Vec3::splat(r * 0.07), bone, "eyes", 6);
        k.b.glowing = false;
    }
    k.egg(
        c + fwd * (r * 0.88) - up * (r * 0.35),
        Vec3::new(r * 0.1, r * 0.14, r * 0.08),
        side,
        up,
        0.0,
        bone,
        "dark",
        6,
    );
    k.teeth(
        c + fwd * (r * 0.62) - up * (r * 0.72) - side * (r * 0.35),
        c + fwd * (r * 0.62) - up * (r * 0.72) + side * (r * 0.35),
        fwd,
        r * 0.2,
        -up,
        5,
        r * 0.18,
        bone,
    );
}

/// A bare bone arm from `a` through `b` to a hand at `c`, the hand's fingers spread along `out`.
#[allow(clippy::too_many_arguments)]
fn bone_arm(k: &mut Kit, a: Vec3, b: Vec3, c: Vec3, r: f32, bones: [u16; 3], out: Vec3) {
    k.seg(a, b, r, r * 0.85, bones[0], "teeth", 6);
    k.ball(b, Vec3::splat(r * 1.15), bones[1], "teeth", 6);
    k.seg(b, c, r * 0.8, r * 0.7, bones[1], "teeth", 6);
    let dir = (c - b).normalize_or(out);
    let flat = dir.cross(out).normalize_or(Vec3::X);
    for f in 0..4 {
        let x = (f as f32 - 1.5) / 1.5;
        let base = c + flat * (r * 1.3 * x);
        let way = (dir + flat * (0.35 * x)).normalize();
        k.seg(
            base,
            base + way * (r * 3.2),
            r * 0.38,
            r * 0.28,
            bones[2],
            "teeth",
            5,
        );
    }
    let tb = c - flat * (r * 1.4) - dir * (r * 0.8);
    k.seg(
        tb,
        tb - flat * (r * 1.5) + dir * (r * 1.4),
        r * 0.4,
        r * 0.3,
        bones[2],
        "teeth",
        5,
    );
}

/// A swollen belly on stubby legs: tight skin with veins and pustules, a sagging navel, tiny
/// arms, a small head sunk into its top.
fn bloater(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body") + Vec3::Y * 1.35 + Vec3::Z * 0.15;
    let belly = Vec3::new(1.45, 1.4, 1.35) * thick;
    k.egg(c, belly, Vec3::X, Vec3::Y, -0.15, bb, "body", 16);
    // A paler underside bulging forward, sagging low.
    k.egg(
        c + Vec3::new(0.0, -0.55, 0.42 * thick),
        Vec3::new(1.0, 0.82, 0.95) * thick,
        Vec3::X,
        Vec3::Y,
        -0.2,
        bb,
        "belly",
        14,
    );
    k.egg(
        c + Vec3::new(0.0, -0.35, 1.38 * thick),
        Vec3::new(0.12, 0.16, 0.06),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        6,
    );
    // Pustules and dark veins over the skin.
    for i in 0..14 {
        let a = i as f32 * 2.399;
        let y = 0.85 - 1.5 * ((i * 5) % 14) as f32 / 13.0;
        let rr = (1.0 - y * y).max(0.0).sqrt();
        let out = Vec3::new(a.cos() * rr, y, a.sin().abs() * rr * 0.9 + 0.1 * (1.0 - rr)).normalize();
        let at = c + out * belly * 0.97;
        let r = 0.08 + 0.07 * ((i * 3) % 4) as f32 / 3.0;
        k.ball(at, Vec3::splat(r), bb, if i % 3 == 0 { "rim" } else { "skin" }, 6);
    }
    for i in 0..6 {
        let a = -0.9 + 0.36 * i as f32;
        let pts: Vec<Vec3> = (0..5)
            .map(|j| {
                let y = 0.6 - 0.32 * j as f32;
                let aa = a + 0.12 * (j as f32 * 1.7 + i as f32).sin();
                let rr = (1.0 - y * y).max(0.0).sqrt();
                c + Vec3::new(aa.sin() * rr, y, aa.cos() * rr) * belly * 1.0
            })
            .collect();
        for w in pts.windows(2) {
            k.seg(w[0], w[1], 0.022, 0.018, bb, "rim", 4);
        }
    }
    // The head, small and sunk into the top, tilted to one side.
    let (h, hb) = (k.at("head"), k.ix("head"));
    dead_head(k, h, 0.48, Vec3::new(0.15, -0.1, 1.0), hb, "skin");
    // Thin arms, too small for it.
    for s in ["l", "r"] {
        let (a, ab) = (k.at(&format!("arm_{s}")), k.ix(&format!("arm_{s}")));
        let (e, eb) = (k.at(&format!("arm_1_{s}")), k.ix(&format!("arm_1_{s}")));
        k.seg(a, e, 0.14, 0.11, ab, "skin", 6);
        let sx = a.x.signum();
        k.mitt(
            e,
            Vec3::new(sx * 0.2, -0.5, 0.8),
            Vec3::new(0.0, -1.0, 0.2),
            0.16,
            eb,
            "skin",
        );
        // Stubby legs bowed by the weight, the feet splayed.
        let (l, lb) = (k.at(&format!("leg_{s}")), k.ix(&format!("leg_{s}")));
        let f = k.at(&format!("leg_1_{s}"));
        k.seg(
            l + Vec3::Y * 0.3,
            f + Vec3::Y * 0.2,
            0.36 * thick,
            0.28 * thick,
            lb,
            "skin",
            8,
        );
        k.egg(
            f + Vec3::new(sx * 0.08, 0.0, 0.22),
            Vec3::new(0.3, 0.14, 0.45),
            Vec3::X,
            Vec3::Y,
            0.0,
            lb,
            "skin",
            8,
        );
    }
}

/// A torso dragging itself on its arms: hunched shoulders, a head hung low and looking up, its
/// shirt trailing behind in rags where its legs should be.
fn crawler(k: &mut Kit, thick: f32) {
    let (bb, cb) = (k.ix("body"), k.ix("chest"));
    let (b, c) = (k.at("body"), k.at("chest"));
    // The ribs and back, under a torn shirt.
    k.egg(
        c - Vec3::Z * 0.05,
        Vec3::new(0.78, 0.5, 0.7) * thick,
        Vec3::X,
        (c - b).normalize(),
        0.1,
        cb,
        "threads",
        12,
    );
    k.egg(
        b + (c - b) * 0.35,
        Vec3::new(0.62, 0.42, 0.62) * thick,
        Vec3::X,
        (c - b).normalize(),
        0.0,
        bb,
        "threads",
        12,
    );
    // The rags: tattered strips trailing from the waist on their own bones.
    let rb = [k.ix("rag"), k.ix("rag_1")];
    let (r0, r1) = (k.at("rag"), k.at("rag_1"));
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 0.22;
        let len = 0.9 + 0.35 * ((i * 3) % 4) as f32 / 3.0;
        let a = b + Vec3::new(x, -0.05, -0.2);
        let m = r0 + Vec3::new(x * 1.1, 0.0, 0.0);
        let z = m + (r1 - r0).normalize() * (len * 0.6) + Vec3::new(x * 0.3, 0.0, 0.0);
        k.seg(a, m, 0.15, 0.12, rb[0], "threads", 4);
        k.seg(m, z, 0.12, 0.03, rb[1], "threads", 4);
    }
    // Its spine's end showing under the rags.
    for i in 0..3 {
        let at = b + Vec3::new(0.0, -0.15 - 0.08 * i as f32, -0.35 - 0.25 * i as f32);
        k.ball(at, Vec3::splat(0.1 - 0.02 * i as f32), bb, "teeth", 6);
    }
    let (h, hb) = (k.at("head"), k.ix("head"));
    dead_head(k, h, 0.45, Vec3::new(0.0, 0.25, 1.0), hb, "body");
    k.egg(
        h + Vec3::new(0.0, 0.25, -0.1),
        Vec3::new(0.42, 0.25, 0.42),
        Vec3::X,
        Vec3::Y,
        0.0,
        hb,
        "rim",
        10,
    );
    // Arms long and sinewy, reaching ahead.
    for s in ["l", "r"] {
        let n = |p: &str| format!("{p}_{s}");
        let (a, e, w) = (k.at(&n("arm")), k.at(&n("arm_1")), k.at(&n("arm_2")));
        let (ab, eb, wb) = (k.ix(&n("arm")), k.ix(&n("arm_1")), k.ix(&n("arm_2")));
        k.ball(a, Vec3::splat(0.22 * thick), ab, "threads", 8);
        k.seg(a, e, 0.17 * thick, 0.14, ab, "body", 7);
        k.ball(e, Vec3::splat(0.13), eb, "body", 6);
        k.seg(e, w, 0.13, 0.11, eb, "body", 7);
        let sx = a.x.signum();
        k.mitt(
            w + Vec3::Y * 0.08,
            Vec3::new(sx * 0.15, 0.0, 1.0),
            -Vec3::Y,
            0.22,
            wb,
            "body",
        );
    }
}

/// A hulk of fused skeletons: a mound of bone with skulls set in it facing every way, ribs
/// arching over it, small arms all over it grasping, two great arms and two bundled legs.
fn ossuary(k: &mut Kit, thick: f32) {
    let (bb, cb) = (k.ix("body"), k.ix("chest"));
    let (b, c) = (k.at("body"), k.at("chest"));
    k.egg(
        b + Vec3::Y * 0.7,
        Vec3::new(1.35, 1.1, 1.05) * thick,
        Vec3::X,
        Vec3::Y,
        0.2,
        bb,
        "teeth",
        12,
    );
    k.egg(
        c,
        Vec3::new(1.5, 1.25, 1.15) * thick,
        Vec3::X,
        Vec3::Y,
        0.3,
        cb,
        "teeth",
        14,
    );
    // Dark hollows between the bones.
    for i in 0..10 {
        let a = i as f32 * 2.399;
        let y = 0.8 - 1.6 * ((i * 7) % 10) as f32 / 9.0;
        let rr = (1.0 - y * y).max(0.0).sqrt();
        let out = Vec3::new(a.cos() * rr, y, a.sin() * rr);
        k.ball(
            c + out * Vec3::new(1.45, 1.2, 1.1) * thick,
            Vec3::new(0.22, 0.16, 0.12),
            cb,
            "dark",
            6,
        );
    }
    // Ribs arching over the mass, front and back.
    for i in 0..6 {
        let z = if i < 3 { 1.0 } else { -1.0 };
        let y = c.y + 0.55 - 0.42 * (i % 3) as f32;
        let pts: Vec<Vec3> = (0..7)
            .map(|j| {
                let a = PI * (0.1 + 0.8 * j as f32 / 6.0);
                Vec3::new(
                    -a.cos() * 1.45 * thick,
                    y - 0.25 * a.sin(),
                    z * (a.sin() * 1.12 * thick + 0.05),
                )
            })
            .collect();
        for w in pts.windows(2) {
            k.seg(w[0], w[1], 0.07, 0.07, cb, "teeth", 5);
        }
    }
    // Skulls in the mass, each facing its own way, one on top as its head.
    let skulls = [
        (Vec3::new(0.0, 1.1, 0.75), Vec3::new(0.0, 0.2, 1.0), 0.48),
        (Vec3::new(-0.85, 0.5, 0.8), Vec3::new(-0.5, -0.2, 1.0), 0.36),
        (Vec3::new(0.95, 0.15, 0.75), Vec3::new(0.7, 0.4, 0.8), 0.34),
        (Vec3::new(0.2, -0.45, 1.0), Vec3::new(0.2, -0.6, 1.0), 0.32),
        (Vec3::new(-1.1, -0.2, -0.3), Vec3::new(-1.0, 0.1, -0.4), 0.34),
        (Vec3::new(0.6, 0.7, -0.85), Vec3::new(0.3, 0.3, -1.0), 0.36),
        (Vec3::new(0.0, 1.55, 0.1), Vec3::new(0.0, 0.25, 1.0), 0.5),
    ];
    for (at, way, r) in skulls {
        skull(k, c + at * thick, r, way, cb);
    }
    // The great arms.
    for s in ["l", "r"] {
        let n = |p: &str| format!("{p}_{s}");
        let (a, e, w) = (k.at(&n("arm")), k.at(&n("arm_1")), k.at(&n("arm_2")));
        let (ab, eb, wb) = (k.ix(&n("arm")), k.ix(&n("arm_1")), k.ix(&n("arm_2")));
        let sx = a.x.signum();
        // Two bones bundled side by side in each segment.
        for o in [-0.09f32, 0.09] {
            let off = Vec3::Z * o;
            k.seg(a + off, e + off, 0.15 * thick, 0.12, ab, "teeth", 6);
            k.seg(e + off, w + off, 0.12, 0.1, eb, "teeth", 6);
        }
        k.ball(a, Vec3::splat(0.3 * thick), ab, "teeth", 8);
        k.ball(e, Vec3::splat(0.2), eb, "teeth", 8);
        bone_arm(
            k,
            e,
            w,
            w + (w - e).normalize() * 0.12,
            0.11,
            [eb, wb, wb],
            Vec3::new(sx, 0.0, 0.3),
        );
        // Small arms, each a skeleton's arm, grasping.
        for i in 0..SMALL_ARMS {
            let a0 = k.at(&format!("small_{i}_{s}"));
            let a1 = k.at(&format!("small_{i}_1_{s}"));
            let (b0, b1) = (k.ix(&format!("small_{i}_{s}")), k.ix(&format!("small_{i}_1_{s}")));
            let tip = a1 + (a1 - a0).normalize() * 0.55;
            bone_arm(k, a0, a1, tip, 0.055, [b0, b1, b1], Vec3::Y);
        }
        // A leg of bones bundled together, a foot of bone.
        let (l, kn, f) = (k.at(&n("leg")), k.at(&n("leg_1")), k.at(&n("leg_2")));
        let (lb, kb, fb) = (k.ix(&n("leg")), k.ix(&n("leg_1")), k.ix(&n("leg_2")));
        for (o, r) in [
            (Vec3::new(0.12, 0.0, 0.0), 0.15),
            (Vec3::new(-0.1, 0.0, 0.08), 0.13),
            (Vec3::new(0.0, 0.0, -0.12), 0.12),
        ] {
            k.seg(l + o, kn + o, r * thick, r * 0.85, lb, "teeth", 6);
            k.seg(kn + o, f + o * 0.6, r * 0.9, r * 0.75, kb, "teeth", 6);
        }
        k.ball(kn, Vec3::splat(0.25), kb, "teeth", 8);
        for t in 0..3 {
            let o = (t as f32 - 1.0) * 0.18;
            k.seg(
                f + Vec3::new(o, 0.05, -0.2),
                f + Vec3::new(o * 1.5, 0.05, 0.65),
                0.08,
                0.06,
                fb,
                "teeth",
                5,
            );
        }
    }
}

/// A box prism: an outline of (along, half-width) pairs along +z, from `y0` to `y1` above `c`,
/// each face wound to face out from its middle.
fn prism(k: &mut Kit, c: Vec3, outline: &[(f32, f32)], y0: f32, y1: f32, bone: u16, part: &str) {
    let skin = one(bone);
    k.b.part = super::area(part);
    let at = |i: usize, s: f32, y: f32| {
        let (z, w) = outline[i];
        c + Vec3::new(s * w, y, z)
    };
    let n = outline.len();
    let mid_z = outline.iter().map(|o| o.0).sum::<f32>() / n as f32;
    let middle = c + Vec3::new(0.0, (y0 + y1) / 2.0, mid_z);
    let quad = |k: &mut Kit, a: Vec3, b: Vec3, cc: Vec3, d: Vec3| {
        let col = [0.5; 3];
        let normal = (b - a).cross(cc - a);
        let centre = (a + b + cc + d) / 4.0;
        if normal.dot(centre - middle) >= 0.0 {
            k.b.tri([a, b, cc], col, [skin; 3]);
            k.b.tri([a, cc, d], col, [skin; 3]);
        } else {
            k.b.tri([a, cc, b], col, [skin; 3]);
            k.b.tri([a, d, cc], col, [skin; 3]);
        }
    };
    for i in 0..n - 1 {
        for s in [-1.0f32, 1.0] {
            quad(k, at(i, s, y0), at(i + 1, s, y0), at(i + 1, s, y1), at(i, s, y1));
        }
        quad(
            k,
            at(i, -1.0, y1),
            at(i, 1.0, y1),
            at(i + 1, 1.0, y1),
            at(i + 1, -1.0, y1),
        );
        quad(
            k,
            at(i, -1.0, y0),
            at(i, 1.0, y0),
            at(i + 1, 1.0, y0),
            at(i + 1, -1.0, y0),
        );
    }
    for i in [0, n - 1] {
        quad(
            k,
            at(i, -1.0, y0),
            at(i, 1.0, y0),
            at(i, 1.0, y1),
            at(i, -1.0, y1),
        );
    }
}

/// A coffin on four bone legs, its lid ajar at the head with eyes in the dark under it, arms of
/// bone reaching up through the gap and the cracked boards.
fn coffin(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let b = k.at("body");
    // The classic shape: narrow at the foot, widest at the shoulders, narrower at the head.
    let outline = [(-2.8, 0.5), (1.4, 0.92), (2.8, 0.6)].map(|(z, w)| (z, w * thick));
    prism(k, b, &outline, -0.15, 0.5, bb, "threads");
    // Iron bands round it.
    for z in [-1.6f32, 0.2, 2.0] {
        let w = if z < 1.4 {
            0.5 + (0.92 - 0.5) * (z + 2.8) / 4.2
        } else {
            0.92 - (0.92 - 0.6) * (z - 1.4) / 1.4
        };
        prism(
            k,
            b,
            &[(z - 0.08, w * thick + 0.03), (z + 0.08, w * thick + 0.03)],
            -0.18,
            0.53,
            bb,
            "rim",
        );
    }
    // The dark inside, seen through the gap under the lid.
    let inside = outline.map(|(z, w)| (z * 0.97, w * 0.88));
    prism(k, b + Vec3::Y * 0.51, &inside, 0.0, 0.02, bb, "dark");
    // The lid, hinged at the foot and lifted at the head.
    let lb = k.ix("lid");
    let l = k.at("lid");
    let lid = outline.map(|(z, w)| (z - l.z + b.z, w * 1.04));
    prism(k, l, &lid, -0.02, 0.14, lb, "threads");
    prism(
        k,
        l + Vec3::new(0.0, 0.15, 0.0),
        &[(4.0, 0.12), (4.9, 0.12)],
        0.0,
        0.04,
        lb,
        "rim",
    );
    prism(
        k,
        l + Vec3::new(0.0, 0.15, 0.0),
        &[(4.4, 0.45), (4.55, 0.45)],
        0.0,
        0.04,
        lb,
        "rim",
    );
    // Eyes in the dark at the head end.
    for s in [-1.0f32, 1.0] {
        k.b.glowing = true;
        k.ball(
            b + Vec3::new(s * 0.2, 0.42, 2.3),
            Vec3::new(0.08, 0.05, 0.04),
            bb,
            "eyes",
            6,
        );
        k.b.glowing = false;
    }
    // Arms reaching up through it.
    for i in 0..REACHING.len() {
        let n = |j: usize| {
            if j == 0 {
                format!("reach_{i}")
            } else {
                format!("reach_{i}_{j}")
            }
        };
        let (a, e, w) = (k.at(&n(0)), k.at(&n(1)), k.at(&n(2)));
        let bones = [k.ix(&n(0)), k.ix(&n(1)), k.ix(&n(2))];
        bone_arm(k, a, e, w, 0.1, bones, Vec3::new(a.x.signum(), 0.0, 0.3));
    }
    // Four legs of bone, bent like a spider's.
    for s in ["l", "r"] {
        for leg in ["fore", "hind"] {
            let n = |p: &str| format!("{p}_{s}");
            let (a, kn, f) = (
                k.at(&n(leg)),
                k.at(&n(&format!("{leg}_1"))),
                k.at(&n(&format!("{leg}_2"))),
            );
            let (ab, kb, fb) = (
                k.ix(&n(leg)),
                k.ix(&n(&format!("{leg}_1"))),
                k.ix(&n(&format!("{leg}_2"))),
            );
            k.ball(a, Vec3::splat(0.16), ab, "teeth", 6);
            k.seg(a, kn, 0.11, 0.09, ab, "teeth", 6);
            k.ball(kn, Vec3::splat(0.14), kb, "teeth", 6);
            k.seg(kn, f, 0.09, 0.07, kb, "teeth", 6);
            let way = Vec3::new(f.x.signum() * 0.5, 0.0, f.z.signum()).normalize();
            for t in 0..3 {
                let a2 = (t as f32 - 1.0) * 0.45;
                let d = Vec3::new(
                    way.x * a2.cos() - way.z * a2.sin(),
                    0.0,
                    way.x * a2.sin() + way.z * a2.cos(),
                );
                k.seg(f, f + d * 0.35 + Vec3::Y * 0.02, 0.05, 0.035, fb, "teeth", 5);
            }
        }
    }
}
