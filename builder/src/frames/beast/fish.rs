//! SPIKE: fish on the new bodies: the species' rings smoothed into one round body, dark above
//! and pale below, big round eyes (a shark's small and dark), a jaw on its own bone with teeth,
//! and fins with some thickness to them, tapering to their tips: swept fins on the back, a forked
//! tail, side fins and small fins under the tail.

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone};
use super::super::super::paint::Painter;
use super::super::super::toon::{Build, Skin, one, two};
use super::{Added, Coat, Pupil, area, cone, eye, finish, pyramid, v};

/// What a fish is shaped like, from its species.
pub struct FishShape {
    /// The body nose to tail: [z, half width, half height, rise].
    pub rings: Vec<[f32; 4]>,
    pub jaw: Vec<[f32; 4]>,
    /// [front, back, height, sweep].
    pub dorsal: Vec<[f32; 4]>,
    /// The tail fin: upper tip [up, back], lower tip, notch.
    pub caudal: ([f32; 2], [f32; 2], f32),
    pub pectoral: [f32; 3],
    pub gills: bool,
    pub bars: bool,
    pub build: f32,
    pub swim: f32,
    pub s: f64,
}

/// A fin: a flat blade from `base` to `tip`, `chord` across at the base along `along`, `thick`
/// through, tapering to the tip.
#[allow(clippy::too_many_arguments)]
fn fin(
    b: &mut Build,
    base: Vec3,
    tip: Vec3,
    along: Vec3,
    chord: f32,
    thick: f32,
    skin: impl Fn(f32) -> Skin + 'static,
) {
    let dir = (tip - base).normalize_or(Vec3::Y);
    let along = (along - dir * along.dot(dir)).normalize_or(Vec3::Z);
    b.tube(
        base,
        tip,
        along,
        8,
        &[0.0, 0.35, 0.7, 1.0],
        move |f| {
            let k = (1.0 - f).powf(0.8).max(0.04);
            (chord * k, thick * (0.4 + 0.6 * k))
        },
        |_| [0.5; 3],
        skin,
        true,
    );
}

pub fn mesh(sp: &FishShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // Chunky: a deep body, big eyes and broad fins.
    let (body_k, eye_k, fin_k) = (1.3, 1.6, 1.25);
    let k = sp.build * body_k;
    let y = sp.swim;

    // The bones a point along the body follows, by how far forward it is.
    let chain: [(u16, f32); 6] =
        ["pelvis", "spine_01", "tail_01", "tail_02", "tail_03", "tail_end"].map(|n| (ix(n), at(n).z));
    let (hz, pz) = (at("head").z, at("pelvis").z);
    let (bh, bp, bj) = (ix("head"), ix("pelvis"), ix("jaw"));
    let skin_at = move |z: f32| -> Skin {
        if z >= hz {
            let t = ((z - hz) / 0.8).min(1.0);
            return two(bh, bp, 0.5 + 0.5 * t);
        }
        if z >= pz {
            let t = (z - pz) / (hz - pz);
            return if t < 0.5 { one(bp) } else { two(bp, bh, 1.5 - t) };
        }
        for i in 0..chain.len() - 1 {
            let ((a, za), (bn, zb)) = (chain[i], chain[i + 1]);
            if z <= za && z > zb {
                let t = (za - z) / (za - zb);
                return if t < 0.5 {
                    if i > 0 {
                        two(chain[i - 1].0, a, 0.5 - t)
                    } else {
                        one(a)
                    }
                } else {
                    two(a, bn, 1.5 - t)
                };
            }
        }
        one(chain[chain.len() - 1].0)
    };

    // The body, smoothed: the species' rings sampled along a curve through them, tail to nose.
    let given: Vec<[f32; 4]> = sp.rings.iter().rev().copied().collect();
    let ring_at = |zz: f32| -> [f32; 4] {
        let n = given.len();
        let i = (0..n - 1).find(|&i| zz <= given[i + 1][0]).unwrap_or(n - 2);
        let (p0, p1, p2, p3) = (
            given[i.saturating_sub(1)],
            given[i],
            given[i + 1],
            given[(i + 2).min(n - 1)],
        );
        let t = ((zz - p1[0]) / (p2[0] - p1[0])).clamp(0.0, 1.0);
        let cr = |a: f32, b: f32, c: f32, d: f32| {
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        };
        [
            zz,
            cr(p0[1], p1[1], p2[1], p3[1]).max(0.02),
            cr(p0[2], p1[2], p2[2], p3[2]).max(0.02),
            cr(p0[3], p1[3], p2[3], p3[3]),
        ]
    };
    let (z0, z1) = (given[0][0], given[given.len() - 1][0]);
    let rings: Vec<[f32; 4]> = (0..=28)
        .map(|i| ring_at(z0 + (z1 - z0) * i as f32 / 28.0))
        .collect();
    // One loft of rings square to the body's length, so none part where the body rises.
    b.part = area("body");
    let sides = 16;
    let ring_pts = |r: [f32; 4]| -> Vec<Vec3> {
        (0..sides)
            .map(|q| {
                let a = std::f32::consts::TAU * q as f32 / sides as f32;
                Vec3::new(a.cos() * r[1] * k, y + r[3] + a.sin() * r[2] * k, r[0])
            })
            .collect()
    };
    for w in rings.windows(2) {
        let (ra, rz) = (ring_pts(w[0]), ring_pts(w[1]));
        let (sa, sz) = (skin_at(w[0][0]), skin_at(w[1][0]));
        for q in 0..sides {
            let n = (q + 1) % sides;
            b.tri([ra[q], rz[n], rz[q]], [0.5; 3], [sa, sz, sz]);
            b.tri([ra[q], ra[n], rz[n]], [0.5; 3], [sa, sa, sz]);
        }
    }
    // Rounded off at the nose and the tail.
    let (nose, tail) = (rings[rings.len() - 1], rings[0]);
    b.ball(
        Vec3::new(0.0, y + nose[3], nose[0]),
        Vec3::new(nose[1] * k, nose[2] * k, nose[1] * k).max(Vec3::splat(0.03)),
        0.0,
        [0.5; 3],
        bh,
        10,
    );
    b.ball(
        Vec3::new(0.0, y + tail[3], tail[0]),
        Vec3::new(tail[1] * k, tail[2] * k, tail[1] * k),
        0.0,
        [0.5; 3],
        chain[chain.len() - 1].0,
        10,
    );

    // The jaw. A deep-bodied biter's juts forward and up past the snout, an underbite of big
    // triangle teeth.
    let biter = sp.rings.iter().any(|r| r[2] > 3.0 * r[1]) && !sp.gills;
    let (jaw_fwd, jaw_up, jaw_k) = if biter { (0.3, 0.12, 1.3) } else { (0.0, 0.0, 1.0) };
    let jaw: Vec<[f32; 4]> = sp
        .jaw
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let f = i as f32 / (sp.jaw.len() - 1).max(1) as f32;
            [r[0] + jaw_fwd * f, r[1] * jaw_k, r[2] * jaw_k, r[3] + jaw_up * f]
        })
        .collect();
    b.part = area("jaw");
    for w in jaw.windows(2) {
        let (a, z) = (w[0], w[1]);
        let last = z == jaw[jaw.len() - 1];
        b.tube(
            Vec3::new(0.0, y + a[3], a[0]),
            Vec3::new(0.0, y + z[3], z[0]),
            x,
            10,
            &[0.0, 1.0],
            move |f| {
                (
                    (a[1] + (z[1] - a[1]) * f) * k,
                    (a[2] + (z[2] - a[2]) * f) * k * 1.2,
                )
            },
            |_| [0.5; 3],
            move |_| one(bj),
            last,
        );
    }
    // Teeth down from under the snout and up from the jaw.
    let (jf, jt) = (jaw[0], jaw[jaw.len() - 1]);
    b.part = area("teeth");
    if biter {
        // Up from the jaw's rim, close-set and sharp, smaller ones down to meet them.
        for i in 0..6 {
            let t = 0.12 + 0.16 * i as f32;
            let [zz, half, tall, dy] = [0, 1, 2, 3].map(|n| jf[n] + (jt[n] - jf[n]) * t);
            for s3 in [-1.0f32, 1.0] {
                let xx = s3 * half * k * 0.82;
                let rim = Vec3::new(xx, y + dy + tall * k * 0.9, zz);
                pyramid(
                    &mut b,
                    rim - up * 0.04,
                    rim + Vec3::new(0.0, 0.26 * k, 0.03),
                    fwd,
                    0.085 * k,
                    0.03 * k,
                    bj,
                );
                if i < 5 {
                    let top = Vec3::new(xx * 0.85, y + dy + tall * k * 0.9 + 0.36 * k, zz - 0.12);
                    pyramid(
                        &mut b,
                        top + up * 0.04,
                        top - Vec3::new(0.0, 0.16 * k, 0.0),
                        fwd,
                        0.06 * k,
                        0.025 * k,
                        bh,
                    );
                }
            }
        }
    } else {
        for i in 0..=4 {
            let t = 0.15 + 0.17 * i as f32;
            let [zz, half, _, dy] = [0, 1, 2, 3].map(|n| jf[n] + (jt[n] - jf[n]) * t);
            for s3 in [-1.0f32, 1.0] {
                let xx = s3 * half * k * 0.8;
                cone(
                    &mut b,
                    Vec3::new(xx, y + dy + 0.14 * k, zz),
                    Vec3::new(xx, y + dy - 0.08, zz + 0.03),
                    0.06,
                    bh,
                );
                cone(
                    &mut b,
                    Vec3::new(xx * 0.9, y + dy + 0.0, zz + 0.08),
                    Vec3::new(xx * 0.9, y + dy + 0.2, zz + 0.1),
                    0.05,
                    bj,
                );
            }
        }
    }

    // Eyes, big and round high on the head; a shark's small and black.
    let front = sp
        .rings
        .iter()
        .find(|r| r[0] < 4.2)
        .copied()
        .unwrap_or(sp.rings[2]);
    let shark = sp.gills;
    // Set a little behind the snout, on the surface there.
    let ez = z1 - (z1 - z0) * 0.11;
    let er_ = ring_at(ez);
    for s3 in [-1.0f32, 1.0] {
        let er = if shark {
            0.1
        } else {
            (er_[2] * 0.2).clamp(0.12, 0.28)
        } * eye_k;
        let c = Vec3::new(s3 * (er_[1] * k + er * 0.25), y + er_[3] + er_[2] * k * 0.3, ez);
        eye(
            &mut b,
            c,
            Vec3::new(s3, 0.15, 0.35),
            er,
            Pupil::Round,
            0.0,
            bh,
            bh,
        );
    }
    if sp.gills {
        b.part = area("dark");
        for s3 in [-1.0f32, 1.0] {
            for zz in [2.25f32, 2.45, 2.65, 2.85] {
                let r = sp.rings.iter().find(|r| r[0] <= zz).copied().unwrap_or(front);
                let (xx, h) = (r[1] * k * 0.98, r[2] * k * 0.45);
                b.tube(
                    Vec3::new(s3 * xx, y - h, zz),
                    Vec3::new(s3 * xx, y + h * 0.9, zz + 0.05),
                    Vec3::Z,
                    4,
                    &[0.0, 1.0],
                    |_| (0.035, 0.02),
                    |_| [0.5; 3],
                    move |_| skin_at(zz),
                    true,
                );
            }
        }
    }

    // Fins on the back, swept back.
    let top_at = |zz: f32| {
        let r = sp.rings.iter().find(|r| r[0] <= zz).copied().unwrap_or(front);
        y + r[3] + r[2] * k * 0.92
    };
    b.part = area("fins");
    for d in &sp.dorsal {
        let (from, to, tall, sweep) = (d[0], d[1], d[2] * fin_k, d[3]);
        let mid = (from + to) * 0.5;
        let base = Vec3::new(0.0, top_at(mid) - 0.08, mid);
        let tip = Vec3::new(0.0, top_at(mid) + tall, to - sweep * 0.3);
        let chord = (from - to).abs() * 0.55;
        let sk = skin_at;
        fin(&mut b, base, tip, fwd, chord, 0.06 * fin_k, move |_| sk(mid));
    }
    // The tail fin, two lobes and a notch between.
    let root = at("tail_end");
    let bt = ix("tail_end");
    let ([uy, uz], [dy, dz], _) = sp.caudal;
    for (ty, tz) in [(uy, uz), (dy, dz)] {
        let tip = root + Vec3::new(0.0, ty * fin_k, -tz * fin_k);
        fin(
            &mut b,
            root + Vec3::new(0.0, ty.signum() * 0.05, 0.15),
            tip,
            up * ty.signum() - fwd * 0.4,
            0.32 * fin_k,
            0.07,
            move |_| one(bt),
        );
    }
    // Side fins out and down from under the chest, and small ones under the tail.
    let [out_, down, back_] = sp.pectoral;
    for side in ["l", "r"] {
        let s3 = if side == "l" { 1.0f32 } else { -1.0 };
        let name = format!("fin_{side}");
        let (base, bf) = (at(&name), ix(&name));
        let tip = base + Vec3::new(s3 * out_ * fin_k, -down * fin_k, -back_ * fin_k);
        fin(&mut b, base, tip, fwd, 0.3 * fin_k, 0.05, move |_| one(bf));
        let base = Vec3::new(s3 * 0.2, y - 0.35, -2.3);
        let sk = skin_at;
        fin(
            &mut b,
            base,
            base + Vec3::new(s3 * 0.3, -0.4, -0.55) * fin_k,
            fwd,
            0.22 * fin_k,
            0.04,
            move |_| sk(-2.5),
        );
    }

    let coats = paint(&b, sp);
    finish(b, bones, sp.s, painter, None, &coats)
}

fn paint(b: &Build, sp: &FishShape) -> Vec<Option<Coat>> {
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
            // Dark above, pale below.
            "body" if n.y < -0.15 => "belly",
            "body" => "back",
            "jaw" if n.y < 0.2 => "belly",
            "jaw" => "back",
            "pupils" => "dark",
            a => a,
        };
        let mut coat = Coat::of(name, 1.0);
        // Dark bars down the back, the shader's.
        if sp.bars && name == "back" && mid.z < 3.0 {
            coat.added.push(Added {
                style: 10,
                area: "back",
                tone: 0.55,
                scale: 0.85,
                a: 0.4,
                b: 0.0,
                seed: 3.0,
            });
        }
        coats[t] = Some(coat);
    }
    coats
}

/// What a ray or a sea turtle is shaped like.
pub struct RayShape {
    pub turtle: bool,
    pub build: f32,
    pub swim: f32,
    pub s: f64,
}

/// A closed curve through `points`, `n` points round it.
fn closed_curve(points: &[[f32; 2]], n: usize) -> Vec<[f32; 2]> {
    let m = points.len();
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32 * m as f32;
            let j = u.floor() as usize;
            let t = u - j as f32;
            let p = |k: isize| points[((j as isize + k).rem_euclid(m as isize)) as usize];
            let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
            let cr = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            [cr(p0[0], p1[0], p2[0], p3[0]), cr(p0[1], p1[1], p2[1], p3[1])]
        })
        .collect()
}

pub fn ray_mesh(sp: &RayShape, painter: &Painter, bones: &[Bone]) -> BodyMesh {
    let index: std::collections::HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // A turtle is drawn plain, a ray chunky and big-eyed.
    let (body_k, eye_k) = if sp.turtle { (1.0f32, 1.0f32) } else { (1.3, 1.6) };
    let k = sp.build * body_k;
    let y = sp.swim;
    let (bp, bh) = (ix("pelvis"), ix("head"));
    let wing = |side: &str, n: u32| ix(&format!("wing_0{n}_{side}"));
    let (w1l, w2l, w1r, w2r) = (wing("l", 1), wing("l", 2), wing("r", 1), wing("r", 2));
    // Which bones a point out across the wings follows.
    let skin_x = move |xx: f32| -> Skin {
        let (w1, w2) = if xx >= 0.0 { (w1l, w2l) } else { (w1r, w2r) };
        let a = xx.abs();
        if a < 0.6 {
            one(bp)
        } else if a < 1.2 {
            two(bp, w1, (1.2 - a) / 0.6)
        } else if a < 1.8 {
            one(w1)
        } else if a < 2.3 {
            two(w1, w2, (2.3 - a) / 0.5)
        } else {
            one(w2)
        }
    };

    if !sp.turtle {
        // A broad disk, domed in the middle and thinning to a fine edge.
        let edge: [[f32; 2]; 9] = [
            [0.0, 1.6],
            [0.8, 1.3],
            [1.8, 0.75],
            [2.6, 0.15],
            [3.0, -0.3],
            [2.5, -0.75],
            [1.5, -1.15],
            [0.6, -1.45],
            [0.0, -1.55],
        ];
        let mut outline: Vec<[f32; 2]> = edge.to_vec();
        outline.extend(edge[1..edge.len() - 1].iter().rev().map(|&[a, z]| [-a, z]));
        let rim = closed_curve(&outline, 48);
        let thick = 0.42 * k;
        let bands = 7;
        let point = |i: usize, r: f32, top: bool| -> Vec3 {
            let [a, z] = rim[i % rim.len()];
            let dome = (1.0 - r * r).max(0.0).powf(0.9);
            let h = if top { thick * dome } else { -thick * 0.5 * dome };
            Vec3::new(a * r, y + h, z * r)
        };
        for top in [true, false] {
            b.part = area(if top { "back" } else { "belly" });
            for j in 0..bands {
                let (r0, r1) = (j as f32 / bands as f32, (j + 1) as f32 / bands as f32);
                for i in 0..rim.len() {
                    let (a0, a1, b0, b1) = (
                        point(i, r0, top),
                        point(i + 1, r0, top),
                        point(i, r1, top),
                        point(i + 1, r1, top),
                    );
                    let s = |p: Vec3| skin_x(p.x);
                    if top {
                        b.tri([a0, b1, b0], [0.5; 3], [s(a0), s(b1), s(b0)]);
                        b.tri([a0, a1, b1], [0.5; 3], [s(a0), s(a1), s(b1)]);
                    } else {
                        b.tri([a0, b0, b1], [0.5; 3], [s(a0), s(b0), s(b1)]);
                        b.tri([a0, b1, a1], [0.5; 3], [s(a0), s(b1), s(a1)]);
                    }
                }
            }
        }
        // The dome's top at a place on the disk, and which way it faces there.
        let top_at = |px: f32, pz: f32| -> (f32, Vec3) {
            let h = |px: f32, pz: f32| {
                let ang = px.atan2(pz);
                let reach = rim
                    .iter()
                    .min_by(|a, b| {
                        let d = |p: &[f32; 2]| (p[0].atan2(p[1]) - ang).abs();
                        d(a).total_cmp(&d(b))
                    })
                    .map_or(1.0, |p| (p[0] * p[0] + p[1] * p[1]).sqrt());
                let r = (px * px + pz * pz).sqrt() / reach;
                thick * (1.0 - r * r).max(0.0).powf(0.9)
            };
            let (e, c) = (0.05, h(px, pz));
            let n = Vec3::new(-(h(px + e, pz) - c) / e, 1.0, -(h(px, pz + e) - c) / e).normalize();
            (y + c, n)
        };
        // Eyes set flush into the top toward the front, each on the faintest swell, a breathing
        // hole behind it.
        for s3 in [-1.0f32, 1.0] {
            let (px, pz) = (s3 * 0.38, 0.72);
            let (ty, n) = top_at(px, pz);
            let c = Vec3::new(px, ty, pz);
            b.part = area("back");
            b.egg(
                c - n * 0.015,
                Vec3::new(0.26, 0.035, 0.3) * eye_k.sqrt(),
                x,
                n,
                0.0,
                [0.5; 3],
                bh,
                16,
            );
            let out = (n + Vec3::new(s3 * 0.35, 0.0, 0.15)).normalize();
            eye(&mut b, c + n * 0.06, out, 0.1 * eye_k, Pupil::Round, 0.0, bh, bh);
            b.part = area("dark");
            let (hy, hn) = top_at(s3 * 0.36, 0.45);
            b.egg(
                Vec3::new(s3 * 0.36, hy + 0.004, 0.42),
                Vec3::new(0.06, 0.012, 0.09),
                x,
                hn,
                0.0,
                [0.5; 3],
                bp,
                8,
            );
        }
        // The tail, thick at the root and long, a barb on it.
        let mut pts = vec![(Vec3::new(0.0, y, -1.2), 0.24 * k, bp)];
        for (n, r) in [
            ("tail_01", 0.16),
            ("tail_02", 0.1),
            ("tail_03", 0.06),
            ("tail_end", 0.015),
        ] {
            pts.push((at(n), r * k, ix(n)));
        }
        b.part = area("back");
        for (i, w) in pts.windows(2).enumerate() {
            let ((a, ra, ba), (z, rz, bz)) = (w[0], w[1]);
            let _ = i;
            b.tube(
                a,
                z,
                x,
                8,
                &[0.0, 1.0],
                move |f| {
                    let r = ra + (rz - ra) * f;
                    (r, r * 0.8)
                },
                |_| [0.5; 3],
                move |f| if f < 0.5 { one(ba) } else { two(ba, bz, 1.5 - f) },
                false,
            );
            b.ball(z, Vec3::splat(rz), 0.0, [0.5; 3], bz, 8);
        }
        let barb = at("tail_02");
        b.part = area("fins");
        super::chain(
            &mut b,
            &[
                barb + Vec3::new(0.0, 0.1, 0.3),
                barb + Vec3::new(0.0, 0.17, -0.5),
                barb + Vec3::new(0.0, 0.2, -0.95),
            ],
            0.07,
            0.006,
            ix("tail_02"),
        );
    } else {
        // A sea turtle: a domed shell in plates over a flat pale underside, its rim a little
        // flared; a round head on a short neck; long front flippers and short back ones.
        let skin = |_: f32| one(bp);
        b.part = area("shell");
        b.tube(
            Vec3::new(0.0, y + 0.05, -1.5),
            Vec3::new(0.0, y + 0.05, 1.5),
            x,
            16,
            &[0.0, 0.08, 0.2, 0.4, 0.6, 0.8, 0.92, 1.0],
            move |f| {
                let r = (std::f32::consts::PI * f).sin().max(0.0).powf(0.6);
                (1.3 * k * r, 0.66 * k * r)
            },
            |_| [0.5; 3],
            skin,
            true,
        );
        b.part = area("belly");
        b.egg(
            Vec3::new(0.0, y - 0.12, 0.0),
            Vec3::new(1.15 * k, 0.28 * k, 1.35),
            x,
            up,
            0.0,
            [0.5; 3],
            bp,
            14,
        );
        let neck = Vec3::new(0.0, y + 0.02, 1.35);
        let head = Vec3::new(0.0, y + 0.1, 2.05);
        b.part = area("skin");
        b.tube(
            neck,
            head,
            x,
            10,
            &[0.0, 1.0],
            move |f| (0.3 * k * (1.0 - 0.15 * f), 0.26 * k),
            |_| [0.5; 3],
            move |_| one(bh),
            false,
        );
        b.egg(
            head + fwd * 0.1,
            Vec3::new(0.34 * k, 0.3 * k, 0.42 * k),
            x,
            up,
            0.1,
            [0.5; 3],
            bh,
            12,
        );
        b.part = area("beak");
        b.egg(
            head + fwd * 0.42 * k - up * 0.08,
            Vec3::new(0.18 * k, 0.14 * k, 0.15 * k),
            x,
            up,
            0.0,
            [0.5; 3],
            bh,
            8,
        );
        for s3 in [-1.0f32, 1.0] {
            eye(
                &mut b,
                head + Vec3::new(s3 * 0.28 * k, 0.1 * k, 0.2 * k),
                Vec3::new(s3, 0.25, 0.5),
                0.1 * k * eye_k,
                Pupil::Round,
                0.0,
                bh,
                bh,
            );
        }
        for side in ["l", "r"] {
            let s3 = if side == "l" { 1.0f32 } else { -1.0 };
            let (sh, wr) = (at(&format!("wing_01_{side}")), at(&format!("wing_02_{side}")));
            let (k1, k2) = (wing(side, 1), wing(side, 2));
            b.part = area("skin");
            fin(&mut b, sh, wr, fwd, 0.32 * k, 0.1 * k, move |_| two(k1, k2, 0.5));
            fin(
                &mut b,
                wr,
                wr + Vec3::new(s3 * 1.8, -0.05, -0.9),
                fwd,
                0.36 * k,
                0.07 * k,
                move |_| one(k2),
            );
            let t1 = ix("tail_01");
            fin(
                &mut b,
                Vec3::new(s3 * 0.7, y - 0.05, -1.0),
                Vec3::new(s3 * 1.45, y - 0.08, -1.65),
                fwd,
                0.25 * k,
                0.06 * k,
                move |_| two(bp, t1, 0.5),
            );
        }
        let t1 = ix("tail_01");
        b.part = area("skin");
        cone(
            &mut b,
            Vec3::new(0.0, y - 0.05, -1.35),
            Vec3::new(0.0, y - 0.08, -1.85),
            0.12 * k,
            t1,
        );
    }

    let coats = paint_ray(&b);
    finish(b, bones, sp.s, painter, None, &coats)
}

fn paint_ray(b: &Build) -> Vec<Option<Coat>> {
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
            // A shell's plates: a checker of two tones by which way each face looks.
            // A shell is the seams' darker color, its plates drawn over it by the shader.
            "shell" => {
                shade = 0.4;
                "back"
            }
            "skin" if n.y < -0.3 => "belly",
            "skin" => {
                shade = 1.15;
                "back"
            }
            "beak" => {
                shade = 0.7;
                "back"
            }
            "pupils" => "dark",
            a => a,
        };
        let mut coat = Coat::of(name, shade);
        if super::AREAS[part] == "shell" {
            // The plates: packed patches parted by narrow seams, each a little different.
            coat.added = vec![
                Added {
                    style: 4,
                    area: "back",
                    tone: 1.0,
                    scale: 0.75,
                    a: 1.0,
                    b: 0.0,
                    seed: 11.0,
                },
                Added {
                    style: 6,
                    area: "fins",
                    tone: 1.0,
                    scale: 0.6,
                    a: 0.15,
                    b: 0.0,
                    seed: 5.0,
                },
            ];
            coat.only_added = true;
        }
        coats[t] = Some(coat);
    }
    coats
}
