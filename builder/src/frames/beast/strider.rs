//! SPIKE: striders on the new bodies: a deep body held level, a big rounded rump over thighs
//! that end inside it, a thick tail tapering behind, a neck curving up to the head. A tyrant's
//! head is deep and boxy with a heavy brow; a raptor's long and low, a crest along it and a
//! sickle claw on each foot; a feathered runner is a round fluffy body on long bare legs, with a
//! small head, big eyes and a flat beak.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, one, two};
use super::{Added, Coat, Pupil, area, chain, cone, eye, finish, pyramid, v};

/// What a strider is shaped like, from its species.
pub struct StriderShape {
    pub fat: f32,
    pub hip: f32,
    pub head: f32,
    pub skull: f32,
    pub build: f32,
    pub big: f32,
    pub arms: f32,
    pub beak: bool,
    pub feathered: bool,
    pub sickle: bool,
    pub crest: bool,
    pub stripes: bool,
    pub height: f32,
}

/// A tube through `points`, each with its radius across and up and the bone it follows; the
/// stretch between two points follows the first, shared half and half at the joints.
pub(super) fn limb(b: &mut Build, points: &[(Vec3, f32, f32, u16)], sides: usize) {
    for (i, w) in points.windows(2).enumerate() {
        let ((a, wa, da, ba), (z, wz, dz, bz)) = (w[0], w[1]);
        let prev = if i > 0 { points[i - 1].3 } else { ba };
        let dir = (z - a).normalize_or(Vec3::Z);
        let side = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
        b.tube(
            a,
            z,
            side,
            sides,
            &[0.0, 0.5, 1.0],
            move |f| (wa + (wz - wa) * f, da + (dz - da) * f),
            |_| [0.5; 3],
            move |f| {
                if f < 0.5 {
                    two(ba, prev, 0.5 + f)
                } else {
                    two(ba, bz, 1.5 - f)
                }
            },
            false,
        );
        if i + 1 < points.len() - 1 {
            b.ball(z, Vec3::new(wz, dz, wz.min(dz)), 0.0, [0.5; 3], bz, sides);
        }
    }
}

pub fn mesh(sp: &StriderShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // Lean: its body, head and legs at their species' own sizes.
    let (body_k, head_k, leg_k) = (0.95, 1.0, 1.0);
    let w = sp.fat * sp.build * body_k * if sp.feathered { 1.0 } else { 0.85 };
    let feathered = sp.feathered;
    let (p, c, n, h) = (at("pelvis"), at("spine_01"), at("neck"), at("head"));
    let (bp, bc, bn, bh, bj) = (ix("pelvis"), ix("spine_01"), ix("neck"), ix("head"), ix("jaw"));
    let tails: Vec<(Vec3, u16)> = ["tail_01", "tail_02", "tail_03", "tail_04"]
        .iter()
        .map(|t| (at(t), ix(t)))
        .collect();
    // The tail runs on past its last joint, a long taper; a feathered one ends short.
    let seg = (tails[3].0.z - tails[2].0.z).abs();
    let tip = tails[3].0 + Vec3::new(0.0, -0.08, -seg * if feathered { 1.0 } else { 2.2 });

    // The body, tail tip to the base of the neck: a big round rump, a deep chest.
    b.part = area("body");
    let deep = if feathered { 1.0 } else { 1.12 };
    let fe = |a: f32, z: f32| if feathered { a } else { z };
    let body: Vec<(Vec3, f32, f32, u16)> = vec![
        (tip, 0.03 * w, 0.03 * w, tails[3].1),
        (tails[3].0, fe(0.18, 0.24) * w, fe(0.18, 0.27) * w, tails[3].1),
        (tails[2].0, fe(0.35, 0.42) * w, fe(0.35, 0.48) * w, tails[2].1),
        (tails[1].0, fe(0.6, 0.62) * w, fe(0.6, 0.7) * w, tails[1].1),
        (tails[0].0, fe(0.92, 0.86) * w, fe(0.95, 0.95) * w, tails[0].1),
        (p + Vec3::new(0.0, 0.02, -0.05), 1.02 * w, 1.05 * w * deep, bp),
        (p.lerp(c, 0.55), 1.0 * w, 1.08 * w * deep, bc),
        (c, 0.9 * w, 1.02 * w * deep, bc),
        (c.lerp(n, 0.7), fe(0.6, 0.66) * w, fe(0.6, 0.78) * w, bn),
    ];
    limb(&mut b, &body, 14);
    // Rounded off at the chest.
    b.ball(
        c.lerp(n, 0.45),
        Vec3::new(0.78 * w, 0.9 * w * deep, 0.7 * w),
        0.0,
        [0.5; 3],
        bc,
        14,
    );

    // The neck, curving up and forward to the back of the head.
    let k = sp.skull * sp.big * head_k;
    let l = sp.head * sp.big * head_k;
    let nr = if sp.beak { 0.16 } else { 0.42 };
    let neck_top = h + Vec3::new(0.0, 0.0, -k * 0.35);
    let bend = n.lerp(neck_top, 0.5) + Vec3::new(0.0, 0.0, -0.12 * (neck_top - n).length());
    b.part = area("body");
    limb(
        &mut b,
        &[
            (c.lerp(n, 0.55), 0.62 * w, 0.7 * w, bc),
            (bend, w * nr * 1.25, w * nr * 1.35, bn),
            (neck_top, (w * nr).max(k * 0.6), (w * nr).max(k * 0.62), bh),
        ],
        12,
    );

    if sp.beak {
        // A small round head, big eyes, a flat beak.
        b.part = area("head");
        b.egg(
            h,
            Vec3::new(k * 1.05, k * 0.95, k * 1.15),
            x,
            up,
            0.1,
            [0.5; 3],
            bh,
            12,
        );
        b.part = area("claws");
        b.tube(
            h + fwd * (k * 0.7) + up * (k * 0.05),
            h + fwd * (l * 2.1) + up * (-0.15 * k),
            x,
            8,
            &[0.0, 0.5, 0.85, 1.0],
            move |f| {
                let r = (1.0 - f.powf(1.5)).max(0.06);
                (k * 0.55 * r, k * 0.22 * r)
            },
            |_| [0.5; 3],
            move |_| one(bh),
            true,
        );
        b.tube(
            h + fwd * (k * 0.6) - up * (k * 0.25),
            h + fwd * (l * 1.9) - up * (k * 0.3),
            x,
            8,
            &[0.0, 0.6, 1.0],
            move |f| {
                let r = (1.0 - f.powf(1.4)).max(0.06);
                (k * 0.45 * r, k * 0.12 * r)
            },
            |_| [0.5; 3],
            move |_| one(bj),
            true,
        );
        for s3 in [-1.0f32, 1.0] {
            eye(
                &mut b,
                h + Vec3::new(s3 * k * 0.82, k * 0.2, k * 0.35),
                Vec3::new(s3, 0.25, 0.45),
                k * 0.42,
                Pupil::Round,
                0.0,
                bh,
                bh,
            );
        }
        // A tuft at the crown.
        b.part = area("markings");
        for s3 in [-1.0f32, 0.0, 1.0] {
            pyramid(
                &mut b,
                h + Vec3::new(s3 * k * 0.3, k * 0.75, -k * 0.1),
                h + Vec3::new(s3 * k * 0.8, k * 1.6, -k * 1.4),
                x,
                0.12 * k,
                0.04 * k,
                bh,
            );
        }
    } else {
        // The skull: deep behind, tapering to a blunt snout, its brow heavy over the eyes.
        let tyrant = sp.skull > 0.4;
        let reach = if tyrant { 0.82 } else { 1.02 };
        let back = h + Vec3::new(0.0, k * 0.08, -l * 0.28);
        let snout = h + Vec3::new(0.0, -k * 0.2, l * reach);
        b.part = area("head");
        b.tube(
            back,
            snout,
            x,
            12,
            &[0.0, 0.08, 0.22, 0.45, 0.7, 0.88, 0.96, 1.0],
            move |f| {
                let wide = if f < 0.2 {
                    0.62 + 0.28 * (f / 0.2).sqrt()
                } else {
                    0.9 - 0.48 * ((f - 0.2) / 0.8).powf(0.9)
                };
                let tall = if f < 0.2 {
                    0.7 + 0.3 * (f / 0.2).sqrt()
                } else {
                    1.0 - 0.6 * ((f - 0.2) / 0.8).powf(0.75)
                };
                let end = if f > 0.86 {
                    (1.0 - ((f - 0.86) / 0.14).powi(2)).max(0.0).sqrt().max(0.15)
                } else {
                    1.0
                };
                let t = if tyrant { 1.0 } else { 0.85 };
                // A tyrant's skull is deep and boxy.
                let deep = if tyrant { 1.0 } else { 0.62 };
                (wide * k * t * end, tall * k * deep * end)
            },
            |_| [0.5; 3],
            move |_| one(bh),
            true,
        );
        // The jaw under it.
        b.part = area("jaw");
        b.tube(
            h + Vec3::new(0.0, -k * if tyrant { 0.75 } else { 0.5 }, -l * 0.08),
            h + Vec3::new(0.0, -k * if tyrant { 0.75 } else { 0.55 }, l * (reach - 0.1)),
            x,
            10,
            &[0.0, 0.3, 0.7, 1.0],
            move |f| {
                let wide = 0.72 - 0.38 * f.powf(1.2);
                (wide * k, k * if tyrant { 0.42 } else { 0.22 } * (1.0 - 0.4 * f))
            },
            |_| [0.5; 3],
            move |_| one(bj),
            true,
        );
        // Teeth down the upper jaw.
        let count = (4.0 + 3.0 * sp.head).round() as usize;
        b.part = area("teeth");
        for s3 in [-1.0f32, 1.0] {
            for i in 0..count {
                let z = 0.2 + 0.72 * i as f32 / count as f32;
                let half = (0.82 - 0.5 * z).max(0.25);
                let z = z * reach;
                let top = h + Vec3::new(
                    s3 * half * k,
                    -k * if tyrant { 0.55 + 0.1 * z } else { 0.28 + 0.18 * z },
                    z * l,
                );
                cone(&mut b, top, top - up * (0.2 * k), 0.06 * k, bh);
            }
            // Eyes high under a heavy brow, set a little forward.
            let ec = if tyrant {
                h + Vec3::new(s3 * k * 0.8, k * 0.5, l * 0.02)
            } else {
                h + Vec3::new(s3 * k * 0.66, k * 0.32, l * 0.06)
            };
            eye(
                &mut b,
                ec,
                Vec3::new(s3, 0.2, 0.35),
                k * 0.2,
                Pupil::Slit,
                0.0,
                bh,
                bh,
            );
            b.part = area("head");
            let brow = if tyrant {
                h + Vec3::new(s3 * k * 0.66, k * 0.8, l * 0.0)
            } else {
                h + Vec3::new(s3 * k * 0.52, k * 0.55, l * 0.04)
            };
            b.egg(
                brow,
                Vec3::new(0.22 * k, 0.11 * k, 0.3 * k),
                x,
                up,
                0.0,
                [0.5; 3],
                bh,
                8,
            );
            b.part = area("dark");
            b.egg(
                snout + Vec3::new(s3 * k * 0.18, k * 0.22, -l * 0.04),
                Vec3::splat(0.05 * k),
                x,
                up,
                0.0,
                [0.5; 3],
                bh,
                4,
            );
            b.part = area("teeth");
        }
        if sp.crest {
            // A row of feathers down the head and neck.
            b.part = area("markings");
            for i in 0..6 {
                let f = i as f32 / 5.0;
                let base = back.lerp(h + Vec3::new(0.0, k * 0.5, l * 0.25), 1.0 - f) + up * (k * 0.45);
                let base = if i == 5 { neck_top + up * (k * 0.5) } else { base };
                pyramid(
                    &mut b,
                    base,
                    base + Vec3::new(0.0, k * (0.75 - 0.08 * i as f32), -k * 0.8),
                    x,
                    0.05 * k,
                    0.22 * k,
                    bh,
                );
            }
        }
    }

    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let bnm = |name: &str| ix(&format!("{name}_{side}"));
        let atn = |name: &str| at(&format!("{name}_{side}"));
        if sp.arms > 0.0 {
            // A short arm and a clawed hand.
            let (a, hd) = (atn("arm"), atn("hand"));
            let r = 0.11 * w / 0.36 * sp.arms.max(0.4);
            b.part = area("body");
            limb(
                &mut b,
                &[
                    (
                        a - Vec3::new(s3 * 0.1 * w, 0.0, 0.0),
                        r * 1.3,
                        r * 1.3,
                        bnm("arm"),
                    ),
                    (a.lerp(hd, 0.5), r, r, bnm("arm")),
                    (hd, r * 0.8, r * 0.8, bnm("hand")),
                ],
                8,
            );
            b.part = area("claws");
            for spread in [-0.06f32, 0.06] {
                cone(
                    &mut b,
                    hd,
                    hd + Vec3::new(s3 * spread, -0.1 * sp.arms, 0.22 * sp.arms),
                    r * 0.45,
                    bnm("hand"),
                );
            }
        } else if feathered {
            // A short wing folded flat against each flank, in the body's color.
            b.part = area("body");
            let fold = (up * 0.35 - fwd).normalize();
            b.egg(
                c.lerp(p, 0.35) + Vec3::new(s3 * w * 0.86, w * 0.12, 0.0),
                Vec3::new(0.14 * w, 0.42 * w, 0.8 * w),
                x,
                fold.cross(x).normalize() * -1.0,
                0.25,
                [0.5; 3],
                bc,
                10,
            );
        }
        // A leg: a great drumstick thigh from inside the hip to the knee, the shin back to the
        // ankle, the long foot to the toes.
        let (t, kn, an, ft) = (atn("thigh"), atn("shin"), atn("ankle"), atn("foot"));
        let (bt, bs, ba, bf) = (bnm("thigh"), bnm("shin"), bnm("ankle"), bnm("foot"));
        let lr = if feathered { 0.5 } else { 1.3 } * leg_k;
        let ww = w;
        b.part = area("body");
        // The thigh hangs on the flank, its top rounded into the body.
        let flank = Vec3::new(s3 * (w * 0.62 - t.x * s3).max(0.0), 0.0, 0.0);
        let hip_in = t + flank + Vec3::new(0.0, 0.3 * w, -0.05);
        let knee = kn + flank * 0.5;
        b.tube(
            hip_in,
            knee,
            x,
            12,
            &[0.0, 0.08, 0.25, 0.5, 0.75, 1.0],
            move |f| {
                // Round and full at the top, narrowing to the knee.
                let r = ww * lr * (0.6 - 0.34 * f.powf(1.2)) * (0.55 + 0.45 * (f * 5.0).min(1.0).sqrt());
                (r * 0.85, r * 1.15)
            },
            |_| [0.5; 3],
            move |f| {
                if f < 0.2 {
                    two(bp, bt, 0.6)
                } else if f > 0.85 {
                    two(bt, bs, 0.5)
                } else {
                    one(bt)
                }
            },
            true,
        );
        let lower = if feathered { "shins" } else { "body" };
        b.part = area(lower);
        let leg_r = if feathered { 0.55 * leg_k } else { lr };
        b.ball(knee, Vec3::splat(0.26 * w * leg_r), 0.0, [0.5; 3], bs, 8);
        limb(
            &mut b,
            &[
                (knee, 0.25 * w * leg_r, 0.25 * w * leg_r, bs),
                (an, 0.15 * w * leg_r, 0.15 * w * leg_r, ba),
                (ft, 0.13 * w * leg_r, 0.11 * w * leg_r, bf),
            ],
            8,
        );
        let toe_len = sp.hip * 0.28;
        for [tx, tz] in [[0.38f32, 0.85], [0.0, 1.0], [-0.38, 0.85]] {
            let toe = ft + Vec3::new(tx * toe_len * 0.6, -0.02, tz * toe_len);
            b.part = area(lower);
            limb(
                &mut b,
                &[
                    (ft, 0.09 * w * leg_r, 0.07 * w * leg_r, bf),
                    (toe, 0.06 * w * leg_r, 0.05 * w * leg_r, bf),
                ],
                6,
            );
            b.part = area("claws");
            cone(
                &mut b,
                toe,
                toe + Vec3::new(0.0, -0.03, 0.08 * sp.hip),
                0.05 * w * leg_r,
                bf,
            );
        }
        if sp.sickle {
            b.part = area("claws");
            let root = ft + Vec3::new(s3 * 0.05, 0.06, toe_len * 0.3);
            chain(
                &mut b,
                &[
                    root,
                    root + Vec3::new(0.0, 0.16, 0.1),
                    root + Vec3::new(0.0, 0.1, 0.28),
                ],
                0.07 * w * leg_r.max(0.6),
                0.01,
                bf,
            );
        }
    }

    if feathered {
        // A plume of tail feathers.
        b.part = area("markings");
        for (s3, lift) in [
            (-0.6f32, 0.1f32),
            (0.0, 0.25),
            (0.6, 0.1),
            (-0.3, 0.45),
            (0.3, 0.45),
        ] {
            let base = tails[0].0 + Vec3::new(s3 * 0.3 * w, 0.3 * w, 0.0);
            pyramid(
                &mut b,
                base,
                base + Vec3::new(s3 * 0.5 * w, (0.3 + lift) * w, -1.1 * w),
                x,
                0.28 * w,
                0.06 * w,
                tails[0].1,
            );
        }
    }

    let top = b.corners.iter().fold(0.0f32, |m, p| m.max(p.y));
    let s = f64::from(sp.height / top.max(0.01));
    let coats = paint(&b, sp);
    finish(b, bones, s, painter, None, &coats)
}

fn paint(b: &Build, sp: &StriderShape) -> Vec<Option<Coat>> {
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
            "body" | "head" if n.y < -0.45 => {
                if sp.feathered {
                    "markings"
                } else {
                    shade = 1.35;
                    "hide"
                }
            }
            "body" | "head" => "hide",
            "jaw" => {
                shade = 1.35;
                "hide"
            }
            "shins" => "claws",
            "pupils" => "dark",
            a => a,
        };
        let mut coat = Coat::of(name, shade);
        // Stripes across the back and tail, the shader's, thinning down the flanks.
        if sp.stripes && super::AREAS[part] == "body" && name == "hide" {
            coat.added.push(Added {
                style: 8,
                area: "markings",
                tone: 1.0,
                scale: f64::from(sp.fat) * 0.55,
                a: 0.42,
                b: 0.0,
                seed: 17.0,
            });
        }
        coats[t] = Some(coat);
    }
    coats
}
