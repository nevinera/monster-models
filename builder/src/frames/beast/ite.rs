//! Elementals of many body plans on the new bodies (frames/ite.rs). The element shows in
//! the faces' wear: each face a color of its own from the element's palette, and fire glowing.

use std::f32::consts::TAU;

use glam::Vec3;

use super::super::super::body::{BodyMesh, Bone, flesh_wear_of};
use super::super::super::frames::ite::{BUBBLES, COLUMN, Kind, PODS, RINGS, SERPENT, STONES};
use super::super::super::paint::Painter;
use super::finish;
use super::shaug::{Kit, paint, side_of};

#[allow(clippy::too_many_arguments)]
pub fn mesh(
    kind: Kind,
    element: &str,
    glow: bool,
    build: f32,
    s: f64,
    painter: &Painter,
    bones: &[Bone],
) -> BodyMesh {
    let mut k = Kit::new(bones);
    let thick = 0.85 + 0.3 * build;
    let fire = glow;
    match kind {
        Kind::Orbit => orbit(&mut k, thick, fire),
        Kind::Spout => spout(&mut k, thick, fire),
        Kind::Serpent => serpent(&mut k, thick, fire),
        Kind::Cairn => cairn(&mut k, thick),
        Kind::Spider => spider(&mut k, thick),
        Kind::Shell => shell(&mut k, thick),
        Kind::Candle => candle(&mut k, thick, fire),
        Kind::Ooze => ooze(&mut k, thick, fire),
        Kind::Hound => hound(&mut k, thick, fire),
        Kind::Cloud => cloud(&mut k, thick),
        Kind::Bubbles => bubbles(&mut k, thick),
        Kind::Wave => wave(&mut k, thick),
    }
    let coats = paint(&k.b);
    let glows = std::mem::take(&mut k.b.glows);
    let mut flows = std::mem::take(&mut k.b.flows);
    for f in &mut flows {
        // Along and sway in feet as the body is grown.
        f[2] *= s as f32;
        f[4] *= s as f32;
    }
    let mut wear = flesh_wear_of(element, s);
    if let Some(w) = wear.as_mut() {
        // The candle's wax stays wax: only its flame is fire.
        w.only = Some(if kind == Kind::Candle {
            // A flowing flame keeps its own colors; a plain one wears the element.
            if glow {
                Vec::new()
            } else {
                vec!["mouth".to_string()]
            }
        } else {
            vec!["hide".to_string()]
        });
    }
    let mut out = finish(k.b, bones, s, painter, wear, &coats);
    if glows.iter().any(|g| *g) {
        out.glows = glows;
    }
    out.flows = flows;
    out
}

/// A vein of lava along `points`, `r` round, on `bone`: a flowing surface, its pattern creeping
/// along it.
fn vein(k: &mut Kit, points: &[Vec3], r: f32, bone: u16, seed: u32) {
    const SIDES: usize = 6;
    let mut length = vec![0.0f32];
    for w in points.windows(2) {
        length.push(length.last().unwrap() + (w[1] - w[0]).length());
    }
    let total = length.last().copied().unwrap_or(1.0).max(1e-3);
    let corner = |i: usize, j: usize| {
        let run = (points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let x = (side_of(run) - run * side_of(run).dot(run)).normalize();
        let z = run.cross(x);
        let a = TAU * j as f32 / SIDES as f32;
        let at = points[i] + (x * a.cos() + z * a.sin()) * r;
        (
            at,
            [
                2.0,
                j as f32 / SIDES as f32,
                length[i],
                length[i] / total,
                0.0,
                seed as f32,
            ],
        )
    };
    k.b.part = super::area("body");
    let skin = super::super::super::toon::one(bone);
    for i in 0..points.len() - 1 {
        for j in 0..SIDES {
            let (a, fa) = corner(i, j);
            let (b, fb) = corner(i, j + 1);
            let (c, fc) = corner(i + 1, j + 1);
            let (d, fd) = corner(i + 1, j);
            k.b.flow_tri([a, b, c], [skin; 3], [fa, fb, fc]);
            k.b.flow_tri([a, c, d], [skin; 3], [fa, fc, fd]);
        }
    }
}

/// A tongue of flame from `base` toward `dir`, `len` long and `r` round at its widest, bending
/// toward `bend` as it rises, on `bone`: a flowing surface whose pattern climbs it, eaten away
/// toward its tip.
#[allow(clippy::too_many_arguments)]
fn tongue(
    k: &mut Kit,
    base: Vec3,
    dir: Vec3,
    bend: Vec3,
    len: f32,
    r: f32,
    bone: u16,
    part: &str,
    seed: u32,
) {
    const RINGS: usize = 7;
    const SIDES: usize = 8;
    let dir = dir.normalize();
    let side = side_of(dir);
    let x = (side - dir * side.dot(dir)).normalize();
    let z = dir.cross(x);
    let at = |f: f32| base + dir * (len * f) + bend * (len * 0.35 * f * f);
    // Widest a quarter of the way up, to a point.
    let radius = |f: f32| r * ((f / 0.25).min(1.0).sqrt() * 0.6 + 0.4) * (1.0 - f).powf(0.7);
    let corner = |i: usize, j: usize| {
        let f = i as f32 / (RINGS - 1) as f32;
        let a = TAU * j as f32 / SIDES as f32;
        let out = x * a.cos() + z * a.sin();
        (
            at(f) + out * radius(f).max(0.004),
            [1.0, j as f32 / SIDES as f32, len * f, f, len * 0.18, seed as f32],
        )
    };
    k.b.part = super::area(part);
    let skin = super::super::super::toon::one(bone);
    for i in 0..RINGS - 1 {
        for j in 0..SIDES {
            let (a, fa) = corner(i, j);
            let (b, fb) = corner(i, j + 1);
            let (c, fc) = corner(i + 1, j + 1);
            let (d, fd) = corner(i + 1, j);
            k.b.flow_tri([a, b, c], [skin; 3], [fa, fb, fc]);
            k.b.flow_tri([a, c, d], [skin; 3], [fa, fc, fd]);
        }
    }
}

/// A fire of tongues rising from `base`, `r` across and `len` tall: an outer ring in `outer`'s
/// color, an inner few in `inner`'s, leaning back by `lean`.
#[allow(clippy::too_many_arguments)]
fn blaze(
    k: &mut Kit,
    base: Vec3,
    up: Vec3,
    lean: Vec3,
    r: f32,
    len: f32,
    bone: u16,
    outer: &str,
    inner: &str,
    seed: u32,
) {
    let up = up.normalize();
    let x = side_of(up);
    let x = (x - up * x.dot(up)).normalize();
    let z = up.cross(x);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0 + 0.4;
        let out = x * a.cos() + z * a.sin();
        let l = len * (0.65 + 0.3 * ((i * 5 + seed as usize) % 4) as f32 / 3.0);
        tongue(
            k,
            base + out * (r * 0.55),
            up + out * 0.25,
            lean - out * 0.3,
            l,
            r * 0.5,
            bone,
            outer,
            seed + i as u32,
        );
    }
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0;
        let out = x * a.cos() + z * a.sin();
        tongue(
            k,
            base + out * (r * 0.18),
            up,
            lean,
            len * (0.55 + 0.15 * i as f32),
            r * 0.42,
            bone,
            inner,
            seed + 10 + i as u32,
        );
    }
}

/// Two glowing eyes facing `d`, `w` wide and `gap` apart, on `bone`.
fn eyes(k: &mut Kit, c: Vec3, d: Vec3, w: f32, gap: f32, bone: u16) {
    let side = Vec3::Y.cross(d.normalize()).normalize_or(Vec3::X);
    for s in [-1.0f32, 1.0] {
        k.slit(c + side * (s * gap), d, w, -s * 0.3, bone);
    }
}

fn orbit(k: &mut Kit, thick: f32, fire: bool) {
    let bb = k.ix("body");
    let c = k.at("body");
    // A white-hot core, glowing through a shell of the element.
    k.b.glowing = fire;
    k.ball(c, Vec3::splat(0.55 * thick), bb, "threads", 14);
    k.b.glowing = false;
    for i in 0..14 {
        let a = i as f32 * 2.4;
        let y = (i as f32 * 0.7).sin() * 0.55;
        let d = Vec3::new(a.cos() * (1.0 - y * y).sqrt(), y, a.sin() * (1.0 - y * y).sqrt());
        k.egg(
            c + d * (0.62 * thick),
            Vec3::new(0.22, 0.16, 0.2) * thick,
            d.cross(Vec3::Y).normalize_or(Vec3::X),
            d,
            0.0,
            bb,
            "body",
            6,
        );
    }
    eyes(k, c + Vec3::new(0.0, 0.12, 0.62 * thick), Vec3::Z, 0.13, 0.2, bb);
    if fire {
        // Flames licking up off the core, round its crown and sides.
        for i in 0..9 {
            let a = TAU * i as f32 / 9.0;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let at = c + out * (0.45 * thick) + Vec3::Y * (0.25 * thick);
            let part = if i % 3 == 0 { "eyes" } else { "threads" };
            tongue(
                k,
                at,
                out * 0.4 + Vec3::Y,
                Vec3::Y,
                0.8 + 0.3 * (i % 2) as f32,
                0.2 * thick,
                bb,
                part,
                i as u32,
            );
        }
    }
    // Coals and cinders riding three tilted rings, big and small.
    for r in 0..RINGS {
        let rb = k.ix(&format!("ring_{r}"));
        let radius = [1.35, 1.75, 1.15][r];
        let n = [7, 9, 5][r];
        for i in 0..n {
            let a = TAU * i as f32 / n as f32 + r as f32;
            let size = 0.12 + 0.12 * ((i * 7 + r * 3) % 5) as f32 / 4.0;
            let p = c + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius);
            let up = Vec3::new((a * 3.0).sin(), 1.0, (a * 2.0).cos()).normalize();
            k.egg(
                p,
                Vec3::new(size * 1.2, size, size * 0.9) * thick,
                Vec3::X,
                up,
                0.2,
                rb,
                "body",
                6,
            );
        }
    }
}

fn spout(k: &mut Kit, thick: f32, glow: bool) {
    k.b.glowing = glow;
    // A twisting column widening upward, banded so its turning shows.
    for i in 0..COLUMN {
        let n = format!("col_{i}");
        let (p, b) = (k.at(&n), k.ix(&n));
        let r0 = (0.32 + 0.14 * i as f32) * thick;
        let r1 = (0.32 + 0.14 * (i + 1) as f32) * thick;
        let top = p + Vec3::Y * 1.05;
        k.b.part = super::area("body");
        k.b.tube(
            p,
            top,
            Vec3::X,
            9,
            &[0.0, 0.5, 1.0],
            move |f| {
                let r = r0 + (r1 - r0) * f;
                (r, r * 0.92)
            },
            |_| [0.5; 3],
            move |_| super::super::super::toon::one(b),
            false,
        );
        // A spiral band of spray round it.
        for j in 0..5 {
            let a = TAU * j as f32 / 5.0 + i as f32 * 0.9;
            let y = 0.2 + 0.17 * j as f32;
            let rr = r0 + (r1 - r0) * (y / 1.05);
            k.egg(
                p + Vec3::new(a.cos() * rr, y, a.sin() * rr),
                Vec3::new(0.16, 0.08, 0.12) * thick,
                Vec3::new(-a.sin(), 0.3, a.cos()),
                Vec3::new(a.cos(), 0.0, a.sin()),
                0.0,
                b,
                "teeth",
                6,
            );
        }
    }
    // Foam churning round its foot, spray bursting from its top.
    let base = k.at("col_0");
    let b0 = k.ix("body");
    for j in 0..9 {
        let a = TAU * j as f32 / 9.0;
        k.egg(
            base + Vec3::new(a.cos() * 0.55, 0.05, a.sin() * 0.55),
            Vec3::new(0.3, 0.14, 0.24),
            Vec3::new(-a.sin(), 0.0, a.cos()),
            Vec3::Y,
            0.0,
            b0,
            "teeth",
            7,
        );
    }
    let last = format!("col_{}", COLUMN - 1);
    let (tp, tb) = (k.at(&last) + Vec3::Y * 1.05, k.ix(&last));
    let rt = (0.32 + 0.14 * COLUMN as f32) * thick;
    for j in 0..10 {
        let a = TAU * j as f32 / 10.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        k.ball(
            tp + out * (rt * 0.95) + Vec3::Y * (0.1 + 0.2 * (j % 3) as f32),
            Vec3::new(0.28, 0.2, 0.28),
            tb,
            "teeth",
            7,
        );
        k.ball(
            tp + out * (rt * 1.25) + Vec3::Y * (0.45 + 0.15 * (j % 2) as f32),
            Vec3::splat(0.13),
            tb,
            "teeth",
            6,
        );
    }
    k.b.glowing = false;
    let eb = k.ix("col_4");
    let ep = k.at("col_4") + Vec3::new(0.0, 0.45, (0.32 + 0.14 * 4.4) * thick);
    eyes(k, ep, Vec3::Z, 0.15, 0.24, eb);
}

fn serpent(k: &mut Kit, thick: f32, glow: bool) {
    // The body through its points, thick at the base, crusted, cracks glowing between.
    let names: Vec<(String, usize)> = (0..SERPENT.len())
        .map(|i| {
            if i < 4 {
                (format!("tail_{}", 3 - i), i)
            } else if i == 4 {
                ("body".to_string(), i)
            } else {
                (format!("neck_{}", i - 5), i)
            }
        })
        .collect();
    let radius = |i: usize| -> f32 {
        let r = [0.1, 0.2, 0.32, 0.42, 0.5, 0.45, 0.38, 0.34, 0.3][i];
        r * thick
    };
    for w in 0..SERPENT.len() - 1 {
        let (a, z) = (k.at(&names[w].0), k.at(&names[w + 1].0));
        // Each piece rides the bone at its end nearer the body, which turns it about that joint.
        let bone = if w < 4 {
            k.ix(&names[w + 1].0)
        } else {
            k.ix(&names[w].0)
        };
        k.seg(a, z, radius(w), radius(w + 1), bone, "dark", 8);
        // Seams of glowing rock: a ring where each piece meets the next, and cracks between.
        let along = (z - a).normalize();
        let up = (Vec3::Y - along * Vec3::Y.dot(along)).normalize_or(Vec3::Z);
        let side = along.cross(up);
        let r = radius(w);
        let len = (z - a).length();
        let cracks: Vec<[Vec3; 3]> = (0..3)
            .map(|q| {
                let ang = TAU * (q as f32 + 0.3 * w as f32) / 3.0;
                let out = up * ang.cos() + side * ang.sin();
                [
                    a + along * (len * 0.12) + out * (r * 0.98),
                    a + along * (len * 0.5) + (out + side * 0.3).normalize() * (r * 0.98),
                    a + along * (len * 0.88) + out * ((radius(w + 1) + r) * 0.49),
                ]
            })
            .collect();
        if glow {
            // Lava flowing slowly in the seams, round each joint and along the cracks.
            let ring: Vec<Vec3> = (0..=12)
                .map(|q| {
                    let ang = TAU * q as f32 / 12.0;
                    a + (up * ang.cos() + side * ang.sin()) * (r * 1.0)
                })
                .collect();
            vein(k, &ring, r * 0.13, bone, w as u32 * 7);
            for (q, c) in cracks.iter().enumerate() {
                vein(k, c, r * 0.11, bone, w as u32 * 7 + 1 + q as u32);
            }
        } else {
            k.egg(
                a,
                Vec3::new(r * 1.04, r * 0.12, r * 1.04),
                side,
                along,
                0.0,
                bone,
                "body",
                9,
            );
            for c in &cracks {
                k.seg(c[0], c[1], r * 0.08, r * 0.08, bone, "body", 4);
                k.seg(c[1], c[2], r * 0.08, r * 0.06, bone, "body", 4);
            }
        }
    }
    // A blunt wedge of a head, jaw hinged, glowing eyes.
    let head = k.at("neck_3");
    let hb = k.ix("neck_3");
    let jb = k.ix("jaw");
    let fwd = Vec3::new(0.0, -0.1, 1.0).normalize();
    k.egg(
        head + fwd * 0.1,
        Vec3::new(0.42, 0.3, 0.6) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        hb,
        "dark",
        10,
    );
    k.b.glowing = glow;
    k.egg(
        head + fwd * 0.2 - Vec3::Y * 0.22,
        Vec3::new(0.34, 0.14, 0.5) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        jb,
        "body",
        10,
    );
    k.b.glowing = false;
    eyes(k, head + Vec3::new(0.0, 0.18, 0.4), fwd, 0.1, 0.22, hb);
    for s in [-1.0f32, 1.0] {
        let base = head + Vec3::new(s * 0.25, 0.22, -0.2);
        k.cone(base, base + Vec3::new(s * 0.2, 0.3, -0.45), 0.09, hb, "dark");
    }
}

fn cairn(k: &mut Kit, thick: f32) {
    for (i, (_, w, h)) in STONES.iter().enumerate() {
        let n = format!("stone_{i}");
        let (p, b) = (k.at(&n), k.ix(&n));
        let tilt = Vec3::new(0.12 * (i as f32 * 1.7).sin(), 1.0, 0.1 * (i as f32 * 2.3).cos()).normalize();
        k.egg(
            p,
            Vec3::new(*w as f32 * thick, *h as f32, *w as f32 * 0.85 * thick),
            Vec3::new(1.0, 0.0, 0.2 * i as f32).normalize(),
            tilt,
            -0.1,
            b,
            "body",
            9,
        );
        // Moss on some.
        if i % 2 == 0 {
            k.egg(
                p + tilt * (*h as f32 * 0.7),
                Vec3::new(*w as f32 * 0.6, 0.06, *w as f32 * 0.5),
                Vec3::X,
                tilt,
                0.0,
                b,
                "threads",
                7,
            );
        }
    }
    // A single glowing eye cut into the top stone.
    let top = format!("stone_{}", STONES.len() - 1);
    let (tp, tb) = (k.at(&top), k.ix(&top));
    k.slit(tp + Vec3::new(0.0, 0.02, 0.4), Vec3::Z, 0.2, 0.0, tb);
    // Floating fists of stone, and two flat stones for feet.
    for s in ["l", "r"] {
        let (h, hb) = (k.at(&format!("hand_{s}")), k.ix(&format!("hand_{s}")));
        k.egg(
            h,
            Vec3::new(0.35, 0.3, 0.32),
            Vec3::X,
            Vec3::new(0.2, 1.0, 0.1),
            0.0,
            hb,
            "body",
            8,
        );
        k.egg(
            h + Vec3::new(0.0, -0.3, 0.1),
            Vec3::new(0.22, 0.2, 0.22),
            Vec3::X,
            Vec3::Y,
            0.0,
            hb,
            "body",
            7,
        );
        let (f, fb) = (k.at(&format!("foot_{s}")), k.ix(&format!("foot_{s}")));
        k.egg(
            f + Vec3::new(0.0, 0.0, 0.1),
            Vec3::new(0.32, 0.14, 0.42),
            Vec3::X,
            Vec3::Y,
            0.0,
            fb,
            "body",
            8,
        );
    }
}

fn spider(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // A rough geode, split open on top, crystals bursting out.
    k.egg(
        c,
        Vec3::new(0.85, 0.6, 1.0) * thick,
        Vec3::X,
        Vec3::Y,
        0.15,
        bb,
        "body",
        10,
    );
    k.egg(
        c + Vec3::Y * 0.4,
        Vec3::new(0.6, 0.18, 0.75) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        10,
    );
    k.b.glowing = true;
    for i in 0..9 {
        let a = i as f32 * 2.3;
        let r = 0.15 + 0.35 * ((i * 5) % 7) as f32 / 6.0;
        let base = c + Vec3::new(a.cos() * r * 0.9, 0.38, a.sin() * r * 1.1);
        let len = 0.4 + 0.5 * ((i * 3) % 5) as f32 / 4.0;
        let dir = Vec3::new(a.cos() * 0.4, 1.0, a.sin() * 0.4).normalize();
        k.b.part = super::area("threads");
        k.b.tube(
            base,
            base + dir * len,
            side_of(dir),
            6,
            &[0.0, 0.8, 1.0],
            move |f| {
                let w = if f < 0.8 {
                    0.11
                } else {
                    0.11 * (1.0 - (f - 0.8) / 0.2) + 0.005
                };
                (w, w)
            },
            |_| [0.5; 3],
            move |_| super::super::super::toon::one(bb),
            true,
        );
    }
    // A cluster of small glowing gem eyes in front.
    for (x, y, r) in [
        (-0.18, 0.1, 0.09),
        (0.18, 0.1, 0.09),
        (0.0, 0.22, 0.07),
        (-0.32, 0.25, 0.05),
        (0.32, 0.25, 0.05),
    ] {
        k.ball(c + Vec3::new(x, y, 0.95 * thick), Vec3::splat(r), bb, "eyes", 6);
    }
    k.b.glowing = false;
    // Legs of long crystal prisms, pointed.
    for i in 0..3 {
        for s in ["l", "r"] {
            let (a, m, t) = (
                format!("leg_{i}_{s}"),
                format!("leg_{i}_1_{s}"),
                format!("leg_{i}_2_{s}"),
            );
            let (pa, pm, pt) = (k.at(&a), k.at(&m), k.at(&t));
            let (ba, bm) = (k.ix(&a), k.ix(&m));
            k.b.part = super::area("threads");
            k.b.tube(
                pa,
                pm,
                side_of(pm - pa),
                6,
                &[0.0, 1.0],
                |_| (0.09, 0.09),
                |_| [0.5; 3],
                move |_| super::super::super::toon::one(ba),
                false,
            );
            k.ball(pm, Vec3::splat(0.12), bm, "body", 6);
            k.b.part = super::area("threads");
            k.b.tube(
                pm,
                pt,
                side_of(pt - pm),
                6,
                &[0.0, 0.85, 1.0],
                |f| {
                    let w = if f < 0.85 {
                        0.085
                    } else {
                        0.085 * (1.0 - (f - 0.85) / 0.15) + 0.004
                    };
                    (w, w)
                },
                |_| [0.5; 3],
                move |_| super::super::super::toon::one(bm),
                true,
            );
        }
    }
}

fn shell(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // An empty breastplate and pauldrons, dark inside.
    k.egg(
        c + Vec3::Y * 0.65,
        Vec3::new(0.85, 0.95, 0.55) * thick,
        Vec3::X,
        Vec3::Y,
        -0.25,
        bb,
        "claws",
        12,
    );
    k.egg(
        c + Vec3::Y * 1.55,
        Vec3::new(0.38, 0.1, 0.25),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        8,
    );
    k.egg(
        c - Vec3::Y * 0.25,
        Vec3::new(0.65, 0.25, 0.45) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "claws",
        10,
    );
    for s in [-1.0f32, 1.0] {
        k.egg(
            c + Vec3::new(s * 0.95, 1.3, 0.0),
            Vec3::new(0.45, 0.25, 0.42),
            Vec3::new(1.0, -s * 0.4, 0.0),
            Vec3::new(s * 0.4, 1.0, 0.0),
            0.0,
            bb,
            "claws",
            8,
        );
    }
    // A helm with a glowing visor slit, floating apart.
    let (h, hb) = (k.at("helm"), k.ix("helm"));
    k.egg(
        h + Vec3::Y * 0.25,
        Vec3::new(0.45, 0.55, 0.5),
        Vec3::X,
        Vec3::Y,
        0.15,
        hb,
        "claws",
        10,
    );
    k.cone(
        h + Vec3::Y * 0.6,
        h + Vec3::Y * 1.0 - Vec3::Z * 0.1,
        0.06,
        hb,
        "threads",
    );
    k.slit(h + Vec3::new(0.0, 0.28, 0.48), Vec3::Z, 0.32, 0.0, hb);
    // Gauntlets and greaves hanging in the air where hands and legs would be.
    for s in ["l", "r"] {
        let (g, gb) = (k.at(&format!("gauntlet_{s}")), k.ix(&format!("gauntlet_{s}")));
        let sx = g.x.signum();
        k.seg(g + Vec3::Y * 0.6, g, 0.24, 0.2, gb, "claws", 8);
        k.mitt(
            g - Vec3::Y * 0.2,
            Vec3::new(0.0, -1.0, 0.3),
            Vec3::new(-sx, 0.0, 0.0),
            0.3,
            gb,
            "claws",
        );
        let (l, lb) = (k.at(&format!("greave_{s}")), k.ix(&format!("greave_{s}")));
        k.seg(l, l - Vec3::Y * 0.9, 0.24, 0.2, lb, "claws", 8);
        k.egg(
            l - Vec3::Y * 1.05 + Vec3::Z * 0.15,
            Vec3::new(0.24, 0.16, 0.4),
            Vec3::X,
            Vec3::Y,
            0.0,
            lb,
            "claws",
            8,
        );
    }
    // The wind inside: a spiral of wisps from the feet to the helm, turning.
    let (w, wb) = (k.at("wind"), k.ix("wind"));
    for i in 0..34 {
        let f = i as f32 / 33.0;
        let a = f * TAU * 3.0;
        let y = -2.9 + 5.4 * f;
        let r = 0.18 + 0.3 * (f * std::f32::consts::PI).sin();
        let p = w + Vec3::new(a.cos() * r, y, a.sin() * r);
        k.egg(
            p,
            Vec3::new(0.3, 0.09, 0.14),
            Vec3::new(-a.sin(), 0.15, a.cos()),
            Vec3::Y,
            0.0,
            wb,
            "body",
            6,
        );
    }
}

fn candle(k: &mut Kit, thick: f32, glow: bool) {
    let bb = k.ix("body");
    let c = k.at("body");
    // A pillar of wax, its top melted lopsided, drips down its sides and a puddle at its foot.
    // Started high enough that its rounded foot rests on the puddle.
    k.seg(
        c + Vec3::Y * 0.55,
        c + Vec3::Y * 3.3,
        0.72 * thick,
        0.66 * thick,
        bb,
        "teeth",
        12,
    );
    k.egg(
        c + Vec3::Y * 3.3,
        Vec3::new(0.66 * thick, 0.14, 0.66 * thick),
        Vec3::X,
        Vec3::new(0.1, 1.0, 0.05),
        0.0,
        bb,
        "teeth",
        12,
    );
    k.egg(
        c + Vec3::Y * 0.02,
        Vec3::new(1.2, 0.08, 1.1),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "teeth",
        12,
    );
    for i in 0..9 {
        let a = i as f32 * 2.1;
        let len = 0.4 + 0.9 * ((i * 4) % 7) as f32 / 6.0;
        let top = 3.4 - 0.1 * (i % 3) as f32;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        k.egg(
            c + out * (0.68 * thick) + Vec3::Y * (top - len * 0.5),
            Vec3::new(0.1, len * 0.5, 0.08),
            out.cross(Vec3::Y),
            Vec3::Y,
            -0.4,
            bb,
            "teeth",
            6,
        );
    }
    // Stubby arms of wax, dripping.
    for s in ["l", "r"] {
        let (a, ab) = (k.at(&format!("arm_{s}")), k.ix(&format!("arm_{s}")));
        let sx = a.x.signum();
        let end = a + Vec3::new(sx * 0.5, -0.65, 0.25);
        k.seg(a, end, 0.2, 0.16, ab, "teeth", 8);
        k.egg(
            end - Vec3::Y * 0.15,
            Vec3::new(0.1, 0.22, 0.1),
            Vec3::X,
            Vec3::Y,
            -0.4,
            ab,
            "teeth",
            6,
        );
    }
    // The flame: a teardrop of fire, a hot core, a dark face in it, the wick under it.
    let (f, fb) = (k.at("flame"), k.ix("flame"));
    k.seg(f - Vec3::Y * 0.15, f + Vec3::Y * 0.25, 0.05, 0.04, fb, "dark", 5);
    if glow {
        blaze(
            k,
            f + Vec3::Y * 0.1,
            Vec3::Y,
            Vec3::ZERO,
            0.9 * thick,
            2.1,
            fb,
            "threads",
            "eyes",
            3,
        );
    } else {
        k.egg(
            f + Vec3::Y * 0.8,
            Vec3::new(0.55, 0.95, 0.5) * thick,
            Vec3::X,
            Vec3::Y,
            -0.55,
            fb,
            "threads",
            12,
        );
        k.cone(f + Vec3::Y * 1.5, f + Vec3::Y * 2.05, 0.25, fb, "threads");
    }
    for s in [-1.0f32, 1.0] {
        k.egg(
            f + Vec3::new(s * 0.17, 0.95, 0.45 * thick),
            Vec3::new(0.1, 0.06, 0.05),
            Vec3::X,
            Vec3::new(-s * 0.4, 1.0, 0.0),
            0.0,
            fb,
            "dark",
            6,
        );
    }
    k.egg(
        f + Vec3::new(0.0, 0.62, 0.48 * thick),
        Vec3::new(0.14, 0.09, 0.05),
        Vec3::X,
        Vec3::Y,
        0.0,
        fb,
        "dark",
        6,
    );
}

fn ooze(k: &mut Kit, thick: f32, glow: bool) {
    let bb = k.ix("body");
    let c = k.at("body");
    k.b.glowing = glow;
    // A heap that slumps, a skirt spreading round it, stones half sunk in it.
    k.egg(
        c + Vec3::Y * 0.1,
        Vec3::new(1.3, 0.95, 1.2) * thick,
        Vec3::X,
        Vec3::Y,
        -0.35,
        bb,
        "body",
        14,
    );
    k.egg(
        c + Vec3::new(0.15, 0.85, -0.1),
        Vec3::new(0.7, 0.5, 0.65),
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        10,
    );
    k.egg(
        c - Vec3::Y * 0.7,
        Vec3::new(1.75, 0.12, 1.6) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "body",
        14,
    );
    for (x, y, z, r) in [
        (0.7, 0.3, 0.8, 0.22),
        (-0.9, 0.0, 0.5, 0.18),
        (0.2, 0.9, 0.55, 0.16),
        (-0.4, 0.6, -0.8, 0.25),
        (1.0, -0.2, -0.5, 0.2),
    ] {
        k.egg(
            c + Vec3::new(x, y, z),
            Vec3::new(r, r * 0.8, r * 0.9),
            Vec3::X,
            Vec3::new(0.3, 1.0, 0.1),
            0.0,
            bb,
            "dark",
            6,
        );
    }
    k.b.glowing = false;
    // Eyes floating in it on short stalks.
    let (e, eb) = (k.at("eyes"), k.ix("eyes"));
    for s in [-1.0f32, 1.0] {
        let p = e + Vec3::new(s * 0.3, 0.1 + 0.08 * s, 0.35);
        k.seg(
            e - Vec3::Y * 0.3 + Vec3::X * (s * 0.2),
            p,
            0.07,
            0.05,
            eb,
            "body",
            6,
        );
        k.stare(p, Vec3::new(s * 0.2, 0.1, 1.0), 0.14, eb);
    }
    // Pseudopods pulling it along.
    for i in 0..PODS {
        let n = format!("pod_{i}");
        let (p, b) = (k.at(&n), k.ix(&n));
        let out = Vec3::new(p.x, 0.0, p.z).normalize();
        let tip = p + out * 1.1 - Vec3::Y * 0.45;
        k.seg(p, tip, 0.32, 0.12, b, "body", 8);
        k.ball(tip, Vec3::new(0.16, 0.08, 0.16), b, "body", 6);
    }
}

fn hound(k: &mut Kit, thick: f32, fire: bool) {
    let (pb, cb, hb, jb) = (k.ix("body"), k.ix("chest"), k.ix("head"), k.ix("jaw"));
    let (p, ch, h) = (k.at("pelvis"), k.at("chest"), k.at("head"));
    k.b.glowing = fire;
    k.egg(
        p + Vec3::Z * 0.1,
        Vec3::new(0.5, 0.48, 0.7) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        pb,
        "body",
        10,
    );
    k.egg(
        ch,
        Vec3::new(0.6, 0.68, 0.72) * thick,
        Vec3::X,
        Vec3::new(0.0, 1.0, 0.3),
        0.15,
        cb,
        "body",
        12,
    );
    k.seg(
        ch + Vec3::new(0.0, 0.3, 0.3),
        h,
        0.3 * thick,
        0.24 * thick,
        cb,
        "body",
        8,
    );
    // A long wedge of a head, jaw open, ember eyes.
    k.egg(
        h + Vec3::new(0.0, 0.0, 0.2),
        Vec3::new(0.36, 0.34, 0.58),
        Vec3::X,
        Vec3::Y,
        0.0,
        hb,
        "body",
        10,
    );
    k.egg(
        h + Vec3::new(0.0, -0.18, 0.4),
        Vec3::new(0.2, 0.08, 0.36),
        Vec3::X,
        Vec3::Y,
        0.0,
        jb,
        "body",
        8,
    );
    k.b.glowing = false;
    k.egg(
        h + Vec3::new(0.0, -0.1, 0.5),
        Vec3::new(0.17, 0.06, 0.3),
        Vec3::X,
        Vec3::Y,
        0.0,
        hb,
        "dark",
        8,
    );
    eyes(
        k,
        h + Vec3::new(0.0, 0.12, 0.45),
        Vec3::new(0.0, 0.0, 1.0),
        0.08,
        0.16,
        hb,
    );
    // A mane of flame tongues down its neck and back, licking up and back.
    k.b.glowing = fire;
    for i in 0..10 {
        let f = i as f32 / 9.0;
        let at = h.lerp(p, f) + Vec3::Y * (0.32 - 0.05 * f);
        let bone = if f < 0.3 {
            hb
        } else if f < 0.7 {
            cb
        } else {
            pb
        };
        let len = 0.45 + 0.35 * ((i * 3) % 4) as f32 / 3.0;
        if fire {
            tongue(
                k,
                at - Vec3::Y * 0.1,
                Vec3::new(0.06 * (i as f32).sin(), 1.0, -0.25),
                -Vec3::Z,
                len * 1.5,
                0.2,
                bone,
                "threads",
                i as u32,
            );
        } else {
            k.cone(
                at,
                at + Vec3::new(0.06 * (i as f32).sin(), len, -0.3 * len),
                0.14,
                bone,
                "threads",
            );
        }
    }
    // Ears like two flames.
    for s in [-1.0f32, 1.0] {
        let base = h + Vec3::new(s * 0.15, 0.22, 0.0);
        k.cone(base, base + Vec3::new(s * 0.1, 0.4, -0.15), 0.08, hb, "threads");
    }
    k.b.glowing = false;
    // Charred legs, glowing paws.
    for leg in ["front", "back"] {
        for s in ["l", "r"] {
            let (a, m, t) = (
                format!("{leg}_{s}"),
                format!("{leg}_1_{s}"),
                format!("{leg}_2_{s}"),
            );
            k.limb(&a, &m, 0.22 * thick, 0.16 * thick, "dark");
            k.limb(&m, &t, 0.16 * thick, 0.12 * thick, "dark");
            let pt = k.at(&t);
            k.b.glowing = fire;
            k.egg(
                pt + Vec3::new(0.0, 0.02, 0.06),
                Vec3::new(0.12, 0.07, 0.16),
                Vec3::X,
                Vec3::Y,
                0.0,
                k.ix(&m),
                "body",
                6,
            );
            k.b.glowing = false;
        }
    }
    // A tail of flame.
    let (t, tb) = (k.at("tail"), k.ix("tail"));
    k.b.glowing = fire;
    if fire {
        tongue(
            k,
            t,
            Vec3::new(0.0, 0.5, -0.8),
            Vec3::Y,
            1.3,
            0.24,
            tb,
            "threads",
            20,
        );
        tongue(
            k,
            t,
            Vec3::new(0.15, 0.7, -0.7),
            Vec3::Y,
            0.9,
            0.16,
            tb,
            "eyes",
            21,
        );
    } else {
        k.cone(t, t + Vec3::new(0.0, 0.5, -0.8), 0.16, tb, "threads");
    }
    k.b.glowing = false;
}

fn cloud(k: &mut Kit, thick: f32) {
    let bb = k.ix("body");
    let c = k.at("body");
    // Billows of cloud, darker below.
    for (x, y, z, r) in [
        (0.0, 0.2, 0.0, 1.15),
        (1.0, 0.0, 0.2, 0.85),
        (-1.0, 0.05, 0.1, 0.9),
        (0.4, 0.75, -0.2, 0.8),
        (-0.5, 0.7, 0.2, 0.75),
        (0.0, 0.1, 0.85, 0.7),
        (0.2, -0.1, -0.9, 0.75),
        (1.6, -0.2, -0.3, 0.55),
        (-1.65, -0.1, -0.2, 0.55),
    ] {
        k.ball(
            c + Vec3::new(x, y, z),
            Vec3::new(r, r * 0.75, r) * thick,
            bb,
            "body",
            10,
        );
    }
    k.egg(
        c - Vec3::Y * 0.45,
        Vec3::new(1.9, 0.35, 1.3) * thick,
        Vec3::X,
        Vec3::Y,
        0.0,
        bb,
        "dark",
        12,
    );
    eyes(k, c + Vec3::new(0.0, 0.2, 1.45), Vec3::Z, 0.2, 0.32, bb);
    // Legs of lightning, glowing zigzags.
    k.b.glowing = true;
    for s in ["l", "r"] {
        let names = [
            format!("leg_{s}"),
            format!("leg_1_{s}"),
            format!("leg_2_{s}"),
            format!("leg_3_{s}"),
        ];
        for w in 0..3 {
            let (a, z, b) = (k.at(&names[w]), k.at(&names[w + 1]), k.ix(&names[w]));
            k.seg(a, z, 0.1, 0.08, b, "eyes", 5);
        }
        let (tip, tb) = (k.at(&names[3]), k.ix(&names[2]));
        k.ball(tip, Vec3::new(0.25, 0.06, 0.25), tb, "eyes", 6);
    }
    k.b.glowing = false;
    // Rain hanging under it in lines.
    for i in 0..12 {
        let a = i as f32 * 2.4;
        let r = 0.4 + 1.1 * ((i * 5) % 7) as f32 / 6.0;
        let top = c + Vec3::new(a.cos() * r, -0.6, a.sin() * r * 0.7);
        k.seg(
            top,
            top - Vec3::Y * (1.2 + 0.6 * (i % 3) as f32),
            0.025,
            0.02,
            bb,
            "teeth",
            4,
        );
    }
}

fn bubbles(k: &mut Kit, thick: f32) {
    for (i, (_, r)) in BUBBLES.iter().enumerate() {
        let n = format!("bub_{i}");
        let (p, b) = (k.at(&n), k.ix(&n));
        let r = *r as f32 * thick;
        let part = ["body", "belly", "skin"][i % 3];
        k.ball(p, Vec3::splat(r), b, part, 14);
        // A bright glint on each, and a pale rim.
        k.egg(
            p + Vec3::new(-0.35, 0.45, 0.6).normalize() * (r * 0.93),
            Vec3::new(r * 0.28, r * 0.16, r * 0.1),
            Vec3::new(1.0, 0.4, 0.0),
            Vec3::new(-0.35, 0.45, 0.6),
            0.0,
            b,
            "teeth",
            8,
        );
    }
    // One great eye floating in the biggest bubble's face.
    let (c, cb) = (k.at("bub_0"), k.ix("bub_0"));
    k.stare(c + Vec3::new(0.0, 0.05, 0.88 * thick), Vec3::Z, 0.38, cb);
}

fn wave(k: &mut Kit, thick: f32) {
    // A curling sheet of water, made of long rolls laid side by side along a hook: up from a
    // foaming foot, over the top and hanging down in front.
    let hook: [(f32, f32, &str); 10] = [
        (1.0, 0.42, "body"),
        (0.55, 0.6, "body"),
        (0.15, 0.95, "body"),
        (-0.1, 1.6, "crest"),
        (-0.05, 2.25, "crest"),
        (0.25, 2.8, "crest"),
        (0.7, 3.1, "lip"),
        (1.15, 3.0, "lip"),
        (1.45, 2.65, "lip"),
        (1.55, 2.2, "lip"),
    ];
    let w = 2.0 * thick;
    let n = 28;
    for q in 0..n {
        let f = q as f32 / (n - 1) as f32 * (hook.len() - 1) as f32;
        let i0 = (f.floor() as usize).min(hook.len() - 2);
        let t = f - i0 as f32;
        let (z0, y0, _) = hook[i0];
        let (z1, y1, _) = hook[i0 + 1];
        let (z, y) = (z0 + (z1 - z0) * t, y0 + (y1 - y0) * t);
        let i = if t < 0.5 { i0 } else { i0 + 1 };
        let bone = hook[i].2;
        let b = k.ix(bone);
        let c = Vec3::new(0.0, y, z);
        let rr = [0.42, 0.42, 0.4, 0.38, 0.36, 0.34, 0.32, 0.3, 0.26, 0.2];
        let r = rr[i0] + (rr[i0 + 1] - rr[i0]) * t;
        let span = w * (1.0 - 0.12 * f / 9.0);
        k.b.part = super::area(if f >= 6.5 { "belly" } else { "body" });
        k.b.tube(
            c - Vec3::X * span,
            c + Vec3::X * span,
            Vec3::Y,
            9,
            &[0.0, 0.15, 0.85, 1.0],
            move |f| {
                let e = if f < 0.15 {
                    0.4 + 0.6 * f / 0.15
                } else if f > 0.85 {
                    0.4 + 0.6 * (1.0 - f) / 0.15
                } else {
                    1.0
                };
                (r * e, r * e)
            },
            |_| [0.5; 3],
            move |_| super::super::super::toon::one(b),
            true,
        );
    }
    // Foam along the crest, dripping off the lip and churning round the foot.
    let (lb, bb) = (k.ix("lip"), k.ix("body"));
    for i in 0..13 {
        let x = -w * 0.9 + 1.8 * w * i as f32 / 12.0;
        k.ball(
            Vec3::new(x, 3.4, 0.75),
            Vec3::new(0.24, 0.16, 0.22),
            lb,
            "teeth",
            7,
        );
        k.ball(
            Vec3::new(x * 0.95, 1.98, 1.6),
            Vec3::new(0.12, 0.2, 0.12),
            lb,
            "teeth",
            6,
        );
        k.ball(
            Vec3::new(x * 1.08, 0.12, 1.35),
            Vec3::new(0.28, 0.15, 0.24),
            bb,
            "teeth",
            6,
        );
    }
    // Eyes glowing in the hollow under the curl.
    let crb = k.ix("crest");
    eyes(
        k,
        Vec3::new(0.0, 1.9, 0.35),
        Vec3::new(0.0, -0.1, 1.0),
        0.18,
        0.4,
        crb,
    );
}
