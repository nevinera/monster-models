//! SPIKE: crawlers on the new bodies: the old plan of each (a spider's two parts and eight legs
//! off the front one; an insect's head, thorax and abdomen with six legs off the thorax; a
//! beetle's domed wing cases; a scorpion's flat plated body and beaded tail; a crab's wide shell
//! and great claws), in fuller rounder parts, the legs thicker, banded at their joints and
//! pointed at the foot, and glossy eyes.

use std::f32::consts::PI;

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::{Coat, area, chain, cone, finish, pyramid, v};

/// What a crawler is shaped like, from its species.
pub struct CrawlerShape {
    pub kind: String,
    pub y: f32,
    /// Each leg's hip, knee, ankle and foot, on its left side.
    pub legs: Vec<[Vec3; 4]>,
    pub limb: f32,
    pub build: f32,
    pub hover: bool,
    pub spines: bool,
    pub height: f32,
    /// A spider's front body, abdomen, the abdomen's length and its front eyes, each against
    /// the usual 1.
    pub profile: [f32; 4],
    /// Whether it has the feelers of a big hunter.
    pub palps: bool,
}

/// An egg along `dir` about `c`, `len` long, `rx` wide and `ry` deep at its widest, `widest` of
/// the way along it.
#[allow(clippy::too_many_arguments)]
fn blob(
    b: &mut Build,
    c: Vec3,
    dir: Vec3,
    len: f32,
    rx: f32,
    ry: f32,
    widest: f32,
    skin: impl Fn(f32) -> Skin + 'static,
    part: &str,
) {
    let dir = dir.normalize();
    b.part = area(part);
    let side = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    b.tube(
        c - dir * (len * 0.5),
        c + dir * (len * 0.5),
        side,
        12,
        &[0.0, 0.06, 0.18, 0.35, 0.5, 0.65, 0.82, 0.94, 1.0],
        move |f| {
            let g = if f < widest {
                0.5 * f / widest
            } else {
                0.5 + 0.5 * (f - widest) / (1.0 - widest)
            };
            let r = (PI * g).sin().max(0.0).powf(0.7);
            (rx * r, ry * r)
        },
        |_| [0.5; 3],
        skin,
        true,
    );
}

/// A glossy bead of an eye, with a glint.
fn bead(b: &mut Build, c: Vec3, r: f32, out: Vec3, bone: u16) {
    b.part = area("eyes");
    b.egg(c, Vec3::splat(r), Vec3::X, Vec3::Y, 0.0, [0.5; 3], bone, 8);
    b.part = area("keep");
    let out = out.normalize();
    b.egg(
        c + (out + Vec3::Y * 0.6).normalize() * (r * 0.75),
        Vec3::splat(r * 0.28),
        Vec3::X,
        Vec3::Y,
        0.0,
        [1.0, 1.0, 1.0],
        bone,
        4,
    );
}

pub fn mesh(sp: &CrawlerShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // Heavy: long thick legs, a broad body and big eyes.
    let (leg_k, body_k, eye_k) = (1.9, 1.45, 1.4);
    let y = sp.y;
    let bd = sp.build * body_k;
    let limb = sp.limb * leg_k;
    let (pelvis, head, abdomen) = (ix("pelvis"), ix("head"), ix("abdomen"));
    let kind = sp.kind.as_str();

    // Legs: thick at the hip, thinning to a point at the foot, a joint round each bend.
    for (i, leg) in sp.legs.iter().enumerate() {
        for side in ["l", "r"] {
            let s3 = if side == "l" { 1.0f32 } else { -1.0 };
            let flip = |p: Vec3| Vec3::new(p.x * s3, p.y, p.z);
            let [hip, knee, ankle, foot] = leg.map(flip);
            let n = |k: usize| ix(&format!("leg_{}_0{k}_{side}", i + 1));
            let (k1, k2, k3) = (n(1), n(2), n(3));
            // A crab's legs are broad and heavy under its shell.
            let crab_k = match kind {
                "crab" => 1.2,
                // A beetle's legs are slight beside its shell.
                "beetle" => 0.38,
                _ => 1.0,
            };
            let r = [0.17, 0.14, 0.11, 0.07, 0.02].map(|r| r * limb * crab_k);
            let segs = [
                (hip, knee, r[0], r[1], k1),
                (knee, ankle, r[1], r[2], k2),
                (ankle, foot, r[2], r[4], k3),
            ];
            for (j, (a, z, ra, rz, k)) in segs.into_iter().enumerate() {
                b.part = area(if j == 2 { "claws" } else { "carapace" });
                let side_v = if (z - a).normalize().x.abs() < 0.9 { x } else { up };
                b.tube(
                    a,
                    z,
                    side_v,
                    7,
                    &[0.0, 0.5, 1.0],
                    move |f| {
                        // A segment swells a little in its middle.
                        let rr = ra + (rz - ra) * f;
                        let rr = rr * (1.0 + 0.18 * (PI * f).sin());
                        (rr, rr)
                    },
                    |_| [0.5; 3],
                    move |_| one(k),
                    j == 2,
                );
                if j < 2 {
                    b.part = area("claws");
                    b.ball(
                        z,
                        Vec3::splat(rz * 1.12),
                        0.0,
                        [0.5; 3],
                        if j == 0 { k2 } else { k3 },
                        7,
                    );
                }
            }
        }
    }

    match kind {
        "spider" => {
            let [fk, ak, long, eyes] = sp.profile;
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.08, 0.3),
                fwd,
                1.5 * fk.sqrt(),
                0.6 * body_k * fk,
                0.45 * body_k * fk,
                0.45,
                move |t| {
                    if t > 0.75 {
                        two(pelvis, head, 0.4)
                    } else {
                        one(pelvis)
                    }
                },
                "carapace",
            );
            let al = 2.2 * ak * long;
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.42 * ak, -0.35 - al * 0.5),
                Vec3::new(0.0, 0.2, 1.0),
                al,
                0.95 * bd * ak,
                0.85 * bd * ak,
                0.45,
                move |_| one(abdomen),
                "abdomen",
            );
            if sp.palps {
                // Feelers like short legs either side of the fangs.
                for s3 in [-1.0f32, 1.0] {
                    let r0 = 0.1 * limb;
                    let a = Vec3::new(s3 * 0.2, y - 0.02, 0.95);
                    let k = a + Vec3::new(s3 * 0.22, 0.3, 0.35);
                    let t = Vec3::new(s3 * 0.25, y - 0.45, 1.35);
                    b.part = area("carapace");
                    b.tube(
                        a,
                        k,
                        Vec3::X,
                        7,
                        &[0.0, 1.0],
                        move |f| (r0 * (1.0 - 0.2 * f), r0 * (1.0 - 0.2 * f)),
                        |_| [0.5; 3],
                        move |_| one(head),
                        false,
                    );
                    b.part = area("claws");
                    b.ball(k, Vec3::splat(r0 * 0.9), 0.0, [0.5; 3], head, 7);
                    b.tube(
                        k,
                        t,
                        Vec3::X,
                        7,
                        &[0.0, 1.0],
                        move |f| (r0 * (0.8 - 0.3 * f), r0 * (0.8 - 0.3 * f)),
                        |_| [0.5; 3],
                        move |_| one(head),
                        true,
                    );
                }
            }
            // Two great eyes ahead and three pairs of small ones behind.
            for [ex, ey, ez, r] in [
                [0.12, 0.34, 0.98, 0.085],
                [0.25, 0.3, 0.9, 0.06],
                [0.08, 0.42, 0.84, 0.05],
                [0.28, 0.34, 0.76, 0.045],
            ] {
                for s3 in [-1.0f32, 1.0] {
                    let r = if r > 0.08 { r * eyes } else { r * eyes.sqrt() };
                    bead(
                        &mut b,
                        Vec3::new(
                            s3 * ex * fk.sqrt(),
                            y + (ey - 0.05) * fk,
                            0.3 + (ez + 0.08 - 0.3) * fk.sqrt(),
                        ),
                        r * eye_k,
                        Vec3::new(s3 * 0.4, 0.3, 1.0),
                        head,
                    );
                }
            }
            for side in ["l", "r"] {
                let s3 = if side == "l" { 1.0f32 } else { -1.0 };
                let k = ix(&format!("fang_{side}"));
                let f = at(&format!("fang_{side}"));
                b.part = area("claws");
                chain(
                    &mut b,
                    &[
                        f + Vec3::new(0.0, 0.05, -0.05),
                        f + Vec3::new(0.0, -0.2, 0.1),
                        f + Vec3::new(-s3 * 0.06, -0.45, 0.04),
                    ],
                    0.11 * body_k,
                    0.02,
                    k,
                );
            }
        }
        "scorpion" => {
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.08, 0.75),
                fwd,
                0.95,
                0.52 * body_k,
                0.32 * body_k,
                0.4,
                move |t| if t > 0.6 { one(head) } else { one(pelvis) },
                "carapace",
            );
            // The back in overlapping plates.
            for (k, zz) in [0.2f32, -0.2, -0.6, -1.0, -1.4, -1.75].iter().enumerate() {
                let w = (0.62 - 0.07 * (k as f32 - 3.0).max(0.0)) * bd;
                let bone = if *zz > -0.4 { pelvis } else { abdomen };
                b.part = area(if k % 2 == 0 { "carapace" } else { "markings" });
                b.egg(
                    Vec3::new(0.0, y + 0.08, *zz),
                    Vec3::new(w, 0.32 * bd, 0.3),
                    x,
                    up,
                    0.0,
                    [0.5; 3],
                    bone,
                    10,
                );
            }
            // The tail: beads along its bones, curling up over the back to a sting.
            let mut pts = vec![Vec3::new(0.0, y + 0.08, -1.75)];
            let names = ["tail_01", "tail_02", "tail_03", "tail_04", "tail_05", "tail_end"];
            pts.extend(names.iter().map(|n| at(n)));
            let radii = [0.3, 0.26, 0.24, 0.22, 0.2, 0.19, 0.24];
            for k in 0..pts.len() - 1 {
                let bone = if k == 0 { abdomen } else { ix(names[k - 1]) };
                let (a, z) = (pts[k], pts[k + 1]);
                let c = (a + z) * 0.5;
                let l = (z - a).length();
                let dir = (z - a).normalize();
                let sidev = up.cross(dir).normalize_or(x);
                b.part = area(if k % 2 == 0 { "carapace" } else { "markings" });
                b.egg(
                    c,
                    Vec3::new(radii[k] * bd, l * 0.62, radii[k] * bd * 0.95),
                    sidev,
                    dir,
                    0.0,
                    [0.5; 3],
                    bone,
                    8,
                );
            }
            let end = at("tail_end");
            let t5 = ix("tail_05");
            b.part = area("markings");
            b.egg(
                end + Vec3::new(0.0, 0.0, 0.1),
                Vec3::splat(0.24 * bd),
                x,
                up,
                0.0,
                [0.5; 3],
                t5,
                8,
            );
            b.part = area("claws");
            chain(
                &mut b,
                &[
                    end + Vec3::new(0.0, -0.02, 0.25),
                    end + Vec3::new(0.0, -0.2, 0.5),
                    end + Vec3::new(0.0, -0.5, 0.45),
                ],
                0.12 * bd,
                0.01,
                t5,
            );
            for s3 in [-1.0f32, 1.0] {
                bead(
                    &mut b,
                    Vec3::new(s3 * 0.13, y + 0.38, 0.98),
                    0.065 * eye_k,
                    Vec3::new(s3 * 0.3, 0.6, 1.0),
                    head,
                );
            }
        }
        "crab" => {
            // A wide shell, flat beneath, its front edge straight across.
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.12, -0.05),
                fwd,
                1.55,
                1.12 * bd,
                0.5 * bd,
                0.55,
                move |_| one(pelvis),
                "carapace",
            );
            b.part = area("markings");
            b.egg(
                Vec3::new(0.0, y - 0.02, -0.05),
                Vec3::new(0.95 * bd, 0.25 * bd, 0.65),
                x,
                up,
                0.0,
                [0.5; 3],
                pelvis,
                10,
            );
            for s3 in [-1.0f32, 1.0] {
                b.part = area("carapace");
                let base = Vec3::new(s3 * 0.2, y + 0.4, 0.6);
                let top = Vec3::new(s3 * 0.24, y + 0.75, 0.68);
                b.tube(
                    base,
                    top,
                    x,
                    6,
                    &[0.0, 1.0],
                    |_| (0.06, 0.06),
                    |_| [0.5; 3],
                    move |_| one(head),
                    false,
                );
                bead(
                    &mut b,
                    top + up * 0.05,
                    0.1 * eye_k,
                    Vec3::new(s3 * 0.3, 0.3, 1.0),
                    head,
                );
            }
        }
        "ant" => {
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.08, 0.15),
                fwd,
                1.0,
                0.33 * bd,
                0.31 * bd,
                0.5,
                move |_| one(pelvis),
                "carapace",
            );
            b.part = area("carapace");
            chain(
                &mut b,
                &[
                    Vec3::new(0.0, y + 0.03, -0.3),
                    Vec3::new(0.0, y + 0.08, -0.5),
                    Vec3::new(0.0, y + 0.13, -0.65),
                ],
                0.12 * bd,
                0.11 * bd,
                abdomen,
            );
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.22, -1.32),
                Vec3::new(0.0, 0.18, 0.98),
                1.55,
                0.62 * bd,
                0.55 * bd,
                0.45,
                move |_| one(abdomen),
                "banded",
            );
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.12, 0.98),
                fwd,
                0.7,
                0.4 * body_k,
                0.34 * body_k,
                0.5,
                move |_| one(head),
                "carapace",
            );
            for side in ["l", "r"] {
                let s3 = if side == "l" { 1.0f32 } else { -1.0 };
                // Great compound eyes on the sides of the head.
                b.part = area("eyes");
                b.egg(
                    Vec3::new(s3 * 0.3, y + 0.2, 1.02),
                    Vec3::new(0.09, 0.13, 0.12) * eye_k,
                    x,
                    up,
                    0.0,
                    [0.5; 3],
                    head,
                    8,
                );
                b.part = area("claws");
                chain(
                    &mut b,
                    &[
                        Vec3::new(s3 * 0.1, y + 0.36, 1.18),
                        Vec3::new(s3 * 0.25, y + 0.8, 1.38),
                        Vec3::new(s3 * 0.38, y + 1.0, 1.8),
                    ],
                    0.045,
                    0.02,
                    head,
                );
                let j = at(&format!("jaw_{side}"));
                let kj = ix(&format!("jaw_{side}"));
                let k = if sp.spines { 1.6 } else { 1.0 };
                chain(
                    &mut b,
                    &[
                        j + Vec3::new(0.0, 0.0, -0.1),
                        j + Vec3::new(s3 * 0.12 * k, 0.0, 0.25 * k),
                        j + Vec3::new(-s3 * 0.14 * k, -0.02, 0.45 * k),
                    ],
                    0.09 * k,
                    0.015,
                    kj,
                );
            }
            if sp.spines {
                b.part = area("claws");
                for [z, h] in [
                    [0.4f32, 0.45],
                    [0.05, 0.55],
                    [-1.0, 0.5],
                    [-1.4, 0.6],
                    [-1.8, 0.45],
                ] {
                    let base = Vec3::new(0.0, y + if z < -0.5 { 0.65 } else { 0.32 }, z);
                    cone(
                        &mut b,
                        base,
                        base + Vec3::new(0.0, h, -0.15),
                        0.1,
                        if z < -0.5 { abdomen } else { pelvis },
                    );
                }
            }
            if sp.hover {
                b.part = area("claws");
                cone(
                    &mut b,
                    Vec3::new(0.0, y + 0.1, -2.0),
                    Vec3::new(0.0, y - 0.05, -2.35),
                    0.09,
                    abdomen,
                );
                for side in ["l", "r"] {
                    let s3 = if side == "l" { 1.0f32 } else { -1.0 };
                    let kw = ix(&format!("wing_{side}"));
                    let root = at(&format!("wing_{side}"));
                    for [len, back, wide] in [[1.9f32, -0.35, 0.45], [1.4, -0.75, 0.34]] {
                        let tip = root + Vec3::new(s3 * len, 0.25, back);
                        let front = root.lerp(tip, 0.5) + Vec3::new(0.0, 0.02, wide * 0.6);
                        let rear = root.lerp(tip, 0.55) + Vec3::new(0.0, -0.02, -wide);
                        b.part = area("wings");
                        for tri in [[root, front, tip], [root, tip, rear]] {
                            b.tri(tri, [0.5; 3], [one(kw); 3]);
                            b.tri([tri[0], tri[2], tri[1]], [0.5; 3], [one(kw); 3]);
                        }
                    }
                }
            }
        }
        "moth" => moth(&mut b, y, bd, body_k, eye_k, &at, &ix),
        "beetle" => {
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.06, 0.55),
                fwd,
                0.9,
                0.72 * bd,
                0.38 * bd,
                0.5,
                move |_| one(pelvis),
                "carapace",
            );
            blob(
                &mut b,
                Vec3::new(0.0, y + 0.0, 1.12),
                fwd,
                0.6,
                0.42 * body_k,
                0.32 * body_k,
                0.5,
                move |_| one(head),
                "carapace",
            );
            blob(
                &mut b,
                Vec3::new(0.0, y - 0.08, -0.8),
                fwd,
                2.1,
                0.76 * bd,
                0.36 * bd,
                0.45,
                move |_| one(abdomen),
                "dark",
            );
            // The wing cases: one smooth dome, broadest at the shoulders, split down the middle so
            // each half lifts on its own bone.
            let (kl, kr) = (ix("shell_l"), ix("shell_r"));
            // A long low oval from the shield to the tail, broadest just behind its middle.
            let (shell_at, shell_dir, shell_len) =
                (Vec3::new(0.0, y + 0.04, -0.75), Vec3::new(0.0, -0.03, 1.0), 2.6);
            let (shell_wide, shell_high, shell_broadest) = (0.9 * bd, 0.5 * bd, 0.42);
            let first = b.corners.len();
            blob(
                &mut b,
                shell_at,
                shell_dir,
                shell_len,
                shell_wide,
                shell_high,
                shell_broadest,
                move |_| one(kl),
                "elytra",
            );
            for t in (first..b.corners.len()).step_by(3) {
                let mx = (b.corners[t].x + b.corners[t + 1].x + b.corners[t + 2].x) / 3.0;
                for k in 0..3 {
                    b.skins[t + k] = one(if mx >= 0.0 { kl } else { kr });
                }
            }
            // The seam where the halves meet, a fine dark ridge down the top of the dome.
            let seam: Vec<Vec3> = (1..12)
                .map(|i| {
                    let f = i as f32 / 12.0;
                    let g = if f < shell_broadest {
                        0.5 * f / shell_broadest
                    } else {
                        0.5 + 0.5 * (f - shell_broadest) / (1.0 - shell_broadest)
                    };
                    let r = (PI * g).sin().max(0.0).powf(0.7) * shell_high;
                    let c = shell_at + shell_dir.normalize() * (shell_len * (f - 0.5));
                    c + up * (r + 0.005)
                })
                .collect();
            b.part = area("dark");
            chain(&mut b, &seam, 0.035, 0.035, abdomen);
            for side in ["l", "r"] {
                let s3 = if side == "l" { 1.0f32 } else { -1.0 };
                let j = at(&format!("jaw_{side}"));
                let kj = ix(&format!("jaw_{side}"));
                b.part = area("claws");
                chain(
                    &mut b,
                    &[
                        j + Vec3::new(0.0, 0.0, -0.1),
                        j + Vec3::new(s3 * 0.1, 0.0, 0.2),
                        j + Vec3::new(-s3 * 0.12, -0.02, 0.38),
                    ],
                    0.09,
                    0.015,
                    kj,
                );
                bead(
                    &mut b,
                    Vec3::new(s3 * 0.33, y + 0.18, 1.3),
                    0.075 * eye_k,
                    Vec3::new(s3, 0.2, 0.5),
                    head,
                );
            }
            b.part = area("claws");
            chain(
                &mut b,
                &[
                    Vec3::new(0.0, y + 0.2, 1.25),
                    Vec3::new(0.0, y + 0.55, 1.55),
                    Vec3::new(0.0, y + 1.05, 1.75),
                    Vec3::new(0.0, y + 1.4, 1.6),
                ],
                0.17,
                0.015,
                head,
            );
        }
        _ => {}
    }

    if kind == "scorpion" || kind == "crab" {
        // Pincers: an arm forward, then a swollen hand with a fixed finger and one that opens.
        let big = if kind == "crab" { 1.55 } else { 1.05 };
        for side in ["l", "r"] {
            let s3 = if side == "l" { 1.0f32 } else { -1.0 };
            let n = |j: &str| at(&format!("{j}_{side}"));
            let k = |j: &str| ix(&format!("{j}_{side}"));
            let (k1, k2, k3, kf) = (k("claw_01"), k("claw_02"), k("claw_03"), k("finger"));
            b.part = area("carapace");
            let (c1, c2, c3) = (n("claw_01"), n("claw_02"), n("claw_03"));
            for (a, z, kk) in [(c1, c2, k1), (c2, c3, k2)] {
                b.tube(
                    a,
                    z,
                    up,
                    7,
                    &[0.0, 1.0],
                    move |_| (0.15 * limb, 0.15 * limb),
                    |_| [0.5; 3],
                    move |_| one(kk),
                    false,
                );
                b.part = area("claws");
                b.ball(z, Vec3::splat(0.17 * limb), 0.0, [0.5; 3], kk, 7);
                b.part = area("carapace");
            }
            let hand = c3 + fwd * 0.3;
            b.egg(
                hand,
                Vec3::new(0.3 * limb * big, 0.22 * limb * big, 0.42 * big),
                x,
                up,
                0.0,
                [0.5; 3],
                k3,
                10,
            );
            b.part = area("claws");
            chain(
                &mut b,
                &[
                    hand + Vec3::new(-s3 * 0.08, 0.0, 0.3 * big),
                    hand + Vec3::new(-s3 * 0.1, 0.0, 0.65 * big),
                    hand + Vec3::new(-s3 * 0.02, 0.0, 0.85 * big),
                ],
                0.12 * limb * big,
                0.02,
                k3,
            );
            let f = n("finger");
            chain(
                &mut b,
                &[
                    f + Vec3::new(0.0, 0.0, -0.15),
                    f + Vec3::new(s3 * 0.02, 0.0, 0.15 * big),
                    f + Vec3::new(-s3 * 0.1, 0.0, 0.32 * big),
                ],
                0.12 * limb * big,
                0.02,
                kf,
            );
        }
    }
    let _ = pyramid;

    let top = b.corners.iter().fold(0.0f32, |m, p| m.max(p.y));
    let s = f64::from(sp.height / top.max(0.01));
    let coats = paint(&b, (y + 0.42, bd));
    finish(b, bones, s, painter, None, &coats)
}

/// A triangle seen from both sides, each side a hair out from the other so it's the one drawn.
fn sheet(b: &mut Build, [p0, p1, p2]: [Vec3; 3], bone: u16) {
    let out = (p1 - p0).cross(p2 - p0).normalize_or_zero() * 0.006;
    b.tri([p0 + out, p1 + out, p2 + out], [0.5; 3], [one(bone); 3]);
    b.tri([p0 - out, p2 - out, p1 - out], [0.5; 3], [one(bone); 3]);
}

/// A flat wing, seen from both sides: a fan of triangles from `middle` round its `edge`.
fn wing(b: &mut Build, middle: Vec3, edge: &[Vec3], bone: u16, part: &str) {
    b.part = area(part);
    for k in 0..edge.len() {
        sheet(b, [middle, edge[k], edge[(k + 1) % edge.len()]], bone);
    }
}

/// A moth: a small furred head with great dark eyes and feathered feelers, a plump furred
/// thorax with a ruff at its collar, a soft abdomen in rings tapering behind, and on each side
/// a broad three-cornered forewing over a rounded hindwing, both on the wing's bone.
#[allow(clippy::too_many_arguments)]
fn moth(
    b: &mut Build,
    y: f32,
    bd: f32,
    body_k: f32,
    eye_k: f32,
    at: &dyn Fn(&str) -> Vec3,
    ix: &dyn Fn(&str) -> u16,
) {
    let (pelvis, head, abdomen) = (ix("pelvis"), ix("head"), ix("abdomen"));
    let fwd = Vec3::Z;
    blob(
        b,
        Vec3::new(0.0, y + 0.05, 0.12),
        fwd,
        1.0,
        0.42 * bd,
        0.44 * bd,
        0.5,
        move |_| one(pelvis),
        "ruff",
    );
    // Tufts of fur all round the thorax, thickest in a ruff round its collar.
    b.part = area("ruff");
    for (z, n, out) in [(0.48f32, 9, 0.16f32), (0.12, 7, 0.1), (-0.22, 7, 0.08)] {
        for k in 0..n {
            let a = PI * (0.15 + 1.7 * k as f32 / (n - 1) as f32) - PI * 0.5;
            let dir = Vec3::new(a.sin(), a.cos(), 0.0);
            let base = Vec3::new(0.0, y + 0.05, z) + dir * (0.33 * bd);
            cone(
                b,
                base,
                base + dir * out + Vec3::new(0.0, 0.0, -0.08),
                0.16 * bd,
                pelvis,
            );
        }
    }
    blob(
        b,
        Vec3::new(0.0, y + 0.02, 0.8),
        fwd,
        0.5,
        0.27 * body_k,
        0.27 * body_k,
        0.5,
        move |_| one(head),
        "ruff",
    );
    // The abdomen, soft rings tapering to its tip, drooping a little.
    for (k, [z, r]) in [
        [-0.4f32, 0.34],
        [-0.7, 0.33],
        [-1.0, 0.3],
        [-1.28, 0.25],
        [-1.52, 0.19],
        [-1.72, 0.12],
    ]
    .into_iter()
    .enumerate()
    {
        b.part = area(if k % 2 == 0 { "carapace" } else { "markings" });
        b.egg(
            Vec3::new(0.0, y - 0.04 * k as f32, z),
            Vec3::new(r * bd, r * bd * 0.95, 0.24),
            Vec3::X,
            Vec3::Y,
            0.0,
            [0.5; 3],
            abdomen,
            10,
        );
    }
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        bead(
            b,
            Vec3::new(s3 * 0.26, y + 0.05, 0.9),
            0.16 * eye_k,
            Vec3::new(s3, 0.2, 0.6),
            head,
        );
        // Feathered feelers, a fine shaft with barbs either side growing then shrinking along it.
        let shaft = [
            Vec3::new(s3 * 0.1, y + 0.28, 0.95),
            Vec3::new(s3 * 0.3, y + 0.75, 1.15),
            Vec3::new(s3 * 0.58, y + 1.12, 1.05),
            Vec3::new(s3 * 0.85, y + 1.3, 0.78),
        ];
        b.part = area("claws");
        chain(b, &shaft, 0.035, 0.015, head);
        let along = |f: f32| {
            let g = f * 3.0;
            let i = (g.floor() as usize).min(2);
            shaft[i].lerp(shaft[i + 1], g - i as f32)
        };
        let n = 10;
        for k in 1..n {
            let f = k as f32 / n as f32;
            let (p, q) = (along(f), along(f + 1.0 / n as f32));
            let d = (q - p).normalize();
            let flat = d.cross(Vec3::Y).normalize_or(Vec3::X);
            let long = 0.24 * (PI * f).sin().powf(0.6);
            for s in [-1.0f32, 1.0] {
                let tip = p + (flat * s + d * 0.6).normalize() * long;
                sheet(b, [p, q, tip], head);
            }
        }
        // The wings, held a little raised: a broad forewing over a rounded hindwing.
        let kw = ix(&format!("wing_{side}"));
        let root = at(&format!("wing_{side}"));
        let p = |x: f32, z: f32| root + Vec3::new(s3 * x, 0.15 * x, z);
        let fore = [
            p(0.0, 0.2),
            p(0.9, 0.45),
            p(1.8, 0.5),
            p(2.45, 0.38),
            p(2.4, -0.1),
            p(2.1, -0.6),
            p(1.7, -1.0),
            p(0.9, -0.85),
            p(0.05, -0.3),
        ];
        wing(b, p(1.2, -0.15), &fore, kw, "wings");
        let down = Vec3::new(0.0, -0.04, 0.0);
        let hind: Vec<Vec3> = [
            (0.05, -0.2),
            (0.9, -0.45),
            (1.5, -0.7),
            (1.75, -1.1),
            (1.6, -1.5),
            (1.15, -1.75),
            (0.6, -1.65),
            (0.25, -1.3),
            (0.05, -0.7),
        ]
        .map(|(x, z)| p(x, z) + down)
        .to_vec();
        wing(b, p(0.85, -0.95) + down, &hind, kw, "hindwing");
    }
}

fn paint(b: &Build, spider: (f32, f32)) -> Vec<Option<Coat>> {
    let (sy, bd) = spider;
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        let name = match super::AREAS[part] {
            // The abdomen marked along its top, carapace elsewhere.
            // A spider's abdomen: chevrons down the middle of its back, an hourglass beneath.
            "abdomen" => {
                let along = (mid.z + 1.45) / 1.1;
                let chevron = 0.3 * bd * (1.0 - 0.55 * ((mid.z + 4.0) / 0.38).fract());
                let glass = 0.08 + 0.3 * along.abs();
                if (n.y > 0.2 && mid.x.abs() < chevron)
                    || (mid.y < sy && n.y < -0.4 && mid.x.abs() < glass * bd)
                {
                    "markings"
                } else {
                    "carapace"
                }
            }
            // A beetle's wing cases meet in a dark seam down the back.
            // Under its rim the dome is the beetle's belly, in its body's color.
            "elytra" if n.y < -0.2 => "carapace",
            "elytra" => "markings",
            // An insect's abdomen in bands across it.
            "banded" if ((mid.z + 2.2) / 0.32).floor() as i32 % 2 == 0 => "markings",
            "banded" => "carapace",
            a => a,
        };
        coats[t] = Some(Coat::of(name, 1.0));
    }
    coats
}
