//! Shaugs on the new bodies, each kind of its own shape (frames/shaug.rs). Built of
//! plain lofted parts, faceted, with eyes and teeth that read from afar. Each part rides one
//! bone, its parent joint's, so a limb turns about its own root.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::frames::shaug::{ARMS, FACES, HEADS, Kind, NECK, RIBS, TONGUE, WHEEL_R};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, one, two};
use super::eyeshaug::eyeball;
use super::{Coat, area, finish, v};

/// A mesh being built on a skeleton's bones, by name.
pub(super) struct Kit<'a> {
    pub(super) b: Build,
    bones: &'a [Bone],
    index: HashMap<&'a str, u16>,
}

pub(super) fn side_of(d: Vec3) -> Vec3 {
    if d.normalize_or(Vec3::Y).x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    }
}

impl<'a> Kit<'a> {
    pub(super) fn new(bones: &'a [Bone]) -> Self {
        let index = bones
            .iter()
            .enumerate()
            .map(|(i, b)| (b.name.as_str(), i as u16))
            .collect();
        Self {
            b: Build::default(),
            bones,
            index,
        }
    }

    pub(super) fn ix(&self, n: &str) -> u16 {
        *self.index.get(n).unwrap_or_else(|| panic!("a bone {n}"))
    }

    pub(super) fn at(&self, n: &str) -> Vec3 {
        v(self.bones[self.ix(n) as usize].at)
    }

    /// A tapering tube from `a` to `z`, `r0` to `r1` round, on `bone`, with a ball at `a`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn seg(&mut self, a: Vec3, z: Vec3, r0: f32, r1: f32, bone: u16, part: &str, sides: usize) {
        self.b.part = area(part);
        self.b.tube(
            a,
            z,
            side_of(z - a),
            sides,
            &[0.0, 0.5, 1.0],
            move |f| {
                let r = r0 + (r1 - r0) * f;
                (r, r)
            },
            |_| [0.5; 3],
            move |_| one(bone),
            false,
        );
        self.b.ball(a, Vec3::splat(r0), 0.0, [0.5; 3], bone, sides);
    }

    /// A flattened tube from `a` to `z`, `w` wide along `flat` and `d` deep, tapering by `taper`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strap(
        &mut self,
        a: Vec3,
        z: Vec3,
        flat: Vec3,
        w: (f32, f32),
        d: (f32, f32),
        bone: u16,
        part: &str,
    ) {
        self.b.part = area(part);
        self.b.tube(
            a,
            z,
            flat,
            8,
            &[0.0, 1.0],
            move |f| (w.0 + (w.1 - w.0) * f, d.0 + (d.1 - d.0) * f),
            |_| [0.5; 3],
            move |_| one(bone),
            false,
        );
        self.b.egg(
            a,
            Vec3::new(w.0, d.0, w.0),
            flat,
            (z - a).normalize().cross(flat).normalize(),
            0.0,
            [0.5; 3],
            bone,
            8,
        );
    }

    /// The limb from bone `a` to bone `z`, on `a`.
    pub(super) fn limb(&mut self, a: &str, z: &str, r0: f32, r1: f32, part: &str) {
        let (pa, pz, bone) = (self.at(a), self.at(z), self.ix(a));
        self.seg(pa, pz, r0, r1, bone, part, 7);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn egg(
        &mut self,
        c: Vec3,
        r: Vec3,
        x: Vec3,
        up: Vec3,
        taper: f32,
        bone: u16,
        part: &str,
        sides: usize,
    ) {
        self.b.part = area(part);
        self.b
            .egg(c, r, x.normalize(), up.normalize(), taper, [0.5; 3], bone, sides);
    }

    pub(super) fn ball(&mut self, c: Vec3, r: Vec3, bone: u16, part: &str, sides: usize) {
        self.b.part = area(part);
        self.b.ball(c, r, 0.0, [0.5; 3], bone, sides);
    }

    /// A cone from `base` to `tip`, `r` round at its base.
    pub(super) fn cone(&mut self, base: Vec3, tip: Vec3, r: f32, bone: u16, part: &str) {
        self.b.part = area(part);
        self.b.tube(
            base,
            tip,
            side_of(tip - base),
            6,
            &[0.0, 1.0],
            move |f| (r * (1.0 - f) + 0.004, r * (1.0 - f) + 0.004),
            |_| [0.5; 3],
            move |_| one(bone),
            true,
        );
    }

    /// A staring eye of whites, iris and pupil at `c`, looking along `d`, `r` round.
    pub(super) fn stare(&mut self, c: Vec3, d: Vec3, r: f32, bone: u16) {
        let d = d.normalize();
        eyeball(&mut self.b, c - d * (r * 0.3), 0.0, d, d, r, bone);
    }

    /// A demon's eye: a dark socket with a glowing slit, facing `d`, `w` wide.
    pub(super) fn slit(&mut self, c: Vec3, d: Vec3, w: f32, tilt: f32, bone: u16) {
        let d = d.normalize();
        let flat = Vec3::Y.cross(d).normalize_or(Vec3::X);
        let up = d.cross(flat).normalize();
        let (ex, ey) = (
            flat * tilt.cos() + up * tilt.sin(),
            up * tilt.cos() - flat * tilt.sin(),
        );
        self.egg(c, Vec3::new(w, w * 0.55, w * 0.4), ex, ey, 0.0, bone, "dark", 10);
        self.b.glowing = true;
        self.egg(
            c + d * (w * 0.2),
            Vec3::new(w * 0.78, w * 0.2, w * 0.3),
            ex,
            ey,
            0.0,
            bone,
            "eyes",
            10,
        );
        self.b.glowing = false;
    }

    /// A row of `n` blunt teeth along a curve from `a` to `z` bowing out by `bow` along `out`,
    /// each pointing along `point`, `h` long.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn teeth(
        &mut self,
        a: Vec3,
        z: Vec3,
        out: Vec3,
        bow: f32,
        point: Vec3,
        n: usize,
        h: f32,
        bone: u16,
    ) {
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            let c = a + (z - a) * f + out * (bow * (PI * f).sin());
            let w = (z - a).length() / n as f32 * 0.46;
            let across = (z - a).normalize();
            self.egg(
                c + point * (h * 0.4),
                Vec3::new(w, h * 0.55, w * 0.7),
                across,
                point,
                0.25,
                bone,
                "teeth",
                6,
            );
        }
    }

    /// A demon's head: an egg round `c`, `r` across, facing `fwd`, with a heavy brow, slit eyes,
    /// a wide dark mouth and small horns.
    pub(super) fn head(&mut self, c: Vec3, r: f32, fwd: Vec3, bone: u16, horns: bool) {
        let fwd = fwd.normalize();
        let side = Vec3::Y.cross(fwd).normalize();
        self.egg(
            c,
            Vec3::new(r * 0.85, r, r * 0.9),
            side,
            Vec3::Y,
            0.25,
            bone,
            "body",
            12,
        );
        self.egg(
            c + fwd * (r * 0.62) + Vec3::Y * (r * 0.3),
            Vec3::new(r * 0.75, r * 0.22, r * 0.3),
            side,
            Vec3::Y,
            0.0,
            bone,
            "skin",
            8,
        );
        for s in [-1.0, 1.0] {
            let e = c + fwd * (r * 0.78) + side * (s * r * 0.36) + Vec3::Y * (r * 0.08);
            self.slit(e, fwd + side * (s * 0.25), r * 0.24, -s * 0.35, bone);
            if horns {
                let base = c + Vec3::Y * (r * 0.75) + side * (s * r * 0.45);
                self.cone(
                    base,
                    base + Vec3::Y * (r * 0.55) + side * (s * r * 0.3) - fwd * (r * 0.3),
                    r * 0.14,
                    bone,
                    "claws",
                );
            }
        }
        let m = c + fwd * (r * 0.75) - Vec3::Y * (r * 0.42);
        self.egg(
            m,
            Vec3::new(r * 0.45, r * 0.1, r * 0.2),
            side,
            Vec3::Y,
            0.0,
            bone,
            "dark",
            8,
        );
    }

    /// A hand at `c`, palm along `down`, fingers along `fwd`, `r` big.
    pub(super) fn mitt(&mut self, c: Vec3, fwd: Vec3, down: Vec3, r: f32, bone: u16, part: &str) {
        let (fwd, down) = (fwd.normalize(), down.normalize());
        let side = fwd.cross(down).normalize();
        self.egg(
            c,
            Vec3::new(r * 0.8, r * 0.35, r),
            side,
            -down,
            0.0,
            bone,
            part,
            8,
        );
        for k in 0..4 {
            let x = (k as f32 - 1.5) * r * 0.42;
            let base = c + fwd * (r * 0.8) + side * x;
            let len = r * (0.9 - 0.12 * (k as f32 - 1.5).abs());
            self.seg(
                base,
                base + fwd * (len * 0.6) + down * (len * 0.6),
                r * 0.16,
                r * 0.12,
                bone,
                part,
                5,
            );
        }
        let tb = c + side * (r * 0.75) - fwd * (r * 0.1);
        self.seg(
            tb,
            tb + side * (r * 0.4) + fwd * (r * 0.4) + down * (r * 0.3),
            r * 0.17,
            r * 0.13,
            bone,
            part,
            5,
        );
    }
}

pub fn mesh(kind: Kind, build: f32, s: f64, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let mut k = Kit::new(bones);
    let thick = 0.85 + 0.3 * build;
    match kind {
        Kind::Hand => hand(&mut k, thick),
        Kind::Tongues => tongues(&mut k, thick),
        Kind::Mouth => mouth(&mut k, thick),
        Kind::Ribcage => ribcage(&mut k, thick),
        Kind::Faces => faces(&mut k, thick),
        Kind::Inverted => inverted(&mut k, thick),
        Kind::Neck => neck(&mut k, thick),
        Kind::Wheel => wheel(&mut k, thick),
        Kind::Heads => heads(&mut k, thick),
        Kind::Puppet => puppet(&mut k, thick),
        Kind::Ears => ears(&mut k, thick),
        Kind::Twins => twins(&mut k, thick),
    }
    let coats = paint(&k.b);
    finish(k.b, bones, s, painter, None, &coats)
}

/// A finger of three bones `name`, `name_1`, `name_2`, ending in a nail.
fn finger(k: &mut Kit, name: &str, r: f32) {
    let (a, m, t) = (name.to_string(), format!("{name}_1"), format!("{name}_2"));
    k.limb(&a, &m, r, r * 0.92, "skin");
    k.limb(&m, &t, r * 0.92, r * 0.78, "skin");
    let pm0 = k.at(&m);
    k.ball(pm0, Vec3::splat(r * 1.12), k.ix(&m), "skin", 7);
    let (pt, pm, bt) = (k.at(&t), k.at(&m), k.ix(&m));
    let d = (pt - pm).normalize();
    k.ball(pt, Vec3::splat(r * 0.8), bt, "skin", 7);
    k.egg(
        pt + d * (r * 0.25) + Vec3::Z * (r * 0.55),
        Vec3::new(r * 0.6, r * 0.6, r * 0.2),
        Vec3::X,
        d,
        0.0,
        bt,
        "claws",
        6,
    );
}

fn hand(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // The back of the hand, and the wrist trailing back to a cuff.
    k.egg(
        c + Vec3::new(-0.15, 0.0, 0.05),
        Vec3::new(0.95, 0.28 * thick, 0.8),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        14,
    );
    // The heel of the hand, and a short wrist ending in a stump, a dark band round it.
    k.egg(
        c + Vec3::new(-0.15, -0.02, -0.55),
        Vec3::new(0.7, 0.3 * thick, 0.45),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        12,
    );
    let wrist = c + Vec3::new(-0.15, 0.12, -1.05);
    k.seg(
        c + Vec3::new(-0.15, 0.02, -0.6),
        wrist,
        0.4 * thick,
        0.34 * thick,
        bb,
        "body",
        10,
    );
    k.egg(
        wrist,
        Vec3::new(0.36, 0.08, 0.36) * thick,
        Vec3::X,
        (wrist - c).normalize(),
        0.0,
        bb,
        "dark",
        10,
    );
    k.egg(
        wrist + (wrist - c).normalize() * 0.06,
        Vec3::new(0.3, 0.12, 0.3) * thick,
        Vec3::X,
        (wrist - c).normalize(),
        0.0,
        bb,
        "skin",
        10,
    );
    // Knuckles in a row.
    for x in [0.2, -0.2, -0.55, -0.85] {
        k.ball(
            c + Vec3::new(x, 0.1, 0.62),
            Vec3::new(0.2, 0.16, 0.18) * thick,
            bb,
            "skin",
            7,
        );
    }
    // Tendons standing out on its back.
    for x in [0.2, -0.2, -0.55] {
        k.seg(
            c + Vec3::new(x * 0.5 - 0.1, 0.24, -0.5),
            c + Vec3::new(x, 0.22, 0.55),
            0.04,
            0.05,
            bb,
            "skin",
            5,
        );
    }
    // The eye, set in the back of the hand, half lidded.
    let e = c + Vec3::new(-0.15, 0.24, 0.0);
    k.stare(e, Vec3::new(0.0, 1.0, 0.55), 0.3, bb);
    k.egg(
        e + Vec3::new(0.0, 0.1, -0.04),
        Vec3::new(0.38, 0.17, 0.35),
        Vec3::X,
        Vec3::new(0.0, 1.0, -0.6),
        0.0,
        bb,
        "skin",
        10,
    );
    // The two it walks on, and the two curled under.
    finger(k, "index", 0.18 * thick);
    finger(k, "middle", 0.19 * thick);
    for (name, r, n) in [("ring", 0.17, 3), ("pinky", 0.14, 3)] {
        let p = k.at(name);
        let b = k.ix(name);
        let pts = [
            p,
            p + Vec3::new(0.0, -0.3, 0.3),
            p + Vec3::new(0.0, -0.55, 0.05),
            p + Vec3::new(0.0, -0.42, -0.22),
        ];
        for i in 0..n {
            k.seg(pts[i], pts[i + 1], r * thick, r * thick * 0.9, b, "skin", 6);
        }
        k.ball(pts[n], Vec3::splat(r * thick * 0.9), b, "skin", 6);
    }
    k.limb("thumb", "thumb_1", 0.22 * thick, 0.2 * thick, "skin");
    k.limb("thumb_1", "thumb_2", 0.2 * thick, 0.16 * thick, "skin");
    let t = k.at("thumb_2");
    k.ball(t, Vec3::splat(0.16 * thick), k.ix("thumb_1"), "claws", 6);
}

fn tongues(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body") + Vec3::new(0.0, 0.95, 0.0);
    // A squat, headless body.
    k.egg(
        c,
        Vec3::new(1.0, 1.05, 0.8) * Vec3::new(thick, 1.0, thick),
        Vec3::X,
        Vec3::Y,
        -0.15,
        bb,
        "body",
        16,
    );
    k.egg(
        c + Vec3::new(0.0, 0.75, 0.0),
        Vec3::new(0.85, 0.35, 0.65),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "skin",
        12,
    );
    // The mouth across its chest: lips, dark inside and teeth.
    let jaw = k.ix("jaw");
    let m = c + Vec3::new(0.0, -0.12, 0.72 * thick);
    k.egg(
        m,
        Vec3::new(0.62, 0.32, 0.18),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        12,
    );
    k.egg(
        m + Vec3::new(0.0, 0.2, 0.06),
        Vec3::new(0.7, 0.13, 0.17),
        Vec3::X,
        Vec3::new(0.0, 1.0, 0.4),
        0.0,
        bb,
        "threads",
        12,
    );
    k.egg(
        m + Vec3::new(0.0, -0.22, 0.06),
        Vec3::new(0.66, 0.14, 0.17),
        Vec3::X,
        Vec3::new(0.0, 1.0, -0.4),
        0.0,
        jaw,
        "threads",
        12,
    );
    k.teeth(
        m + Vec3::new(-0.5, 0.1, 0.1),
        m + Vec3::new(0.5, 0.1, 0.1),
        Vec3::Z,
        0.06,
        -Vec3::Y,
        8,
        0.14,
        bb,
    );
    k.teeth(
        m + Vec3::new(-0.45, -0.12, 0.1),
        m + Vec3::new(0.45, -0.12, 0.1),
        Vec3::Z,
        0.06,
        Vec3::Y,
        7,
        0.12,
        jaw,
    );
    // Two small eyes, too high and too far apart.
    for x in [-0.55, 0.55] {
        k.stare(
            c + Vec3::new(x, 0.55, 0.62 * thick),
            Vec3::new(x * 0.6, 0.15, 1.0),
            0.12,
            bb,
        );
    }
    // Stubby legs.
    for s in ["l", "r"] {
        k.limb(
            &format!("leg_{s}"),
            &format!("leg_1_{s}"),
            0.26 * thick,
            0.22 * thick,
            "skin",
        );
        k.limb(
            &format!("leg_1_{s}"),
            &format!("leg_2_{s}"),
            0.22 * thick,
            0.2 * thick,
            "skin",
        );
        let f = k.at(&format!("leg_2_{s}"));
        let b = k.ix(&format!("leg_1_{s}"));
        k.egg(
            f + Vec3::new(0.0, -0.02, 0.12),
            Vec3::new(0.22, 0.1, 0.32),
            Vec3::X,
            Vec3::Y,
            0.0,
            b,
            "skin",
            8,
        );
    }
    // The tongues, flat and tapering, from lipped sockets at the shoulders.
    for s in ["l", "r"] {
        let sx = if s == "l" { 1.0 } else { -1.0 };
        let root = k.at(&format!("tongue_0_{s}"));
        k.egg(
            root,
            Vec3::new(0.3, 0.3, 0.22),
            Vec3::new(sx, 0.4, 0.0),
            Vec3::new(-0.4 * sx, 1.0, 0.0),
            0.0,
            bb,
            "threads",
            10,
        );
        k.ball(
            root + Vec3::new(sx * 0.05, 0.0, 0.0),
            Vec3::new(0.2, 0.2, 0.15),
            bb,
            "dark",
            8,
        );
        for i in 0..TONGUE {
            let a = k.at(&format!("tongue_{i}_{s}"));
            let b = k.ix(&format!("tongue_{i}_{s}"));
            let z = if i + 1 < TONGUE {
                k.at(&format!("tongue_{}_{s}", i + 1))
            } else {
                a + (a - k.at(&format!("tongue_{}_{s}", i - 1))).normalize() * 0.45
            };
            let f0 = i as f32 / TONGUE as f32;
            let f1 = (i + 1) as f32 / TONGUE as f32;
            let w = |f: f32| 0.36 - 0.2 * f;
            k.strap(a, z, Vec3::Z, (w(f0), w(f1)), (0.13, 0.1), b, "threads");
            if i + 1 == TONGUE {
                k.egg(
                    z,
                    Vec3::new(w(1.0), 0.06, w(1.0)),
                    Vec3::Z,
                    (z - a).normalize(),
                    0.0,
                    b,
                    "threads",
                    8,
                );
            }
        }
    }
}

fn mouth(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let jaw = k.ix("jaw");
    let c = k.at("body") + Vec3::new(0.0, 0.4, 0.3);
    // A fleshy back behind the lips.
    k.egg(
        c + Vec3::new(0.0, 0.0, -0.45),
        Vec3::new(0.95 * thick, 0.62, 0.55),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        14,
    );
    // The dark inside.
    k.egg(
        c + Vec3::new(0.0, -0.05, 0.05),
        Vec3::new(0.85, 0.42, 0.45),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        14,
    );
    // Great lips: the top with a dip in its middle, the lower full.
    for x in [-0.42, 0.42] {
        k.egg(
            c + Vec3::new(x, 0.32, 0.18),
            Vec3::new(0.62, 0.24, 0.42),
            Vec3::new(1.0, -x * 0.4, 0.0),
            Vec3::new(x * 0.4, 1.0, 0.0),
            0.0,
            bb,
            "threads",
            12,
        );
    }
    k.egg(
        c + Vec3::new(0.0, -0.4, 0.2),
        Vec3::new(0.95, 0.3, 0.45),
        Vec3::X,
        Vec3::Y,
        0.0,
        jaw,
        "threads",
        14,
    );
    // A row of flat human teeth top and bottom: the wrongest part.
    k.teeth(
        c + Vec3::new(-0.62, 0.14, 0.42),
        c + Vec3::new(0.62, 0.14, 0.42),
        Vec3::Z,
        0.12,
        -Vec3::Y,
        8,
        0.26,
        bb,
    );
    k.teeth(
        c + Vec3::new(-0.55, -0.22, 0.38),
        c + Vec3::new(0.55, -0.22, 0.38),
        Vec3::Z,
        0.12,
        Vec3::Y,
        8,
        0.2,
        jaw,
    );
    // Bird legs, scaly, with three toes forward and one back.
    for s in ["l", "r"] {
        k.limb(
            &format!("leg_{s}"),
            &format!("leg_1_{s}"),
            0.17 * thick,
            0.12 * thick,
            "skin",
        );
        k.limb(
            &format!("leg_1_{s}"),
            &format!("leg_2_{s}"),
            0.11 * thick,
            0.09 * thick,
            "skin",
        );
        k.limb(
            &format!("leg_2_{s}"),
            &format!("leg_3_{s}"),
            0.09 * thick,
            0.08 * thick,
            "claws",
        );
        let f = k.at(&format!("leg_3_{s}"));
        let b = k.ix(&format!("leg_2_{s}"));
        for (dx, dz, len) in [
            (-0.2, 1.0, 0.5),
            (0.0, 1.0, 0.6),
            (0.2, 1.0, 0.5),
            (0.0, -1.0, 0.3),
        ] {
            let tip = f + Vec3::new(dx * len, -0.06, dz * len);
            k.seg(f, tip, 0.06, 0.04, b, "claws", 5);
            k.cone(
                tip,
                tip + Vec3::new(dx * 0.12, -0.04, dz * 0.12),
                0.04,
                b,
                "teeth",
            );
        }
    }
}

fn ribcage(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // The spine along the top, vertebrae as knobs, curling up into a tail behind.
    let spine: Vec<Vec3> = (0..9)
        .map(|i| c + Vec3::new(0.0, 0.25 + 0.05 * (i as f32 * 0.7).sin(), 1.05 - 0.27 * i as f32))
        .collect();
    for w in spine.windows(2) {
        k.seg(w[0], w[1], 0.11 * thick, 0.11 * thick, bb, "teeth", 6);
    }
    for p in &spine {
        k.ball(*p + Vec3::Y * 0.08, Vec3::new(0.09, 0.14, 0.08), bb, "teeth", 6);
    }
    let tail = [
        c + Vec3::new(0.0, 0.3, -1.3),
        c + Vec3::new(0.0, 0.55, -1.6),
        c + Vec3::new(0.0, 0.9, -1.65),
        c + Vec3::new(0.0, 1.15, -1.45),
    ];
    for (i, w) in tail.windows(2).enumerate() {
        let r = 0.09 - 0.02 * i as f32;
        k.seg(w[0], w[1], r, r - 0.02, bb, "teeth", 6);
    }
    // A breastbone hanging below, and the heart in the cage.
    k.seg(
        c + Vec3::new(0.0, -0.75, 0.9),
        c + Vec3::new(0.0, -0.85, -0.3),
        0.07,
        0.05,
        bb,
        "teeth",
        6,
    );
    let h = k.at("heart");
    let hb = k.ix("heart");
    k.egg(
        h,
        Vec3::new(0.26, 0.32, 0.24),
        Vec3::X,
        Vec3::new(0.2, 1.0, 0.0),
        0.35,
        hb,
        "threads",
        12,
    );
    k.seg(
        h + Vec3::new(0.05, 0.25, 0.0),
        h + Vec3::new(0.1, 0.55, 0.05),
        0.07,
        0.06,
        hb,
        "threads",
        6,
    );
    k.seg(
        h + Vec3::new(-0.08, 0.22, -0.05),
        h + Vec3::new(-0.15, 0.5, -0.15),
        0.06,
        0.05,
        hb,
        "threads",
        6,
    );
    // The ribs: up and out, then down to the ground, a little hoof of bone at each tip.
    for i in 0..RIBS {
        for s in ["l", "r"] {
            let (a, m, t) = (
                format!("rib_{i}_{s}"),
                format!("rib_{i}_1_{s}"),
                format!("rib_{i}_2_{s}"),
            );
            let (pa, pm) = (k.at(&a), k.at(&m));
            let up = (pa + pm) * 0.5 + Vec3::Y * 0.25;
            let ba = k.ix(&a);
            k.seg(pa, up, 0.08 * thick, 0.08 * thick, ba, "teeth", 6);
            k.seg(up, pm, 0.08 * thick, 0.075 * thick, ba, "teeth", 6);
            k.ball(pm, Vec3::splat(0.11 * thick), ba, "teeth", 6);
            k.limb(&m, &t, 0.075 * thick, 0.04 * thick, "teeth");
            let pt = k.at(&t);
            k.ball(
                pt + Vec3::Y * 0.04,
                Vec3::new(0.07, 0.06, 0.07),
                k.ix(&m),
                "claws",
                6,
            );
        }
    }
}

fn faces(k: &mut Kit, thick: f32) {
    for i in 0..FACES {
        let name = format!("face_{i}");
        let b = k.ix(&name);
        let c = k.at(&name);
        let r = 0.72 * thick * (1.0 - 0.05 * i as f32);
        // A plate of a face, each a little turned its own way.
        let yaw = [0.0, 0.35, -0.3, 0.15, -0.1][i];
        let fwd = Vec3::new((yaw as f32).sin(), 0.0, (yaw as f32).cos());
        let side = Vec3::Y.cross(fwd).normalize();
        k.egg(
            c,
            Vec3::new(r, 0.5, r * 0.7),
            side,
            Vec3::Y,
            0.0,
            b,
            if i % 2 == 0 { "body" } else { "belly" },
            14,
        );
        k.egg(
            c + fwd * (r * 0.55) + Vec3::Y * 0.02,
            Vec3::new(r * 0.12, r * 0.25, r * 0.2),
            side,
            Vec3::Y,
            0.0,
            b,
            "skin",
            6,
        );
        let face = c + fwd * (r * 0.62);
        let eye = |dx: f32| face + side * dx + Vec3::Y * 0.15;
        match i {
            // Grinning, slit eyes.
            0 => {
                for dx in [-0.25, 0.25] {
                    k.slit(eye(dx), fwd, 0.13, -dx, b);
                }
                k.egg(
                    face - Vec3::Y * 0.2 + fwd * 0.02,
                    Vec3::new(0.36, 0.1, 0.1),
                    side,
                    Vec3::Y,
                    0.0,
                    b,
                    "dark",
                    10,
                );
                k.teeth(
                    face - Vec3::Y * 0.16 - side * 0.3 + fwd * 0.08,
                    face - Vec3::Y * 0.16 + side * 0.3 + fwd * 0.08,
                    fwd,
                    0.0,
                    -Vec3::Y,
                    7,
                    0.1,
                    b,
                );
            }
            // Screaming: wide eyes and a tall O.
            1 => {
                for dx in [-0.22, 0.22] {
                    k.stare(eye(dx) + Vec3::Y * 0.05, fwd, 0.11, b);
                }
                k.egg(
                    face - Vec3::Y * 0.18 + fwd * 0.03,
                    Vec3::new(0.14, 0.2, 0.08),
                    side,
                    Vec3::Y,
                    0.0,
                    b,
                    "dark",
                    10,
                );
            }
            // Weeping: eyes slanted down, a mouth turned down, dark tear streaks.
            2 => {
                for dx in [-0.24, 0.24] {
                    k.slit(eye(dx), fwd, 0.12, dx * 1.6, b);
                    k.egg(
                        eye(dx) - Vec3::Y * 0.17 + fwd * 0.01,
                        Vec3::new(0.025, 0.12, 0.02),
                        side,
                        Vec3::Y,
                        0.0,
                        b,
                        "dark",
                        4,
                    );
                }
                k.egg(
                    face - Vec3::Y * 0.22 + fwd * 0.02,
                    Vec3::new(0.2, 0.06, 0.08),
                    side,
                    Vec3::new(0.0, 1.0, 0.0),
                    0.0,
                    b,
                    "dark",
                    8,
                );
                for dx in [-0.2, 0.2] {
                    k.egg(
                        face - Vec3::Y * 0.27 + side * dx + fwd * 0.01,
                        Vec3::new(0.06, 0.05, 0.06),
                        side,
                        Vec3::Y,
                        0.0,
                        b,
                        "dark",
                        6,
                    );
                }
            }
            // Asleep: closed eyes, a calm line of a mouth.
            3 => {
                for dx in [-0.22, 0.22] {
                    k.egg(
                        eye(dx) + fwd * 0.03,
                        Vec3::new(0.12, 0.025, 0.04),
                        side,
                        Vec3::Y,
                        0.0,
                        b,
                        "dark",
                        6,
                    );
                }
                k.egg(
                    face - Vec3::Y * 0.2 + fwd * 0.02,
                    Vec3::new(0.12, 0.025, 0.05),
                    side,
                    Vec3::Y,
                    0.0,
                    b,
                    "dark",
                    6,
                );
            }
            // The top: no mouth, one huge staring eye.
            _ => {
                k.stare(face + Vec3::Y * 0.05, fwd, 0.2, b);
            }
        }
    }
    // Under the stack, a fringe of little toes it hops on.
    let c = k.at("face_0");
    let b = k.ix("body");
    for j in 0..6 {
        let a = TAU * j as f32 / 6.0;
        let p = c + Vec3::new(a.sin() * 0.3, -0.32, a.cos() * 0.25);
        k.seg(
            p,
            p + Vec3::new(a.sin() * 0.12, -0.2, a.cos() * 0.1),
            0.06,
            0.05,
            b,
            "skin",
            5,
        );
    }
}

fn inverted(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let hips = k.at("pelvis");
    // The torso upside down: hips on top, the chest below, shoulders near the ground.
    k.egg(
        hips,
        Vec3::new(0.48, 0.3, 0.33) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "skin",
        12,
    );
    k.egg(
        hips + Vec3::new(0.0, -0.9, 0.0),
        Vec3::new(0.58, 0.85, 0.38) * Vec3::new(thick, 1.0, thick),
        Vec3::X,
        -Vec3::Y,
        0.3,
        bb,
        "body",
        14,
    );
    // Its head hangs between its arms, the face the wrong way up: mouth above, eyes below.
    let h = k.at("head");
    let hb = k.ix("head");
    k.seg(
        hips + Vec3::new(0.0, -1.55, 0.0),
        h + Vec3::Y * 0.2,
        0.16,
        0.15,
        bb,
        "skin",
        7,
    );
    k.egg(
        h - Vec3::Y * 0.15,
        Vec3::new(0.36, 0.42, 0.38),
        Vec3::X,
        -Vec3::Y,
        0.25,
        hb,
        "body",
        12,
    );
    for s in [-1.0f32, 1.0] {
        k.stare(
            h + Vec3::new(s * 0.15, -0.28, 0.31),
            Vec3::new(s * 0.2, 0.1, 1.0),
            0.09,
            hb,
        );
    }
    let jb = k.ix("jaw");
    k.egg(
        h + Vec3::new(0.0, 0.03, 0.33),
        Vec3::new(0.2, 0.06, 0.06),
        Vec3::X,
        Vec3::Y,
        0.0,
        jb,
        "dark",
        8,
    );
    k.egg(
        h + Vec3::new(0.0, -0.13, 0.4),
        Vec3::new(0.05, 0.1, 0.06),
        Vec3::X,
        -Vec3::Y,
        0.4,
        hb,
        "skin",
        6,
    );
    // Arms as legs, hands flat on the ground.
    for s in ["l", "r"] {
        k.limb(
            &format!("arm_{s}"),
            &format!("arm_1_{s}"),
            0.15 * thick,
            0.12 * thick,
            "skin",
        );
        k.limb(
            &format!("arm_1_{s}"),
            &format!("arm_2_{s}"),
            0.12 * thick,
            0.1 * thick,
            "skin",
        );
        let p = k.at(&format!("arm_2_{s}"));
        let b = k.ix(&format!("arm_1_{s}"));
        k.mitt(p + Vec3::new(0.0, -0.04, 0.1), Vec3::Z, -Vec3::Y, 0.2, b, "skin");
    }
    // Legs up in the air, the soles turned up, an eye in each.
    for s in ["l", "r"] {
        k.limb(
            &format!("leg_{s}"),
            &format!("leg_1_{s}"),
            0.2 * thick,
            0.15 * thick,
            "body",
        );
        k.limb(
            &format!("leg_1_{s}"),
            &format!("leg_2_{s}"),
            0.15 * thick,
            0.11 * thick,
            "skin",
        );
        let f = k.at(&format!("leg_2_{s}"));
        let b = k.ix(&format!("leg_1_{s}"));
        let foot = f + Vec3::new(0.0, 0.08, -0.15);
        k.egg(
            foot,
            Vec3::new(0.17, 0.12, 0.36),
            Vec3::X,
            Vec3::Y,
            0.0,
            b,
            "skin",
            10,
        );
        k.stare(
            foot + Vec3::new(0.0, 0.1, -0.05),
            Vec3::new(0.0, 1.0, 0.5),
            0.1,
            b,
        );
        for t in 0..4 {
            let x = (t as f32 - 1.5) * 0.07;
            k.ball(foot + Vec3::new(x, 0.0, -0.38), Vec3::splat(0.045), b, "skin", 5);
        }
    }
}

fn neck(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("pelvis");
    // A crouched, narrow body, back hunched up into the neck.
    k.egg(
        c + Vec3::new(0.0, 0.1, 0.0),
        Vec3::new(0.48, 0.38, 0.4) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "skin",
        12,
    );
    k.egg(
        c + Vec3::new(0.0, 0.75, 0.4),
        Vec3::new(0.55, 0.62, 0.48) * Vec3::new(thick, 1.0, thick),
        Vec3::X,
        Vec3::new(0.0, 1.0, 0.5),
        0.0,
        bb,
        "body",
        14,
    );
    // The neck, a smooth tube of many bones, ribbed with folds.
    let mut prev = c + Vec3::new(0.0, 1.0, 0.55);
    for i in 0..NECK.len() {
        let p = k.at(&format!("neck_{i}"));
        let parent = if i == 0 {
            bb
        } else {
            k.ix(&format!("neck_{}", i - 1))
        };
        let r = 0.3 - 0.018 * i as f32;
        k.seg(prev, p, r * thick, (r - 0.012) * thick, parent, "skin", 8);
        k.ball(
            p,
            Vec3::new(r + 0.02, r + 0.02, r + 0.02) * thick,
            k.ix(&format!("neck_{i}")),
            "body",
            8,
        );
        prev = p;
    }
    let h = k.at("head");
    let last = k.ix(&format!("neck_{}", NECK.len() - 1));
    k.seg(prev, h, 0.19 * thick, 0.17 * thick, last, "skin", 8);
    // A smooth human-ish head, held face down to the ground, sniffing.
    let hb = k.ix("head");
    let fwd = Vec3::new(0.0, -0.45, 1.0).normalize();
    let up = Vec3::new(0.0, 1.0, 0.45).normalize();
    let hc = h + fwd * 0.15;
    k.egg(hc, Vec3::new(0.3, 0.36, 0.34), Vec3::X, up, 0.2, hb, "body", 12);
    for s in [-1.0f32, 1.0] {
        k.stare(
            hc + fwd * 0.27 + Vec3::X * (s * 0.12) + up * 0.08,
            fwd + Vec3::X * (s * 0.15),
            0.08,
            hb,
        );
    }
    let jb = k.ix("jaw");
    k.egg(
        hc + fwd * 0.3 - up * 0.14,
        Vec3::new(0.11, 0.035, 0.05),
        Vec3::X,
        up,
        0.0,
        jb,
        "dark",
        6,
    );
    // Long thin legs and arms that nearly reach the ground.
    for s in ["l", "r"] {
        k.limb(
            &format!("leg_{s}"),
            &format!("leg_1_{s}"),
            0.17 * thick,
            0.13 * thick,
            "skin",
        );
        k.limb(
            &format!("leg_1_{s}"),
            &format!("leg_2_{s}"),
            0.12 * thick,
            0.09 * thick,
            "skin",
        );
        let f = k.at(&format!("leg_2_{s}"));
        k.egg(
            f + Vec3::new(0.0, -0.02, 0.15),
            Vec3::new(0.12, 0.08, 0.28),
            Vec3::X,
            Vec3::Y,
            0.0,
            k.ix(&format!("leg_1_{s}")),
            "skin",
            8,
        );
        k.limb(
            &format!("arm_{s}"),
            &format!("arm_1_{s}"),
            0.11 * thick,
            0.09 * thick,
            "skin",
        );
        k.limb(
            &format!("arm_1_{s}"),
            &format!("arm_2_{s}"),
            0.09 * thick,
            0.07 * thick,
            "skin",
        );
        let p = k.at(&format!("arm_2_{s}"));
        k.mitt(
            p + Vec3::new(0.0, -0.12, 0.05),
            Vec3::new(0.0, -1.0, 0.3),
            Vec3::new(0.0, -0.3, -1.0),
            0.14,
            k.ix(&format!("arm_1_{s}")),
            "skin",
        );
    }
}

fn wheel(k: &mut Kit, thick: f32) {
    let c = k.at("body");
    // The arms, shoulder to elbow to the next arm's shoulder, which the hand grips.
    for i in 0..ARMS {
        let (s, e) = (k.at(&format!("arm_{i}")), k.at(&format!("elbow_{i}")));
        let next = k.at(&format!("arm_{}", (i + 1) % ARMS));
        let (ba, be) = (k.ix(&format!("arm_{i}")), k.ix(&format!("elbow_{i}")));
        k.ball(s, Vec3::new(0.36, 0.36, 0.36) * thick, ba, "body", 9);
        k.seg(s, e, 0.26 * thick, 0.2 * thick, ba, "skin", 8);
        k.ball(e, Vec3::splat(0.2 * thick), be, "skin", 7);
        let wrist = e + (next - e) * 0.78;
        k.seg(e, wrist, 0.2 * thick, 0.15 * thick, be, "skin", 8);
        // A hand clasped round the next shoulder.
        let along = (next - e).normalize();
        let out = (next - c).normalize();
        k.egg(
            next - along * 0.12 + out * 0.08,
            Vec3::new(0.2, 0.17, 0.26),
            Vec3::X,
            out,
            0.0,
            be,
            "skin",
            8,
        );
        for f in 0..4 {
            let x = (f as f32 - 1.5) * 0.09;
            let base = next - along * 0.05 + out * 0.2 + Vec3::X * x;
            k.seg(base, base + along * 0.22 - out * 0.12, 0.045, 0.04, be, "skin", 5);
        }
        // A nail on each gripping thumb.
        k.cone(
            next + Vec3::X * 0.2,
            next + Vec3::X * 0.22 + along * 0.1,
            0.04,
            be,
            "claws",
        );
    }
    // At the hub, holding to nothing, one eye.
    let eb = k.ix("eye");
    k.stare(c, Vec3::Z, 0.45, eb);
    k.egg(
        c - Vec3::Z * 0.15,
        Vec3::new(0.55, 0.55, 0.3),
        Vec3::X,
        Vec3::Y,
        0.0,
        eb,
        "skin",
        12,
    );
    let _ = WHEEL_R;
}

/// A bald human head round `c` facing `d`, its crown toward `up`, `r` big, its mouth by `mouth`:
/// 0 shut, 1 open, 2 grinning.
fn person_head(k: &mut Kit, c: Vec3, d: Vec3, up: Vec3, r: f32, mouth: u8, bone: u16) {
    let d = d.normalize();
    let up = (up - d * up.dot(d)).normalize();
    let side = up.cross(d).normalize();
    k.egg(
        c,
        Vec3::new(r * 0.86, r, r * 0.95),
        side,
        up,
        0.22,
        bone,
        "body",
        12,
    );
    // Jaw and cheeks.
    k.egg(
        c + d * (r * 0.35) - up * (r * 0.45),
        Vec3::new(r * 0.55, r * 0.4, r * 0.5),
        side,
        up,
        0.0,
        bone,
        "body",
        10,
    );
    for s in [-1.0f32, 1.0] {
        k.stare(
            c + d * (r * 0.8) + side * (s * r * 0.34) + up * (r * 0.12),
            d + side * (s * 0.15),
            r * 0.2,
            bone,
        );
        k.egg(
            c + d * (r * 0.84) + side * (s * r * 0.34) + up * (r * 0.36),
            Vec3::new(r * 0.24, r * 0.05, r * 0.06),
            side,
            up,
            0.0,
            bone,
            "dark",
            6,
        );
        k.egg(
            c + side * (s * r * 0.86),
            Vec3::new(r * 0.1, r * 0.22, r * 0.16),
            side,
            up,
            0.0,
            bone,
            "skin",
            6,
        );
    }
    k.egg(
        c + d * (r * 0.98) - up * (r * 0.08),
        Vec3::new(r * 0.12, r * 0.2, r * 0.14),
        side,
        up,
        0.3,
        bone,
        "skin",
        6,
    );
    let m = c + d * (r * 0.86) - up * (r * 0.45);
    match mouth {
        1 => k.egg(
            m,
            Vec3::new(r * 0.16, r * 0.2, r * 0.08),
            side,
            up,
            0.0,
            bone,
            "dark",
            8,
        ),
        2 => {
            k.egg(
                m,
                Vec3::new(r * 0.4, r * 0.1, r * 0.08),
                side,
                up,
                0.0,
                bone,
                "dark",
                8,
            );
            k.teeth(
                m - side * (r * 0.32) + d * (r * 0.05) + up * (r * 0.03),
                m + side * (r * 0.32) + d * (r * 0.05) + up * (r * 0.03),
                d,
                0.03,
                -up,
                6,
                r * 0.1,
                bone,
            );
        }
        _ => k.egg(
            m,
            Vec3::new(r * 0.3, r * 0.04, r * 0.06),
            side,
            up,
            0.0,
            bone,
            "dark",
            6,
        ),
    }
}

/// A human hand flat on the ground at `c`, fingers spread in a fan along `out`, `r` big.
fn spread_hand(k: &mut Kit, c: Vec3, out: Vec3, r: f32, bone: u16) {
    let out = Vec3::new(out.x, 0.0, out.z).normalize();
    let side = Vec3::Y.cross(out).normalize();
    k.egg(
        c,
        Vec3::new(r * 0.85, r * 0.3, r),
        side,
        Vec3::Y,
        0.0,
        bone,
        "skin",
        8,
    );
    for f in 0..4 {
        let a = (f as f32 - 1.5) * 0.32;
        let dir = out * a.cos() + side * a.sin();
        let base = c + dir * (r * 0.85);
        let len = r * (1.1 - 0.15 * (f as f32 - 1.3).abs());
        k.seg(
            base,
            base + dir * len - Vec3::Y * (r * 0.15),
            r * 0.17,
            r * 0.13,
            bone,
            "skin",
            5,
        );
        k.ball(
            base + dir * len - Vec3::Y * (r * 0.15),
            Vec3::splat(r * 0.13),
            bone,
            "skin",
            5,
        );
    }
    // The thumb, splayed wide.
    let dir = (side * 1.0 + out * 0.25).normalize();
    let base = c + dir * (r * 0.7) - out * (r * 0.2);
    k.seg(
        base,
        base + dir * (r * 0.75) - Vec3::Y * (r * 0.1),
        r * 0.2,
        r * 0.15,
        bone,
        "skin",
        5,
    );
    k.ball(
        base + dir * (r * 0.75) - Vec3::Y * (r * 0.1),
        Vec3::splat(r * 0.15),
        bone,
        "skin",
        5,
    );
}

fn heads(k: &mut Kit, thick: f32) {
    // Which way each head faces and where its crown is, front to back, and its mouth.
    let looks: [(Vec3, Vec3, u8); HEADS] = [
        (Vec3::new(0.0, -0.15, 1.0), Vec3::Y, 2),
        (Vec3::new(1.0, 0.15, 0.1), Vec3::new(0.0, 1.0, 0.3), 0),
        (Vec3::new(0.0, 1.0, 0.15), Vec3::new(0.0, 0.0, -1.0), 1),
        (Vec3::new(-1.0, -0.05, -0.1), Vec3::new(0.3, 1.0, 0.0), 0),
        (Vec3::new(0.35, 0.75, -0.55), Vec3::new(0.0, 0.5, 1.0), 2),
        (Vec3::new(0.0, 0.05, -1.0), Vec3::new(-0.4, 1.0, 0.0), 1),
    ];
    let r = 0.44 * thick;
    for (i, (d, up, mouth)) in looks.iter().enumerate() {
        let n = format!("seg_{i}");
        let (p, b) = (k.at(&n), k.ix(&n));
        person_head(k, p, *d, *up, r, *mouth, b);
        // A short neck to the head behind.
        if i + 1 < HEADS {
            let z = k.at(&format!("seg_{}", i + 1));
            k.seg(
                p - Vec3::Z * (r * 0.6),
                z + Vec3::Z * (r * 0.6),
                r * 0.45,
                r * 0.45,
                b,
                "skin",
                8,
            );
        }
        // Its pair of arms, elbows high, hands flat with fingers spread.
        for s in ["l", "r"] {
            let sx = if s == "l" { 1.0f32 } else { -1.0 };
            let (a, e) = (format!("arm_{i}_{s}"), format!("arm_{i}_1_{s}"));
            k.limb(&a, &e, 0.12 * thick, 0.1 * thick, "skin");
            let pe = k.at(&e);
            let eb = k.ix(&e);
            let wrist = Vec3::new(pe.x + sx * 0.3, 0.12, pe.z + 0.1);
            k.ball(pe, Vec3::splat(0.11 * thick), eb, "skin", 6);
            k.seg(pe, wrist, 0.1 * thick, 0.08 * thick, eb, "skin", 7);
            spread_hand(
                k,
                wrist + Vec3::new(sx * 0.08, -0.07, 0.08),
                Vec3::new(sx * 0.6, 0.0, 0.8),
                0.17,
                eb,
            );
        }
    }
}

fn puppet(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("pelvis");
    // A jointed doll: smooth pieces with ball joints between, a painted face.
    k.egg(
        c + Vec3::new(0.0, 0.05, 0.0),
        Vec3::new(0.36, 0.24, 0.24) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        10,
    );
    k.ball(c + Vec3::new(0.0, 0.42, 0.0), Vec3::splat(0.16), bb, "teeth", 8);
    k.egg(
        c + Vec3::new(0.0, 0.95, 0.0),
        Vec3::new(0.42, 0.55, 0.26) * Vec3::new(thick, 1.0, thick),
        Vec3::X,
        Vec3::Y,
        -0.2,
        bb,
        "body",
        12,
    );
    let h = k.at("head");
    let hb = k.ix("head");
    k.ball(h - Vec3::Y * 0.12, Vec3::splat(0.1), bb, "teeth", 6);
    k.ball(h + Vec3::Y * 0.3, Vec3::new(0.32, 0.36, 0.32), hb, "skin", 12);
    for s in [-1.0f32, 1.0] {
        let e = h + Vec3::new(s * 0.12, 0.34, 0.28);
        k.egg(
            e,
            Vec3::new(0.08, 0.08, 0.03),
            Vec3::X,
            Vec3::Y,
            0.0,
            hb,
            "dark",
            8,
        );
        k.egg(
            e + Vec3::new(0.0, 0.0, 0.02),
            Vec3::new(0.025, 0.025, 0.02),
            Vec3::X,
            Vec3::Y,
            0.0,
            hb,
            "sclera",
            6,
        );
        k.egg(
            h + Vec3::new(s * 0.2, 0.2, 0.25),
            Vec3::new(0.06, 0.04, 0.02),
            Vec3::X,
            Vec3::Y,
            0.0,
            hb,
            "threads",
            6,
        );
    }
    // A painted mouth stitched with lines.
    k.egg(
        h + Vec3::new(0.0, 0.13, 0.3),
        Vec3::new(0.12, 0.02, 0.02),
        Vec3::X,
        Vec3::Y,
        0.0,
        hb,
        "dark",
        6,
    );
    for x in [-0.08, -0.03, 0.03, 0.08] {
        k.egg(
            h + Vec3::new(x, 0.13, 0.31),
            Vec3::new(0.008, 0.04, 0.01),
            Vec3::X,
            Vec3::Y,
            0.0,
            hb,
            "dark",
            4,
        );
    }
    for s in ["l", "r"] {
        for (a, z, r0, r1) in [
            ("arm", "arm_1", 0.09, 0.08),
            ("arm_1", "arm_2", 0.08, 0.07),
            ("leg", "leg_1", 0.12, 0.1),
            ("leg_1", "leg_2", 0.1, 0.08),
        ] {
            let (an, zn) = (format!("{a}_{s}"), format!("{z}_{s}"));
            let (pa, pz, ba) = (k.at(&an), k.at(&zn), k.ix(&an));
            let d = (pz - pa).normalize();
            k.seg(pa + d * 0.1, pz - d * 0.1, r0 * thick, r1 * thick, ba, "body", 7);
            k.ball(pa, Vec3::splat(r0 * 0.9), ba, "teeth", 6);
        }
        let hand = k.at(&format!("arm_2_{s}"));
        k.egg(
            hand - Vec3::Y * 0.1,
            Vec3::new(0.08, 0.14, 0.05),
            Vec3::X,
            Vec3::Y,
            0.0,
            k.ix(&format!("arm_1_{s}")),
            "skin",
            6,
        );
        let foot = k.at(&format!("leg_2_{s}"));
        k.egg(
            foot - Vec3::Y * 0.1,
            Vec3::new(0.08, 0.16, 0.1),
            Vec3::X,
            Vec3::new(0.0, 1.0, -0.4),
            0.0,
            k.ix(&format!("leg_1_{s}")),
            "dark",
            6,
        );
    }
    // The control bar, a wooden cross.
    let bar = k.at("bar");
    let barb = k.ix("bar");
    k.seg(
        bar - Vec3::X * 0.9,
        bar + Vec3::X * 0.9,
        0.06,
        0.06,
        barb,
        "claws",
        6,
    );
    k.seg(
        bar - Vec3::Z * 0.5,
        bar + Vec3::Z * 0.5,
        0.06,
        0.06,
        barb,
        "claws",
        6,
    );
    // Two great pale hands hold it, wrists trailing off into nothing.
    for s in ["l", "r"] {
        let g = k.at(&format!("grip_{s}"));
        let sx = g.x.signum();
        let gb = k.ix(&format!("grip_{s}"));
        k.mitt(
            g + Vec3::new(0.0, 0.7, 0.0),
            Vec3::new(0.0, -1.0, 0.15),
            Vec3::new(-sx, 0.0, 0.0),
            0.9,
            gb,
            "sclera",
        );
        let w = g + Vec3::new(sx * 0.45, 1.9, -0.35);
        k.seg(
            g + Vec3::new(sx * 0.05, 1.2, -0.05),
            w,
            0.5,
            0.42,
            gb,
            "sclera",
            10,
        );
        k.egg(
            w,
            Vec3::new(0.44, 0.07, 0.44),
            Vec3::X,
            (w - g).normalize(),
            0.0,
            gb,
            "dark",
            10,
        );
    }
    // The strings: each from the bar to a limb, stretching as both move.
    let strings = [
        (
            bar + Vec3::new(0.85, 0.0, 0.0),
            "arm_1_l",
            Vec3::new(0.0, -0.1, 0.0),
        ),
        (
            bar + Vec3::new(-0.85, 0.0, 0.0),
            "arm_1_r",
            Vec3::new(0.0, -0.1, 0.0),
        ),
        (bar + Vec3::new(0.0, 0.0, 0.45), "head", Vec3::new(0.0, 0.62, 0.0)),
        (bar + Vec3::new(0.3, 0.0, -0.45), "leg_1_l", Vec3::ZERO),
        (bar + Vec3::new(-0.3, 0.0, -0.45), "leg_1_r", Vec3::ZERO),
    ];
    for (top, limb, off) in strings {
        let end = k.at(limb) + off;
        let lb = k.ix(limb);
        k.b.part = area("dark");
        k.b.tube(
            top,
            end,
            side_of(end - top),
            4,
            &[0.0, 1.0],
            |_| (0.018, 0.018),
            |_| [0.5; 3],
            move |f| if f < 0.5 { one(barb) } else { one(lb) },
            false,
        );
    }
    let _ = two;
}

fn ears(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // A tiny furred body with a little face and dangling legs.
    k.egg(
        c,
        Vec3::new(0.24, 0.3, 0.42) * thick,
        Vec3::X,
        Vec3::new(0.0, 1.0, -0.3),
        0.2,
        bb,
        "body",
        10,
    );
    k.ball(c + Vec3::new(0.0, 0.18, 0.42), Vec3::splat(0.2), bb, "skin", 10);
    for s in [-1.0f32, 1.0] {
        k.stare(
            c + Vec3::new(s * 0.08, 0.22, 0.58),
            Vec3::new(s * 0.2, 0.0, 1.0),
            0.06,
            bb,
        );
    }
    for j in 0..3 {
        for s in [-1.0f32, 1.0] {
            let p = c + Vec3::new(s * 0.12, -0.2, 0.2 - 0.2 * j as f32);
            k.seg(p, p + Vec3::new(s * 0.1, -0.45, 0.05), 0.025, 0.02, bb, "dark", 4);
        }
    }
    // The ears: great cupped shells opening forward, a helix rolled round the rim, a lobe.
    for s in ["l", "r"] {
        let root = k.at(&format!("ear_{s}"));
        let eb = k.ix(&format!("ear_{s}"));
        let sx = root.x.signum();
        let ec = root + Vec3::new(sx * 1.15, 0.6, 0.0);
        let face = Vec3::new(sx * 0.15, 0.0, 1.0).normalize();
        let up = Vec3::new(-sx * 0.25, 1.0, 0.0).normalize();
        let across = up.cross(face).normalize();
        k.egg(ec, Vec3::new(1.0, 1.35, 0.14), across, up, -0.3, eb, "body", 16);
        k.egg(
            ec + face * 0.08 + up * 0.1,
            Vec3::new(0.72, 1.0, 0.1),
            across,
            up,
            -0.3,
            eb,
            "threads",
            14,
        );
        k.egg(
            ec + face * 0.14 - up * 0.2 - across * (sx * 0.15),
            Vec3::new(0.28, 0.35, 0.08),
            across,
            up,
            0.0,
            eb,
            "dark",
            10,
        );
        // The rolled rim.
        let pts: Vec<Vec3> = (0..=10)
            .map(|i| {
                let a = -0.3 + 3.2 * i as f32 / 10.0;
                ec + face * 0.06 + across * (a.cos() * 0.95) + up * (a.sin() * 1.3)
            })
            .collect();
        for w in pts.windows(2) {
            k.seg(w[0], w[1], 0.09, 0.09, eb, "body", 6);
        }
        k.ball(
            ec - up * 1.35 + face * 0.04,
            Vec3::new(0.25, 0.28, 0.12),
            eb,
            "body",
            10,
        );
        k.seg(
            root,
            ec - up * 0.4 - across * (sx * 0.3),
            0.14,
            0.2,
            eb,
            "body",
            7,
        );
    }
}

fn twins(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("pelvis");
    k.egg(
        c + Vec3::Y * 0.05,
        Vec3::new(0.55, 0.34, 0.55) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "skin",
        12,
    );
    // One spine between them, its knobs along the seam where they join.
    for i in 0..7 {
        let y = c.y + 0.3 + 0.25 * i as f32;
        k.egg(
            Vec3::new(0.0, y, 0.0),
            Vec3::new(0.1, 0.1, 0.16),
            Vec3::X,
            Vec3::Y,
            0.0,
            bb,
            "dark",
            6,
        );
        for sx in [-1.0f32, 1.0] {
            k.egg(
                Vec3::new(sx * 0.5 * thick, y, 0.0),
                Vec3::new(0.06, 0.09, 0.12),
                Vec3::X,
                Vec3::Y,
                0.0,
                bb,
                "dark",
                6,
            );
        }
    }
    for (t, z) in [("f", 1.0f32), ("b", -1.0f32)] {
        let ch = format!("chest_{t}");
        let (pc, cb) = (k.at(&ch), k.ix(&ch));
        let paint = if t == "f" { "body" } else { "claws" };
        // Each torso leans a little away from the other, and they share the spine between.
        k.egg(
            pc + Vec3::new(0.0, 0.85, 0.12 * z),
            Vec3::new(0.55, 0.85, 0.3) * Vec3::new(thick, 1.0, thick),
            Vec3::X,
            Vec3::new(0.0, 1.0, 0.12 * z),
            -0.25,
            cb,
            paint,
            14,
        );
        let hn = format!("head_{t}");
        let (ph, hb) = (k.at(&hn), k.ix(&hn));
        k.seg(
            pc + Vec3::new(0.0, 1.55, 0.2 * z),
            ph + Vec3::Y * 0.1,
            0.15,
            0.14,
            cb,
            "skin",
            7,
        );
        k.head(ph + Vec3::Y * 0.3, 0.36, Vec3::new(0.0, 0.0, z), hb, t == "f");
        for s in ["l", "r"] {
            k.limb(
                &format!("leg_{t}_{s}"),
                &format!("leg_{t}_1_{s}"),
                0.18 * thick,
                0.14 * thick,
                "skin",
            );
            k.limb(
                &format!("leg_{t}_1_{s}"),
                &format!("leg_{t}_2_{s}"),
                0.14 * thick,
                0.1 * thick,
                "skin",
            );
            let f = k.at(&format!("leg_{t}_2_{s}"));
            k.egg(
                f + Vec3::new(0.0, -0.02, 0.15 * z),
                Vec3::new(0.13, 0.08, 0.27),
                Vec3::X,
                Vec3::Y,
                0.0,
                k.ix(&format!("leg_{t}_1_{s}")),
                "dark",
                8,
            );
            k.limb(
                &format!("arm_{t}_{s}"),
                &format!("arm_{t}_1_{s}"),
                0.13 * thick,
                0.1 * thick,
                paint,
            );
            k.limb(
                &format!("arm_{t}_1_{s}"),
                &format!("arm_{t}_2_{s}"),
                0.1 * thick,
                0.08 * thick,
                "skin",
            );
            let p = k.at(&format!("arm_{t}_2_{s}"));
            k.mitt(
                p + Vec3::new(0.0, -0.12, 0.0),
                Vec3::new(0.0, -1.0, 0.2 * z),
                Vec3::new(-p.x.signum(), 0.0, 0.0),
                0.14,
                k.ix(&format!("arm_{t}_1_{s}")),
                "skin",
            );
        }
    }
}

pub(super) fn paint(b: &Build) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for (t, coat) in coats.iter_mut().enumerate() {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let (name, shade) = match super::AREAS[part] {
            "body" => ("hide", 1.0),
            "skin" => ("hide", 0.82),
            "belly" => ("hide", 1.25),
            "rim" => ("hide", 0.8),
            "threads" => ("mouth", 1.0),
            "dark" => ("dark", 1.0),
            "teeth" => ("teeth", 1.0),
            "claws" => ("teeth", 0.7),
            "sclera" => ("eyeWhites", 1.0),
            "eyes" => ("eyes", 1.0),
            "pupils" => ("dark", 1.0),
            _ => ("hide", 1.0),
        };
        *coat = Some(Coat::of(name, shade));
    }
    coats
}
