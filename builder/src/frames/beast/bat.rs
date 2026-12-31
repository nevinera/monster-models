//! SPIKE: bats on the new bodies: a round furred body tipped up, a big round head with huge
//! ears, a short pug snout with a leaf of a nose, big eyes and two small fangs; wings of skin
//! between four thin fingers, back down the flank to the feet.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::strider::limb;
use super::{Coat, Pupil, area, cone, eye, finish, pyramid, v};

/// What a bat is shaped like.
pub struct BatShape {
    /// The finger tips, out from the wrist, on the left.
    pub fingers: [Vec3; 4],
    pub build: f32,
    pub big: f32,
    pub s: f64,
}

pub fn mesh(sp: &BatShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up) = (Vec3::X, Vec3::Y);
    // Round: a full body and a big head.
    let (body_k, head_k) = (1.3, 1.35);
    let bd = sp.build * body_k;
    let big = sp.big * head_k;
    let (bp, bs, bh, bj) = (ix("pelvis"), ix("spine_01"), ix("head"), ix("jaw"));
    let (p, s1, h) = (at("pelvis"), at("spine_01"), at("head"));
    let rise = (h - p).normalize();

    // The body: a round furred egg, tipped up, paler on the chest.
    b.part = area("body");
    b.egg(
        p.lerp(s1, 0.45),
        Vec3::new(0.5, 0.75, 0.48) * bd,
        x,
        rise,
        0.25,
        [0.5; 3],
        bs,
        14,
    );
    b.part = area("belly");
    b.egg(
        p.lerp(s1, 0.45) + Vec3::Z * 0.16 * bd,
        Vec3::new(0.38, 0.6, 0.36) * bd,
        x,
        rise,
        0.25,
        [0.5; 3],
        bs,
        12,
    );
    // A ruff of fur at the neck.
    b.part = area("ruff");
    b.egg(
        s1.lerp(h, 0.45),
        Vec3::new(0.42, 0.22, 0.4) * bd,
        x,
        rise,
        0.0,
        [0.5; 3],
        bs,
        12,
    );

    // The head: round, a short pug snout and a leaf of a nose.
    let face = Vec3::new(0.0, -0.2, 1.0).normalize();
    let side_v = x;
    let top = face.cross(side_v).normalize();
    let hp = |sx: f32, dy: f32, dz: f32| h + (side_v * sx + top * dy + face * dz) * big;
    b.part = area("head");
    b.ball(
        hp(0.0, 0.0, 0.0),
        Vec3::new(0.4, 0.36, 0.36) * big,
        0.0,
        [0.5; 3],
        bh,
        14,
    );
    b.part = area("muzzle");
    b.egg(
        hp(0.0, -0.1, 0.3),
        Vec3::new(0.2, 0.15, 0.13) * big,
        side_v,
        top,
        0.0,
        [0.5; 3],
        bh,
        10,
    );
    b.part = area("nose");
    b.egg(
        hp(0.0, -0.03, 0.42),
        Vec3::new(0.09, 0.07, 0.04) * big,
        side_v,
        top,
        0.0,
        [0.5; 3],
        bh,
        8,
    );
    pyramid(
        &mut b,
        hp(0.0, 0.0, 0.42),
        hp(0.0, 0.18, 0.4),
        side_v,
        0.07 * big,
        0.02 * big,
        bh,
    );
    b.part = area("jaw");
    b.egg(
        hp(0.0, -0.22, 0.22),
        Vec3::new(0.15, 0.06, 0.12) * big,
        side_v,
        top,
        0.0,
        [0.5; 3],
        bj,
        8,
    );
    for s3 in [-1.0f32, 1.0] {
        eye(
            &mut b,
            hp(s3 * 0.19, 0.07, 0.32),
            side_v * s3 * 0.6 + face,
            0.095 * big,
            Pupil::Round,
            0.0,
            bh,
            bh,
        );
        b.part = area("dark");
        b.egg(
            hp(s3 * 0.035, -0.02, 0.455),
            Vec3::splat(0.018 * big),
            x,
            up,
            0.0,
            [0.5; 3],
            bh,
            5,
        );
        b.part = area("teeth");
        cone(
            &mut b,
            hp(s3 * 0.08, -0.16, 0.38),
            hp(s3 * 0.08, -0.3, 0.38),
            0.025 * big,
            bh,
        );
        // A tall ear, thick at its root, cupped: the back furred, the inside bare.
        let root = hp(s3 * 0.24, 0.24, -0.05);
        let tip = hp(s3 * 0.55, 0.95, -0.15);
        let ear_side = (side_v * s3).cross(tip - root).normalize() * -1.0;
        let _ = ear_side;
        b.part = area("ears");
        b.tube(
            root,
            tip,
            side_v,
            8,
            &[0.0, 0.3, 0.6, 1.0],
            move |f| ((0.2 - 0.18 * f * f) * big, (0.07 - 0.05 * f) * big),
            |_| [0.5; 3],
            move |_| one(bh),
            true,
        );
        b.part = area("skin");
        let cup = (face + side_v * s3 * 0.15).normalize() * 0.04 * big;
        b.tube(
            root + cup,
            tip + cup * 0.5,
            side_v,
            8,
            &[0.0, 0.4, 1.0],
            move |f| ((0.15 - 0.14 * f * f) * big, 0.03 * big),
            |_| [0.5; 3],
            move |_| one(bh),
            true,
        );
    }

    // Wings and legs.
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let n = |name: &str| format!("{name}_{side}");
        let (sh, el, wr, ft, th) = (
            at(&n("wing_01")),
            at(&n("wing_02")),
            at(&n("wing_03")),
            at(&n("foot")),
            at(&n("thigh")),
        );
        let (ws, we, ww, wf, wt) = (
            ix(&n("wing_01")),
            ix(&n("wing_02")),
            ix(&n("wing_03")),
            ix(&n("foot")),
            ix(&n("thigh")),
        );
        let tips = sp.fingers.map(|f| wr + Vec3::new(f.x * s3, f.y, f.z));
        b.part = area("body");
        limb(
            &mut b,
            &[
                (sh + Vec3::new(-s3 * 0.1, -0.05, 0.0), 0.2 * bd, 0.2 * bd, bs),
                (sh, 0.15 * bd, 0.15 * bd, ws),
                (el, 0.09 * bd, 0.09 * bd, we),
                (wr, 0.07 * bd, 0.07 * bd, ww),
            ],
            8,
        );
        b.part = area("wingbone");
        for f in &tips {
            b.tube(
                wr,
                *f,
                Vec3::Y,
                5,
                &[0.0, 1.0],
                |t| {
                    let r = 0.05 - 0.04 * t;
                    (r, r)
                },
                |_| [0.5; 3],
                move |_| one(ww),
                true,
            );
        }
        b.part = area("claws");
        cone(&mut b, wr, wr + Vec3::new(s3 * 0.05, 0.25, 0.22), 0.05, ww);
        // The skin, each edge between tips sagging toward the wrist, then down to the foot.
        let mut corners: Vec<(Vec3, Skin)> = vec![(wr, one(ww))];
        for i in 0..4 {
            corners.push((tips[i], one(ww)));
            let (next, sk) = if i < 3 {
                (tips[i + 1], one(ww))
            } else {
                (ft, two(ww, wf, 0.5))
            };
            corners.push((tips[i].lerp(next, 0.5).lerp(wr, 0.2), sk));
        }
        corners.push((ft, one(wf)));
        let flank = p + Vec3::new(s3 * 0.38 * bd, 0.1, -0.05);
        b.part = area("wings");
        let mut panel = |a: (Vec3, Skin), c: (Vec3, Skin), d: (Vec3, Skin)| {
            let nn = (c.0 - a.0).cross(d.0 - a.0).normalize_or_zero() * 0.01;
            b.tri([a.0 + nn, c.0 + nn, d.0 + nn], [0.5; 3], [a.1, c.1, d.1]);
            b.tri([a.0 - nn, d.0 - nn, c.0 - nn], [0.5; 3], [a.1, d.1, c.1]);
        };
        for i in 1..corners.len() - 1 {
            panel(corners[0], corners[i], corners[i + 1]);
        }
        panel((wr, one(ww)), (ft, one(wf)), (el, one(we)));
        panel((el, one(we)), (ft, one(wf)), (flank, one(bp)));
        panel((el, one(we)), (flank, one(bp)), (sh, one(ws)));
        // A short leg and a clawed foot.
        b.part = area("body");
        limb(
            &mut b,
            &[
                (th, 0.14 * bd, 0.14 * bd, wt),
                (th.lerp(ft, 0.5), 0.08 * bd, 0.08 * bd, wt),
                (ft, 0.06 * bd, 0.06 * bd, wf),
            ],
            6,
        );
        b.part = area("claws");
        for spread in [-0.07f32, 0.0, 0.07] {
            cone(&mut b, ft, ft + Vec3::new(spread, -0.2, 0.12), 0.03, wf);
        }
    }

    let coats = paint(&b);
    finish(b, bones, sp.s, painter, None, &coats)
}

fn paint(b: &Build) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let mut shade = 1.0;
        let name = match super::AREAS[part] {
            "body" | "head" | "ears" | "jaw" => "fur",
            "belly" => {
                shade = 1.25;
                "fur"
            }
            "ruff" => {
                shade = 1.12;
                "fur"
            }
            "muzzle" => {
                shade = 0.85;
                "fur"
            }
            "nose" => {
                shade = 0.7;
                "wings"
            }
            "skin" => {
                shade = 0.6;
                "wings"
            }
            "wingbone" => {
                shade = 0.7;
                "wings"
            }
            "pupils" => "dark",
            a => a,
        };
        coats[t] = Some(Coat::of(name, shade));
    }
    coats
}
