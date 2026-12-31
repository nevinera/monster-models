//! SPIKE: birds on the new bodies. An egg of a body, deepest at the breast, its neck flaring
//! into it; a round head with eyes at its sides and a beak of upper and lower halves; wings
//! built spread, as the clips fold them, flat panels with their primaries splayed at the tip;
//! a fan of tail feathers carrying on the back's line; and thin scaly shanks below the body's
//! feathers, three toes forward and one back.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, one, two};
use super::{Coat, Lift, Pupil, area, chain, cone, eye, finish, pyramid, v};

/// What a bird is shaped like, from its species.
pub struct BirdShape {
    pub tilt: f32,
    pub body: f32,
    pub fat: f32,
    pub neck: f32,
    pub span: f32,
    pub chord: f32,
    pub fingers: usize,
    pub beak: String,
    pub beak_length: f32,
    pub head: f32,
    pub flags: Vec<&'static str>,
}

impl BirdShape {
    fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

/// A bird's mesh on `bones` (at the frame's own size), grown by `s`.
pub fn mesh(sp: &BirdShape, painter: &Painter, bones: &[Bone], s: f64) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // How round its body is, its head's size, how far its belly hangs and its tail's length.
    let (round, head_k, drop, tail_k) = (1.0, 1.1, 0.15, 1.0);
    let d = Vec3::new(0.0, sp.tilt.sin(), sp.tilt.cos());
    // The way the belly faces: square to the body, downward.
    let belly_dir = Vec3::new(0.0, -sp.tilt.cos(), sp.tilt.sin());
    let (p, nk, h0) = (at("pelvis"), at("neck"), at("head"));
    // The head drawn lower on its neck, toward the breast, for a stubbier bird.
    let h = h0 + (nk - h0) * drop;
    let (bp, bc, bn, bh, bj) = (ix("pelvis"), ix("spine_01"), ix("neck"), ix("head"), ix("jaw"));
    let w = sp.fat * round;
    let len = sp.body;

    // The body: an egg from the rump to the breast, deepest a little ahead of its middle.
    // A penguin stands on its base: a pear, widest low down, its bottom just above its feet.
    let upright = sp.has("flipper");
    let mut rump = p - d * (len * 0.42);
    if upright {
        rump.y = w * 0.25;
    }
    let breast = p + d * (len * 0.95);
    b.part = area("body");
    b.tube(
        rump,
        breast,
        x,
        12,
        &[0.0, 0.05, 0.15, 0.3, 0.45, 0.62, 0.8, 0.92, 1.0],
        move |f| {
            let r = if upright {
                // Round at the base, swelling to its widest a third of the way up.
                let base = (f / 0.12).min(1.0).sqrt();
                base * (1.0 - 0.55 * ((f - 0.3).max(0.0) / 0.7).powf(1.4)) * 1.15
            } else {
                let r = (std::f32::consts::PI * f.powf(0.85)).sin().max(0.0).powf(0.6);
                r * (0.3 + 0.7 * f.min(0.6) / 0.6) + 0.04
            };
            (w * r, w * r * 0.98)
        },
        |_| [0.5; 3],
        move |f| {
            if f < 0.45 {
                one(bp)
            } else {
                two(bp, bc, ((0.9 - f) / 0.45).clamp(0.0, 1.0))
            }
        },
        true,
    );

    // The neck, wide where it meets the breast and narrowing to the head.
    let hr = 0.3 * sp.head * head_k;
    let bald = sp.has("bald");
    let white_head = sp.has("whiteHead");
    let neck_area = if white_head {
        "beak_belly"
    } else if bald {
        "bare"
    } else {
        "body"
    };
    let base = nk - d * (len * 0.08);
    let neck_r = if bald { hr * 0.4 } else { hr * 0.78 };
    b.part = area(if neck_area == "body" { "plumage" } else { "belly" });
    let wide = if bald { w * 0.4 } else { w * 0.72 };
    // It ends inside the head, so the head rounds out over it.
    let top = h - (h - base).normalize() * (hr * 0.35);
    b.tube(
        base,
        top,
        x,
        10,
        &[0.0, 0.3, 0.65, 1.0],
        move |f| {
            let r = wide + (neck_r - wide) * (1.0 - (1.0 - f) * (1.0 - f));
            (r, r)
        },
        |_| [0.5; 3],
        move |f| two(bn, bh, 1.0 - f),
        false,
    );
    if sp.has("ruff") {
        // A pale fluffy collar of down where the bare neck meets the body.
        b.part = area("ruff");
        let axis = (h - base).normalize();
        let at = base + (h - base) * 0.12;
        b.egg(
            at,
            Vec3::new(w * 0.72, w * 0.32, w * 0.68),
            x,
            axis,
            0.0,
            [0.5; 3],
            bn,
            10,
        );
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let out = x * a.cos() + axis.cross(x) * a.sin();
            b.egg(
                at + out * (w * 0.6) - axis * (w * 0.05),
                Vec3::splat(w * 0.2),
                x,
                axis,
                0.0,
                [0.5; 3],
                bn,
                6,
            );
        }
    }

    // The head, round; white or bare as the species has it.
    b.part = area(if white_head || bald { "belly" } else { "plumage" });
    if sp.has("disk") {
        b.part = area("plumage");
    }
    b.egg(
        h,
        Vec3::new(hr * 0.9, hr * 0.92, hr),
        x,
        up,
        0.0,
        [0.5; 3],
        bh,
        12,
    );
    let face = fwd;
    let owl = sp.has("disk");
    if owl {
        // A flat pale disc, rimmed darker, the eyes forward in it.
        let disc = h + face * (hr * 0.7);
        b.part = area("rim");
        b.egg(
            disc,
            Vec3::new(hr * 0.85, hr * 0.78, hr * 0.15),
            x,
            up,
            0.0,
            [0.5; 3],
            bh,
            12,
        );
        b.part = area("disc");
        for s3 in [-1.0f32, 1.0] {
            b.egg(
                disc + face * (hr * 0.06) + x * (s3 * hr * 0.36),
                Vec3::new(hr * 0.42, hr * 0.55, hr * 0.1),
                x,
                up,
                0.0,
                [0.5; 3],
                bh,
                12,
            );
        }
    }
    if sp.has("tufts") {
        b.part = area("plumage");
        for s3 in [-1.0f32, 1.0] {
            let root = h + x * (s3 * hr * 0.55) + up * (hr * 0.7);
            pyramid(
                &mut b,
                root,
                root + (up + x * (s3 * 0.35) - fwd * 0.1).normalize() * (hr * 0.55),
                x,
                hr * 0.28,
                hr * 0.12,
                bh,
            );
        }
    }
    // The eyes, at the sides of the head, or forward in an owl's disc.
    for s3 in [-1.0f32, 1.0] {
        let (c, out, er) = if owl {
            (
                h + face * (hr * 0.92) + x * (s3 * hr * 0.36) + up * (hr * 0.08),
                (face + x * (s3 * 0.15)).normalize(),
                hr * 0.24,
            )
        } else {
            (
                h + x * (s3 * hr * 0.86) + face * (hr * 0.35) + up * (hr * 0.12),
                (x * s3 + face * 0.55 + up * 0.1).normalize(),
                hr * 0.22,
            )
        };
        eye(&mut b, c, out, er, Pupil::Round, 0.0, bh, bh);
    }
    // The beak: the upper half on the head, curving down to a hook if it has one, the lower
    // on the jaw.
    let bl = sp.beak_length * sp.head * head_k;
    let root = h + face * (hr * if owl { 0.85 } else { 0.82 }) - up * (hr * 0.08);
    b.part = area("beak");
    let br = hr * if sp.beak == "short" { 0.32 } else { 0.38 };
    match sp.beak.as_str() {
        "hook" => {
            let pts = [
                root,
                root + face * (bl * 0.5) + up * (bl * 0.04),
                root + face * (bl * 0.85) - up * (bl * 0.12),
                root + face * (bl * 0.95) - up * (bl * 0.4),
            ];
            chain(&mut b, &pts, br, br * 0.12, bh);
        }
        _ => cone(&mut b, root, root + face * bl - up * (bl * 0.05), br, bh),
    }
    let low = root - up * (br * 0.55);
    cone(
        &mut b,
        low,
        low + face * (bl * 0.75) - up * (bl * 0.06),
        br * 0.6,
        bj,
    );
    if sp.has("comb") {
        // A red comb along the crown and a wattle under the beak.
        b.part = area("comb");
        for (i, f) in [-0.2f32, 0.15, 0.5].iter().enumerate() {
            let at = h + up * (hr * 0.82) + face * (hr * f);
            pyramid(
                &mut b,
                at,
                at + (up + face * 0.15).normalize() * (hr * (0.42 - 0.06 * i as f32)),
                fwd,
                hr * 0.12,
                hr * 0.3,
                bh,
            );
        }
        b.egg(
            low - up * (hr * 0.25) + face * (hr * 0.05),
            Vec3::new(hr * 0.14, hr * 0.26, hr * 0.12),
            x,
            up,
            0.0,
            [0.5; 3],
            bj,
            8,
        );
    }

    // The wings, spread as they're built, folded by the clips: a flat panel from the shoulder
    // to the tip, its leading edge on the bones, the trailing edge behind; primaries splayed
    // at the tip.
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let n = |j: &str| format!("{j}_{side}");
        let (w1, w2, w3) = (at(&n("wing_01")), at(&n("wing_02")), at(&n("wing_03")));
        let (k1, k2, k3) = (ix(&n("wing_01")), ix(&n("wing_02")), ix(&n("wing_03")));
        let tip = w1 + x * (s3 * sp.span);
        let flipper = sp.has("flipper");
        let chord = sp.chord * if flipper { 0.7 } else { 1.0 };
        let thick = chord * 0.12;
        b.part = area("plumage");
        let segs = [
            (w1, w2, k1, chord * 1.05, chord),
            (w2, w3, k2, chord, chord * 0.9),
            (
                w3,
                tip,
                k3,
                chord * 0.9,
                if sp.fingers > 0 || flipper {
                    chord * 0.45
                } else {
                    chord * 0.15
                },
            ),
        ];
        for (a, z, k, ca, cz) in segs {
            let back = |c: f32| -fwd * (c * 0.15);
            // Flat: broad front to back, thin top to bottom, so it lies along the body folded.
            b.tube(
                a + back(ca),
                z + back(cz),
                fwd,
                6,
                &[0.0, 1.0],
                move |f| ((ca + (cz - ca) * f) * 0.6, thick * (1.0 - 0.3 * f)),
                |_| [0.5; 3],
                move |_| one(k),
                false,
            );
        }
        // The flight feathers along the trailing edge, longer out toward the tip.
        if !flipper {
            // Broad and overlapping, so the edge reads as a feathered fringe, not spikes.
            let rows = 9;
            let gap = sp.span / rows as f32;
            for i in 0..rows {
                let f = (i as f32 + 0.5) / rows as f32;
                let (a, k) = if f < 0.3 {
                    (w1 + (w2 - w1) * (f / 0.3), k1)
                } else if f < 0.6 {
                    (w2 + (w3 - w2) * ((f - 0.3) / 0.3), k2)
                } else {
                    (w3 + (tip - w3) * ((f - 0.6) / 0.4), k3)
                };
                let c = chord * (0.85 + 0.15 * f);
                let root = a - fwd * (c * 0.45);
                let dir = (-fwd + x * (s3 * 0.2 * f)).normalize();
                pyramid(
                    &mut b,
                    root,
                    root + dir * (c * (0.16 + 0.14 * f)),
                    x,
                    gap * 1.0,
                    thick * 0.6,
                    k,
                );
            }
        }
        // The primaries, splayed back from the tip.
        for i in 0..sp.fingers {
            let t = i as f32 / (sp.fingers.max(2) - 1) as f32;
            let root = tip - x * (s3 * chord * 0.25 * t) - fwd * (chord * 0.15 * t);
            let dir = (x * s3 * (1.0 - 0.45 * t) - fwd * (0.15 + 0.6 * t)).normalize();
            pyramid(
                &mut b,
                root,
                root + dir * (chord * 0.65),
                fwd,
                chord * 0.2,
                thick * 0.7,
                k3,
            );
        }
        if sp.fingers == 0 && !flipper {
            b.tube(
                tip - x * (s3 * chord * 0.2) - fwd * (chord * 0.2),
                tip + x * (s3 * chord * 0.2) - fwd * (chord * 0.4),
                fwd,
                6,
                &[0.0, 1.0],
                move |f| (thick, chord * 0.3 * (1.0 - f)),
                |_| [0.5; 3],
                move |_| one(k3),
                true,
            );
        }
    }

    // The tail, a fan of feathers carrying on the back's line; a cock's plume arching up.
    let tail = at("tail");
    let bt = ix("tail");
    b.part = area("plumage");
    let penguin = sp.has("flipper");
    let (n_feathers, tail_len, spread) = if sp.has("plume") {
        (0, 0.0, 0.0)
    } else if penguin {
        (3, len * 0.12, 0.35)
    } else if owl {
        (5, len * 0.32, 0.5)
    } else {
        (5, len * 0.55, 0.45)
    };
    for i in 0..n_feathers {
        let t = i as f32 / (n_feathers - 1) as f32 * 2.0 - 1.0;
        let dir = (-d + x * (t * spread) - belly_dir * 0.08).normalize();
        let root = tail - dir * (len * 0.05);
        let lf = tail_len * tail_k * (1.0 - 0.12 * t.abs());
        b.tube(
            root,
            root + dir * lf,
            Vec3::new(0.0, 0.0, 0.0) + x,
            6,
            &[0.0, 0.5, 1.0],
            move |f| {
                (
                    w * 0.16 * (0.6 + 0.6 * (f * 3.0).min(1.0)) * (1.0 - 0.4 * f * f),
                    w * 0.03,
                )
            },
            |_| [0.5; 3],
            move |_| one(bt),
            true,
        );
    }
    if sp.has("plume") {
        // A cock's tail: broad sickle feathers rising high behind and arching over, fanned.
        let back = -fwd;
        for (i, lean) in [-0.3f32, -0.1, 0.1, 0.3].iter().enumerate() {
            let rise = 1.0 + 0.15 * (1.5 - (i as f32 - 1.5).abs());
            let pts: Vec<Vec3> = (0..6)
                .map(|k| {
                    let f = k as f32 / 5.0;
                    let a = f * 2.8;
                    tail + (back * (0.1 + f * 0.55) + up * (a.sin() * rise * 0.55 + f * 0.1) + x * (lean * f))
                        * len
                })
                .collect();
            for k in 0..pts.len() - 1 {
                let (wa, wz) = (
                    w * 0.26 * (1.0 - 0.13 * k as f32),
                    w * 0.26 * (1.0 - 0.13 * (k + 1) as f32),
                );
                b.tube(
                    pts[k],
                    pts[k + 1],
                    x,
                    6,
                    &[0.0, 1.0],
                    move |f| (w * 0.035, wa + (wz - wa) * f),
                    |_| [0.5; 3],
                    move |_| one(bt),
                    k + 2 == pts.len(),
                );
            }
        }
    }

    // The legs: a feathered drumstick sunk into the belly, a thin shank below, and the toes.
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let n = |j: &str| format!("{j}_{side}");
        let (th, sh, ft) = (at(&n("thigh")), at(&n("shin")), at(&n("foot")));
        let (kt, ks, kf) = (ix(&n("thigh")), ix(&n("shin")), ix(&n("foot")));
        let r = w * 0.09;
        b.part = area("plumage");
        let feathered = sp.has("feathered");
        // The feathered drumstick flares up into the belly, so the leg comes out of the body.
        let hip = th + up * (w * 0.5);
        let shank_top = if feathered { r * 2.0 } else { r * 1.4 };
        let flare = w * 0.3;
        // A penguin's legs are all inside it: only the feet show.
        if !penguin {
            b.tube(
                hip,
                sh,
                x,
                8,
                &[0.0, 0.5, 1.0],
                move |f| {
                    let rr = flare + (shank_top - flare) * f.powf(1.6);
                    (rr, rr * 1.1)
                },
                |_| [0.5; 3],
                move |f| two(kt, ks, 1.0 - f * 0.3),
                false,
            );
        }
        b.part = area(if feathered { "plumage" } else { "beak" });
        let shank_r = if feathered { r * 1.6 } else { r };
        b.tube(
            sh,
            ft,
            x,
            6,
            &[0.0, 1.0],
            move |_| (shank_r, shank_r),
            |_| [0.5; 3],
            move |_| one(ks),
            false,
        );
        b.ball(sh, Vec3::splat(shank_r * 1.1), 0.0, [0.5; 3], ks, 6);
        b.part = area("beak");
        let ground = Vec3::new(ft.x, 0.01, ft.z);
        let toe = w * if penguin { 0.4 } else { 0.32 };
        for a in [-0.45f32, 0.0, 0.45] {
            let dir = (fwd * a.cos() + x * (a.sin() * s3)).normalize();
            cone(
                &mut b,
                ground + up * (r * 0.6),
                ground + dir * toe + up * (r * 0.3),
                r * if penguin { 1.4 } else { 0.9 },
                kf,
            );
        }
        if !penguin {
            cone(
                &mut b,
                ground + up * (r * 0.6),
                ground - fwd * (toe * 0.55) + up * (r * 0.3),
                r * 0.8,
                kf,
            );
        }
        let _ = s3;
    }

    let coats = paint(&b, belly_dir, sp.has("whiteHead"));
    finish(b, bones, s, painter, None, &coats)
}

/// Paints the faces: the body plumage above and pale on the belly side, the rest by its area.
fn paint(b: &Build, belly_dir: Vec3, white_head: bool) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let name = match super::AREAS[part] {
            "body" if n.dot(belly_dir) > 0.3 && !white_head => "belly",
            "body" => "plumage",
            "pupils" => "dark",
            a => a,
        };
        // A dark-eyed bird gets yellow eyes, so they show against black feathers.
        // A face disc or ruff, and a disc's rim, in colorations made before they had their own
        // colors: the belly's or the plumage's.
        let or = match name {
            "disc" => Some(("belly", 1.0)),
            "ruff" => Some(("plumage", 1.0)),
            "rim" => Some(("plumage", 0.6)),
            _ => None,
        };
        coats[t] = Some(Coat {
            lift: Lift::Yellow,
            or,
            ..Coat::of(name, 1.0)
        });
    }
    coats
}
