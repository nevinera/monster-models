//! SPIKE: dragons on the new bodies: a deep chest and a rump that cover thighs ending inside
//! them, a thick neck curving up to a long wedge of a head under a heavy brow, horns swept back,
//! a tail tapering to a spade or a sting, a ridge of spines down the back, and wings: an arm to
//! the wrist, three long fingers, and skin between them scalloped toward the wrist and back to
//! the flank.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::strider::limb;
use super::{Coat, Pupil, area, chain, cone, eye, finish, pyramid, v};

/// A ring of a body: its centre, half width, half depth, and its two bones and their shares.
pub type Ring = (Vec3, f32, f32, [(String, f32); 2]);

/// What a dragon is shaped like, from its species.
pub struct DragonShape {
    /// The trunk rump to chest.
    pub trunk: Vec<Ring>,
    /// Where the snout points.
    pub face: Vec3,
    /// Up for the back, tipped with the body.
    pub lifted: Vec3,
    /// The wing's finger tips and where its skin meets the flank, on the left.
    pub fingers: [Vec3; 3],
    pub flank: Vec3,
    pub four: bool,
    /// Whether it has wings: a hydra hasn't.
    pub wings: bool,
    pub horns: String,
    pub tip: String,
    pub neck: f32,
    /// How thick its neck is against a dragon's: a hydra's are thinner.
    pub neck_girth: f32,
    pub build: f32,
    pub limb: f32,
    pub big: f32,
    pub s: f64,
}

pub fn mesh(sp: &DragonShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up) = (Vec3::X, Vec3::Y);
    // Heavy: a big body, a big head and thick limbs.
    let (body_k, head_k, limb_k) = (1.6, 1.75, 1.85);
    let bd = sp.build * body_k;
    let lm = sp.limb * sp.build * limb_k;
    let big = sp.big * head_k;

    // The trunk, rump to chest, rounded off at the rump.
    b.part = area("body");
    let trunk: Vec<(Vec3, f32, f32, u16)> = sp
        .trunk
        .iter()
        .map(|(c, rx, rz, bn)| {
            (
                *c,
                rx * bd,
                rz * bd,
                if bn[1].1 > bn[0].1 {
                    ix(&bn[1].0)
                } else {
                    ix(&bn[0].0)
                },
            )
        })
        .collect();
    limb(&mut b, &trunk, 14);
    let rump = trunk[0];
    b.ball(
        rump.0,
        Vec3::new(rump.1, rump.2, rump.1),
        0.0,
        [0.5; 3],
        rump.3,
        12,
    );

    // The neck, up along its bones to the back of the head.
    let thick = sp.neck.powf(0.3);
    let names = ["spine_03", "neck_01", "neck_02", "neck_03", "head"];
    let dir = (at("spine_03") - at("spine_02")).normalize();
    let neck: Vec<(Vec3, f32, f32, u16)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let p = if i > 0 { at(n) } else { at(n) - dir * 0.3 };
            let r = [0.85, 0.66, 0.52, 0.42, 0.36][i] * bd * thick * if i > 0 { sp.neck_girth } else { 1.0 };
            (p, r, r * 1.05, ix(n))
        })
        .collect();
    limb(&mut b, &neck, 12);

    // The head: a broad flat skull, wider than deep, cheeks swelling at the jaw's hinge, and a
    // short blunt snout, square at the end, nostrils raised on top of it.
    let head = at("head");
    let face = sp.face.normalize();
    let side_v = face.cross(up).normalize() * -1.0;
    let top = face.cross(side_v).normalize();
    let hp = |sx: f32, dy: f32, dz: f32| head + (side_v * sx + top * dy + face * dz) * big;
    let (bh, bj) = (ix("head"), ix("jaw"));
    b.part = area("head");
    b.tube(
        hp(0.0, 0.06, -0.38),
        hp(0.0, -0.04, 1.42),
        side_v,
        14,
        &[0.0, 0.06, 0.16, 0.3, 0.5, 0.7, 0.86, 0.95, 1.0],
        move |f| {
            let w = if f < 0.16 {
                0.3 + 0.22 * (f / 0.16).sqrt()
            } else {
                0.52 - 0.2 * ((f - 0.16) / 0.84).powf(0.8)
            };
            let d = if f < 0.16 {
                0.24 + 0.12 * (f / 0.16).sqrt()
            } else {
                0.36 - 0.17 * ((f - 0.16) / 0.84).powf(0.7)
            };
            let end = if f > 0.9 {
                (1.0 - ((f - 0.9) / 0.1).powi(2)).max(0.0).sqrt().max(0.35)
            } else {
                1.0
            };
            (w * big * end, d * big * end)
        },
        |_| [0.5; 3],
        move |_| one(bh),
        true,
    );
    b.part = area("jaw");
    b.tube(
        hp(0.0, -0.22, -0.1),
        hp(0.0, -0.28, 1.3),
        side_v,
        12,
        &[0.0, 0.2, 0.5, 0.8, 1.0],
        move |f| ((0.46 - 0.18 * f) * big, (0.16 - 0.06 * f) * big),
        |_| [0.5; 3],
        move |_| one(bj),
        true,
    );
    let horns: &[[f32; 4]] = match sp.horns.as_str() {
        "swept" => &[
            [0.22, 0.3, -0.05, 0.15],
            [0.36, 0.55, -0.6, 0.1],
            [0.42, 0.68, -1.25, 0.06],
            [0.4, 0.82, -1.7, 0.01],
        ],
        "short" => &[
            [0.2, 0.28, -0.05, 0.12],
            [0.3, 0.45, -0.45, 0.07],
            [0.33, 0.55, -0.8, 0.01],
        ],
        _ => &[],
    };
    for s3 in [-1.0f32, 1.0] {
        // A slit eye on the side under a heavy brow ridge that runs back to the horns.
        eye(
            &mut b,
            hp(s3 * 0.44, 0.14, 0.3),
            side_v * s3 + top * 0.2 + face * 0.45,
            0.12 * big,
            Pupil::Slit,
            0.0,
            bh,
            bh,
        );
        b.part = area("head");
        b.egg(
            hp(s3 * 0.38, 0.27, 0.22),
            Vec3::new(0.16, 0.08, 0.34) * big,
            side_v,
            top,
            0.0,
            [0.5; 3],
            bh,
            10,
        );
        // Cheeks at the hinge, and jowl spikes off them.
        b.egg(
            hp(s3 * 0.42, -0.14, -0.02),
            Vec3::new(0.18, 0.22, 0.3) * big,
            side_v,
            top,
            0.0,
            [0.5; 3],
            bj,
            10,
        );
        b.part = area("horns");
        for (dy, k) in [(-0.06f32, 1.0f32), (-0.24, 0.75)] {
            let base = hp(s3 * 0.5, dy, -0.08);
            pyramid(
                &mut b,
                base,
                base + (side_v * s3 * 0.5 - face + top * 0.15).normalize() * (0.32 * k * big),
                face,
                0.08 * k * big,
                0.04 * k * big,
                bj,
            );
        }
        // Nostrils raised on top of the snout's end.
        b.part = area("head");
        b.egg(
            hp(s3 * 0.15, 0.12, 1.24),
            Vec3::new(0.09, 0.07, 0.13) * big,
            side_v,
            top,
            0.0,
            [0.5; 3],
            bh,
            8,
        );
        b.part = area("dark");
        b.egg(
            hp(s3 * 0.17, 0.16, 1.32),
            Vec3::new(0.035, 0.025, 0.04) * big,
            side_v,
            top,
            0.0,
            [0.5; 3],
            bh,
            6,
        );
        b.part = area("teeth");
        for dz in [0.45f32, 0.75, 1.0, 1.22] {
            let wx = 0.4 - 0.13 * dz;
            cone(
                &mut b,
                hp(s3 * wx, -0.12, dz),
                hp(s3 * wx, -0.28, dz + 0.03),
                0.045 * big,
                bh,
            );
        }
        if !horns.is_empty() {
            b.part = area("horns");
            let pts: Vec<Vec3> = horns.iter().map(|&[hx, dy, dz, _]| hp(s3 * hx, dy, dz)).collect();
            chain(
                &mut b,
                &pts,
                horns[0][3] * big,
                horns[horns.len() - 1][3] * big,
                bh,
            );
        }
    }

    // Spines down the back of the neck, the back and the tail.
    let back_up = (sp.lifted - sp.face * 0.0).normalize();
    b.part = area("horns");
    for (c, _, rz, bn) in trunk.iter().skip(1).take(5) {
        let base = *c + back_up * (rz * 0.9);
        pyramid(
            &mut b,
            base,
            base + (back_up - dir * 0.5).normalize() * 0.55,
            dir,
            0.18,
            0.05,
            *bn,
        );
    }
    for (i, n) in ["neck_01", "neck_02", "neck_03"].iter().enumerate() {
        let base = at(n) + Vec3::new(0.0, (0.4 - i as f32 * 0.06) * bd * thick, -0.12);
        let size = 0.45 - i as f32 * 0.07;
        pyramid(
            &mut b,
            base,
            base + Vec3::new(0.0, 0.7, -0.7).normalize() * size,
            Vec3::Z,
            0.15 * size / 0.45,
            0.04,
            ix(n),
        );
    }

    // The tail, thick at the root and tapering along its bones.
    let tails = [
        "tail_01", "tail_02", "tail_03", "tail_04", "tail_05", "tail_06", "tail_end",
    ];
    let radii = [0.72, 0.56, 0.42, 0.3, 0.2, 0.12, 0.05];
    let mut tail: Vec<(Vec3, f32, f32, u16)> = vec![(
        rump.0 + (at("tail_01") - rump.0) * 0.3,
        rump.1 * 0.75,
        rump.2 * 0.75,
        ix("pelvis"),
    )];
    tail.extend(tails.iter().enumerate().map(|(i, n)| {
        let bone = ix(tails[i.min(5)]);
        (at(n), radii[i] * bd, radii[i] * bd * 1.05, bone)
    }));
    b.part = area("body");
    limb(&mut b, &tail, 10);
    b.part = area("horns");
    for i in 0..5 {
        let base = at(tails[i]) + up * (radii[i] * bd * 0.9);
        let size = 0.42 - i as f32 * 0.06;
        pyramid(
            &mut b,
            base,
            base + Vec3::new(0.0, 0.8, -0.6).normalize() * size,
            Vec3::Z,
            0.14 * size / 0.42,
            0.04,
            ix(tails[i]),
        );
    }
    let end = at("tail_end");
    let forth = (end - at("tail_06")).normalize();
    let b6 = ix("tail_06");
    if sp.tip == "spade" {
        // A flat spade, thick enough to read from the side.
        b.part = area("horns");
        b.egg(
            end + forth * 0.35,
            Vec3::new(0.42, 0.06, 0.48),
            x,
            up,
            0.3,
            [0.5; 3],
            b6,
            10,
        );
    } else {
        b.part = area("horns");
        chain(
            &mut b,
            &[
                end - forth * 0.1,
                end + forth * 0.5 + up * 0.15,
                end + forth * 0.8 + up * 0.45,
            ],
            0.16,
            0.01,
            b6,
        );
    }

    // Legs: thighs round at the top, set into the flank, then the shin, foot and claws.
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let n = |name: &str| format!("{name}_{side}");
        let claws = |b: &mut Build, base: Vec3, bone: u16| {
            b.part = area("horns");
            for spread in [-0.18f32, 0.0, 0.18] {
                cone(
                    b,
                    base + Vec3::new(spread + s3 * 0.04, 0.05, 0.12),
                    base + Vec3::new(spread * 1.4 + s3 * 0.06, 0.0, 0.55),
                    0.08 * lm,
                    bone,
                );
            }
        };
        if sp.four {
            let (ua, la, ha) = (n("upperarm"), n("lowerarm"), n("hand"));
            let (pa, pl, ph) = (at(&ua), at(&la), at(&ha));
            b.part = area("body");
            limb(
                &mut b,
                &[
                    (
                        pa + Vec3::new(-s3 * 0.3, 0.45, 0.0),
                        0.5 * lm,
                        0.56 * lm,
                        ix("spine_03"),
                    ),
                    (pa, 0.46 * lm, 0.5 * lm, ix(&ua)),
                    (pl, 0.34 * lm, 0.36 * lm, ix(&la)),
                    (ph, 0.28 * lm, 0.26 * lm, ix(&ha)),
                    (ph + Vec3::new(0.0, -0.15, 0.25), 0.26 * lm, 0.2 * lm, ix(&ha)),
                ],
                10,
            );
            claws(&mut b, ph + Vec3::new(0.0, -0.3, 0.2), ix(&ha));
        }
        let heavy = if sp.four { 1.0 } else { 1.2 };
        let (th, ca, fo, ba) = (n("thigh"), n("calf"), n("foot"), n("ball"));
        let (pt, pc, pf, pb) = (at(&th), at(&ca), at(&fo), at(&ba));
        b.part = area("body");
        b.tube(
            pt + Vec3::new(-s3 * 0.2, 0.5, -0.05),
            pc,
            x,
            12,
            &[0.0, 0.1, 0.3, 0.6, 1.0],
            move |f| {
                let r = lm * heavy * (0.7 - 0.38 * f.powf(1.1)) * (0.6 + 0.4 * (f * 5.0).min(1.0).sqrt());
                (r * 0.9, r * 1.1)
            },
            |_| [0.5; 3],
            {
                let (bp, bt, bc) = (ix("pelvis"), ix(&th), ix(&ca));
                move |f| {
                    if f < 0.2 {
                        two(bp, bt, 0.6)
                    } else if f > 0.85 {
                        two(bt, bc, 0.5)
                    } else {
                        one(bt)
                    }
                }
            },
            true,
        );
        limb(
            &mut b,
            &[
                (pc, 0.36 * lm * heavy, 0.38 * lm * heavy, ix(&ca)),
                (pf, 0.27 * lm * heavy, 0.27 * lm * heavy, ix(&fo)),
                (pb, 0.24 * lm * heavy, 0.18 * lm * heavy, ix(&ba)),
            ],
            10,
        );
        claws(&mut b, pb + Vec3::new(0.0, -0.08, 0.05), ix(&ba));

        if !sp.wings {
            continue;
        }
        // The wing.
        let (sh, el, wr) = (at(&n("wing_01")), at(&n("wing_02")), at(&n("wing_03")));
        let (ws, we, ww, wf) = (
            ix(&n("wing_01")),
            ix(&n("wing_02")),
            ix(&n("wing_03")),
            ix("spine_01"),
        );
        let flip = |p: Vec3| Vec3::new(p.x * s3, p.y, p.z);
        // Longer fingers for a heavier body, so the wings still carry it.
        let reach = 1.1 * body_k.sqrt();
        let tips = sp.fingers.map(|f| wr + flip(f) * reach);
        let flank = flip(sp.flank);
        b.part = area("body");
        limb(
            &mut b,
            &[
                (sh + Vec3::new(-s3 * 0.3, -0.25, 0.0), 0.32 * lm, 0.32 * lm, ws),
                (sh, 0.27 * lm, 0.27 * lm, ws),
                (el, 0.19 * lm, 0.19 * lm, we),
                (wr, 0.13 * lm, 0.13 * lm, ww),
            ],
            8,
        );
        // The fingers, the back ones partly on the elbow: that changes nothing spread, but
        // as the wrist folds they swing in less than the leading one, and the fan closes up.
        let hold = [1.0f32, 1.0, 1.0];
        let finger = |i: usize| two(ww, we, hold[i]);
        b.part = area("wingbone");
        for (i, f) in tips.iter().enumerate() {
            let (r0, r1) = (0.1 * lm, 0.015);
            let fs = finger(i);
            let mid = wr.lerp(*f, 0.5);
            b.tube(
                wr,
                mid,
                Vec3::Y,
                6,
                &[0.0, 1.0],
                move |t| {
                    let r = r0 + (r1 - r0) * 0.5 * t;
                    (r, r)
                },
                |_| [0.5; 3],
                move |t| two(ww, we, 1.0 - (1.0 - hold[i]) * 0.5 * t),
                false,
            );
            b.tube(
                mid,
                *f,
                Vec3::Y,
                6,
                &[0.0, 1.0],
                move |t| {
                    let r = r0 + (r1 - r0) * (0.5 + 0.5 * t);
                    (r, r)
                },
                |_| [0.5; 3],
                move |t| {
                    if t > 0.99 {
                        fs
                    } else {
                        two(ww, we, 1.0 - (1.0 - hold[i]) * (0.5 + 0.5 * t))
                    }
                },
                true,
            );
        }
        b.part = area("horns");
        cone(&mut b, wr, wr + flip(Vec3::new(0.05, 0.3, 0.38)), 0.08, ww);
        // The skin, each edge between tips sagging toward the wrist.
        let mut corners: Vec<(Vec3, Skin)> = vec![(wr, one(ww))];
        for i in 0..3 {
            corners.push((tips[i], finger(i)));
            let (next, toward, sk) = if i < 2 {
                (tips[i + 1], wr, two(ww, we, (hold[i] + hold[i + 1]) / 2.0))
            } else {
                (flank, wr.lerp(el, 0.5), two(ww, we, 0.15))
            };
            corners.push((tips[i].lerp(next, 0.5).lerp(toward, 0.14), sk));
        }
        corners.push((flank, one(wf)));
        b.part = area("wings");
        let mut panel = |a: (Vec3, Skin), c: (Vec3, Skin), d: (Vec3, Skin)| {
            // Both faces, each lifted a hair off the other along its own side, so neither
            // fights the other for the same pixels.
            let n = (c.0 - a.0).cross(d.0 - a.0).normalize_or_zero() * 0.012;
            b.tri([a.0 + n, c.0 + n, d.0 + n], [0.5; 3], [a.1, c.1, d.1]);
            b.tri([a.0 - n, d.0 - n, c.0 - n], [0.5; 3], [a.1, d.1, c.1]);
        };
        for i in 1..corners.len() - 1 {
            panel(corners[0], corners[i], corners[i + 1]);
        }
        panel((wr, one(ww)), (flank, one(wf)), (el, one(we)));
        panel((el, one(we)), (flank, one(wf)), (sh, one(ws)));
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
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let mut shade = 1.0;
        let name = match super::AREAS[part] {
            "body" | "head" if n.y < -0.5 => "belly",
            "body" | "head" => "scales",
            "jaw" if n.y < 0.0 => "belly",
            "jaw" => "scales",
            "wingbone" => {
                shade = 0.8;
                "scales"
            }
            "wings" => {
                shade = 1.25;
                "scales"
            }
            "pupils" => "dark",
            a => a,
        };
        coats[t] = Some(Coat::of(name, shade));
    }
    coats
}
