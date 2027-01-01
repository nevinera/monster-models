//! SPIKE: four-legged animals built of the new bodies' parts, on the quadruped frame's skeleton
//! and clips: dogs, cats, bears and apes, hoofed animals, elephants and rhinos, and lizards.
//! Size is the look's height; legs, limbs and head are its sliders. Faces are tagged with the
//! frame's areas and painted by its painter, so colorations, spots, patches and stripes hold.

use std::collections::HashMap;
use std::f32::consts::PI;

use glam::Vec3;
use serde_json::Value;

use super::super::body::{BodyMesh, Bone};
use super::super::look::Look;
use super::super::mesh::{Paint, Wear};
use super::super::paint::{Painter, ShaderMark, lifted};
use super::super::toon::{Build, one, two};

/// What the frame knows of a species, in its own feet (back height `h`).
pub struct BeastShape {
    pub family: String,
    pub body: String,
    /// The back's height over 2.05 before the legs were shortened, which thickness goes by.
    pub k0: f32,
    pub h: f32,
    pub l: f32,
    pub head: f32,
    pub muzzle: f32,
    pub pitch: f32,
    pub girth: [f32; 2],
    pub neck_girth: f32,
    pub limb: f32,
    pub hump: f32,
    pub jaw: f32,
    pub ears: String,
    pub tail: String,
    pub feet: String,
    pub horns: String,
    pub flags: Vec<&'static str>,
}

impl BeastShape {
    fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

/// How much shorter legs are, by the look's legs slider: 0.7 to 1 (real), 0.85 by default.
pub fn leg_factor(look: &Look) -> f64 {
    0.7 + 0.3 * look.legs.clamp(0.0, 1.0)
}

pub mod bat;
pub mod bird;
pub mod crawler;
pub mod dragon;
pub mod eyeshaug;
pub mod fish;
pub mod giant;
pub mod ite;
pub mod revenant;
pub mod serpent;
pub mod shaug;
pub mod slime;
pub mod strider;

/// The areas faces are tagged with, the frame's own; KEEP keeps the color it was built in.
const AREAS: [&str; 56] = [
    "keep", "coat", "back", "belly", "face", "crown", "muzzle", "jaw", "nose", "ears", "legs", "shins",
    "paws", "hooves", "tail", "tailTip", "tuft", "horns", "antlers", "tusks", "mane", "spines", "trunk",
    "eyes", "pupils", "body", "shell", "plastron", "beak", "beard", "cap", "gills", "disc", "rim", "plumage",
    "dark", "comb", "ruff", "carapace", "markings", "claws", "wings", "abdomen", "banded", "elytra", "head",
    "teeth", "hood", "fin", "fins", "skin", "wingbone", "sclera", "arms", "threads", "hindwing",
];
fn area(name: &str) -> u16 {
    AREAS.iter().position(|a| *a == name).expect("an area") as u16
}

/// What a pupil looks like: round (dogs, bears), a slit (cats, lizards) or a bar (hoofed).
#[derive(Clone, Copy, PartialEq)]
enum Pupil {
    Round,
    Slit,
    Bar,
}

/// An eye at `c` on the head's surface facing `out`, `er` across: an almond (the outer corner
/// higher by `tilt`) sunk flush into the head, nearly all iris with a dark rim, a pupil, a
/// catchlight, and a heavy lid over the top so it doesn't stare.
#[allow(clippy::too_many_arguments)]
fn eye(b: &mut Build, c: Vec3, out: Vec3, er: f32, pupil: Pupil, tilt: f32, bone: u16, lid: u16) {
    let out = out.normalize();
    let flat = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let rise = out.cross(flat).normalize();
    let (ex, ey) = (
        flat * tilt.cos() + rise * tilt.sin(),
        rise * tilt.cos() - flat * tilt.sin(),
    );
    // Flat and a little small, a dark line along its top.
    let (er, sink, deep) = (er * 0.85, 0.36, 0.6);
    let c = c - out * (er * sink);
    let (rim_up, rim_tall, iris_tall) = (0.1, 0.72, 0.52);
    b.part = area("keep");
    b.egg(
        c + ey * (er * rim_up),
        Vec3::new(er * 1.18, er * rim_tall, er * 0.42 * deep),
        ex,
        ey,
        0.0,
        [0.06, 0.05, 0.05],
        bone,
        10,
    );
    b.part = area("eyes");
    b.egg(
        c + out * (er * 0.16 * deep),
        Vec3::new(er * 1.0, er * iris_tall, er * 0.32 * deep),
        ex,
        ey,
        0.0,
        [0.6, 0.45, 0.2],
        bone,
        10,
    );
    b.part = area("pupils");
    let p = match pupil {
        Pupil::Round => Vec3::new(er * 0.34, er * 0.34, er * 0.2),
        Pupil::Slit => Vec3::new(er * 0.11, er * 0.5, er * 0.2),
        Pupil::Bar => Vec3::new(er * 0.52, er * 0.15, er * 0.2),
    };
    b.egg(
        c + out * (er * 0.28 * deep),
        p,
        flat,
        rise,
        0.0,
        [0.03, 0.03, 0.03],
        bone,
        8,
    );
    b.part = area("keep");
    b.egg(
        c + out * (er * 0.4 * deep) + ey * (er * 0.2) - ex * (er * 0.22),
        Vec3::splat(er * 0.13),
        ex,
        ey,
        0.0,
        [1.0, 1.0, 1.0],
        bone,
        4,
    );
    let _ = lid;
}

/// A tapering chain through `points`, rounded at its joints.
fn chain(b: &mut Build, points: &[Vec3], r0: f32, r1: f32, bone: u16) {
    let n = points.len() - 1;
    for i in 0..n {
        let ra = r0 + (r1 - r0) * i as f32 / n as f32;
        let rz = r0 + (r1 - r0) * (i + 1) as f32 / n as f32;
        let dir = (points[i + 1] - points[i]).normalize();
        let side = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
        b.tube(
            points[i],
            points[i + 1],
            side,
            6,
            &[0.0, 1.0],
            move |f| {
                let r = ra + (rz - ra) * f;
                (r, r)
            },
            |_| [0.8, 0.75, 0.65],
            move |_| one(bone),
            i + 1 == n,
        );
        b.ball(points[i], Vec3::splat(ra), 0.0, [0.8, 0.75, 0.65], bone, 6);
    }
}

/// A flat pyramid from `base` to `tip`, `w` broad and `d` deep, four-sided.
#[allow(clippy::too_many_arguments)]
fn pyramid(b: &mut Build, base: Vec3, tip: Vec3, side: Vec3, w: f32, d: f32, bone: u16) {
    b.tube(
        base,
        tip,
        side,
        4,
        &[0.0, 1.0],
        move |f| (w * (1.0 - f), d * (1.0 - f)),
        |_| [0.5; 3],
        move |_| one(bone),
        true,
    );
}

/// A cone, round, from `base` to `tip`.
fn cone(b: &mut Build, base: Vec3, tip: Vec3, r: f32, bone: u16) {
    let side = if (tip - base).normalize().x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    b.tube(
        base,
        tip,
        side,
        6,
        &[0.0, 1.0],
        move |f| (r * (1.0 - f), r * (1.0 - f)),
        |_| [0.8; 3],
        move |_| one(bone),
        true,
    );
}

fn v(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
}

/// Where the head puts its eyes and ears, and how.
struct Face {
    eyes: [(Vec3, Vec3); 2],
    eye: f32,
    pupil: Pupil,
    tilt: f32,
    ears: [Vec3; 2],
    /// Which way the ears lean back.
    back: Vec3,
}

/// A barrel's [width, depth] rows along it from the rump, for a family.
fn barrel_rows(sp: &BeastShape) -> [(f32, f32, f32); 6] {
    if sp.has("hop") && sp.family == "lizard" {
        // A frog is a short wide wedge, deepest at the hips, running straight into its head.
        return [
            (0.0, 0.34, 0.3),
            (0.15, 0.46, 0.4),
            (0.45, 0.5, 0.42),
            (0.75, 0.48, 0.36),
            (0.92, 0.44, 0.3),
            (1.0, 0.4, 0.26),
        ];
    }
    if sp.has("shell") {
        return [
            (0.0, 0.3, 0.2),
            (0.14, 0.35, 0.24),
            (0.45, 0.38, 0.26),
            (0.75, 0.36, 0.24),
            (0.92, 0.3, 0.2),
            (1.0, 0.22, 0.16),
        ];
    }
    if rodent(sp) {
        // A rodent is heavy behind, its back arched, tapering to the shoulders.
        return [
            (0.0, 0.26, 0.28),
            (0.14, 0.32, 0.36),
            (0.45, 0.3, 0.34),
            (0.75, 0.25, 0.28),
            (0.92, 0.21, 0.23),
            (1.0, 0.14, 0.16),
        ];
    }
    match sp.family.as_str() {
        "hoofed" => [
            (0.0, 0.24, 0.28),
            (0.14, 0.3, 0.35),
            (0.4, 0.3, 0.36),
            (0.7, 0.32, 0.4),
            (0.9, 0.3, 0.38),
            (1.0, 0.2, 0.26),
        ],
        "feline" => [
            (0.0, 0.22, 0.27),
            (0.14, 0.27, 0.33),
            (0.45, 0.24, 0.3),
            (0.75, 0.29, 0.42),
            (0.92, 0.28, 0.39),
            (1.0, 0.19, 0.27),
        ],
        "ursine" => [
            (0.0, 0.24, 0.26),
            (0.14, 0.3, 0.32),
            (0.45, 0.31, 0.34),
            (0.75, 0.32, 0.36),
            (0.92, 0.3, 0.34),
            (1.0, 0.2, 0.24),
        ],
        "pachyderm" => [
            (0.0, 0.26, 0.28),
            (0.14, 0.33, 0.35),
            (0.45, 0.35, 0.38),
            (0.75, 0.34, 0.38),
            (0.92, 0.3, 0.34),
            (1.0, 0.2, 0.24),
        ],
        "lizard" => [
            (0.0, 0.28, 0.3),
            (0.14, 0.38, 0.38),
            (0.45, 0.42, 0.42),
            (0.75, 0.4, 0.38),
            (0.92, 0.3, 0.3),
            (1.0, 0.2, 0.22),
        ],
        _ => [
            (0.0, 0.19, 0.21),
            (0.14, 0.23, 0.25),
            (0.45, 0.19, 0.22),
            (0.75, 0.26, 0.4),
            (0.92, 0.26, 0.37),
            (1.0, 0.18, 0.24),
        ],
    }
}

fn rodent(sp: &BeastShape) -> bool {
    matches!(sp.body.as_str(), "rat" | "squirrel" | "rabbit")
}

type BoneAt<'a> = dyn Fn(&str) -> Option<(Vec3, u16)> + 'a;

/// A four-legged animal's mesh on `bones` (at the frame's own size), grown by `s`.
pub fn mesh(sp: &BeastShape, painter: &Painter, bones: &[Bone], s: f64, wear: Option<Wear>) -> BodyMesh {
    let index: HashMap<&str, u16> = bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i as u16))
        .collect();
    let at = |n: &str| v(bones[index[n] as usize].at);
    let ix = |n: &str| index[n];
    let bone_at = |n: &str| index.get(n).map(|&i| (v(bones[i as usize].at), i));
    let fam = sp.family.as_str();
    let (hoofed, lizard) = (fam == "hoofed", fam == "lizard");
    // Thickness goes by the back's height, a lizard's by its length.
    let k = if lizard { sp.l / 2.3 } else { sp.k0 };
    let limb = sp.limb.max(0.3).powf(0.6);
    let thick = 1.3 * limb;
    let big = 1.25;
    let mut b = Build::default();
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let saddle = !hoofed;

    // The body: a barrel from the rump to the chest, its back level with the spine's joints.
    let pelvis = at("pelvis");
    let chest = at("spine_03");
    let (gx, gy) = (sp.girth[0], sp.girth[1] * if lizard { 1.0 } else { 1.2 });
    let rows = barrel_rows(sp);
    let depth = move |f: f32| -> (f32, f32) {
        let i = rows
            .iter()
            .rposition(|r| r.0 <= f)
            .unwrap_or(0)
            .min(rows.len() - 2);
        let (a, z) = (rows[i], rows[i + 1]);
        let t = (f - a.0) / (z.0 - a.0);
        ((a.1 + (z.1 - a.1) * t) * k * gx, (a.2 + (z.2 - a.2) * t) * k * gy)
    };
    let drop = depth(0.7).1 * 0.75;
    let mut a = pelvis - up * drop - fwd * (0.22 * k);
    let mut z = chest - up * drop + fwd * (0.3 * k);
    // A frog sits up, its hips low and its chest raised.
    if lizard && sp.has("hop") {
        // Compact, about two and a half heads long, tipped up a little at the front.
        a.y = depth(0.1).1 * 0.95;
        z.z -= 0.35 * (z.z - a.z);
        z.y = a.y + (z - a).length() * 0.3;
    }
    // A lizard's belly rests just off the ground, never in it.
    if lizard {
        a.y = a.y.max(depth(0.3).1 + 0.03 * k);
        z.y = z.y.max(depth(0.8).1 + 0.03 * k);
    }
    let rabbit = sp.body == "rabbit";
    let rump_end = a;
    let deer = sp.body == "deer";
    let squirrel = sp.body == "squirrel";
    if squirrel {
        // A squirrel too is mostly haunch behind, its chest a little raised.
        a = a + (z - a) * 0.25;
        z.y += depth(0.8).1 * 0.3;
    }
    if rabbit {
        // The haunch is the folded hind leg: the barrel is only the chest and belly in front
        // of it, starting where the haunches do, the chest raised as it sits up.
        a = a + (z - a) * 0.3;
        z.y += depth(0.8).1 * 0.8;
        a.y -= depth(0.2).1 * 0.2;
    }
    let spine = [ix("pelvis"), ix("spine_01"), ix("spine_02"), ix("spine_03")];
    let shelled = sp.has("shell");
    if shelled {
        shell(&mut b, sp, pelvis, chest, k, spine);
    }
    b.part = area("body");
    if !shelled {
        b.tube(
            a,
            z,
            x,
            10,
            &[0.0, 0.06, 0.15, 0.3, 0.45, 0.6, 0.75, 0.88, 0.95, 1.0],
            move |f| {
                let (w, d) = depth(f);
                let end = (f.min(1.0 - f) / 0.15).clamp(0.0, 1.0);
                // A lizard's rump runs on into its tail, unrounded.
                let rump = if lizard { 1.0 } else { 0.8 };
                let round = (end * (2.0 - end)).sqrt().max(if f < 0.5 { rump } else { 0.35 });
                (w * round, d * round)
            },
            |_| [0.5; 3],
            move |f| {
                let t = f * 3.0;
                let i = (t.floor() as usize).min(2);
                two(spine[i], spine[i + 1], 1.0 - (t - i as f32))
            },
            true,
        );
    }
    // A hump over the shoulders: a bear's muscle, a boar's bristling ridge.
    if sp.hump > 0.0 {
        let (w, _) = depth(0.85);
        b.ball(
            chest - fwd * (0.18 * k) - up * (drop * 0.15),
            Vec3::new(w * 0.85, sp.hump * k * 0.7 + drop * 0.85, 0.55 * k),
            0.0,
            [0.5; 3],
            spine[3],
            8,
        );
    }

    // The neck, from inside the chest up to the head.
    let head = at("head");
    let neck_base = chest - fwd * (0.05 * k) - up * (drop * 0.55);
    // A thin neck reads as a caricature: even a doe's is thick with muscle.
    let nr = 0.2
        * k
        * if deer {
            sp.neck_girth
        } else {
            sp.neck_girth.max(0.9)
        }
        * if hoofed { 1.05 } else { 1.2 };
    // A lizard's neck is as flat as its head, the top line running straight on.
    let flat_neck = if lizard && !shelled { 0.3 } else { 1.0 };
    let nr = if shelled { nr * 0.5 } else { nr };
    let frog = lizard && sp.has("hop");
    let (jn, jh) = (ix("neck_01"), ix("head"));
    b.part = area("coat");
    if !frog && (head - neck_base).length() > 0.05 * k {
        b.tube(
            neck_base,
            head,
            x,
            8,
            &[0.0, 0.5, 1.0],
            move |f| {
                (
                    nr * (1.4 - 0.65 * f * (2.0 - f)),
                    nr * flat_neck * (2.0 - 1.15 * f * (2.0 - f)),
                )
            },
            |_| [0.5; 3],
            move |f| {
                if f < 0.5 {
                    two(spine[3], jn, 1.0 - 2.0 * f)
                } else {
                    two(jn, jh, 2.0 - 2.0 * f)
                }
            },
            false,
        );
    }
    if !frog && !shelled {
        b.ball(
            neck_base,
            Vec3::new(nr * 1.4, nr * 2.0 * flat_neck, nr * 1.9),
            0.0,
            [0.5; 3],
            spine[3],
            10,
        );
    }
    // Feathers or a sheep's wool: a ruff round the neck, or lumps over the body.
    if sp.has("feathered") {
        b.part = area("coat");
        // A collar under the head, never up over the face.
        b.egg(
            neck_base + fwd * (nr * 0.3),
            Vec3::new(nr * 1.35, nr * 1.2, nr * 1.2),
            x,
            up,
            0.0,
            [0.5; 3],
            jn,
            10,
        );
    }
    if sp.has("wool") {
        b.part = area("back");
        // A fleece: the barrel a little fatter, with soft lumps staggered over it.
        // A cloud: big overlapping puffs all round the body, sunk deep into each other, so its
        // outline is scalloped but it reads as one mass.
        for i in 0..6 {
            let f = 0.04 + 0.92 * i as f32 / 5.0;
            let (w, d) = depth(f);
            let c = a + (z - a) * f;
            let ring: &[(f32, f32)] = if i % 2 == 0 {
                &[
                    (0.0, 0.75),
                    (-0.65, 0.4),
                    (0.65, 0.4),
                    (-0.75, -0.25),
                    (0.75, -0.25),
                ]
            } else {
                &[
                    (-0.35, 0.7),
                    (0.35, 0.7),
                    (-0.75, 0.1),
                    (0.75, 0.1),
                    (-0.5, -0.5),
                    (0.5, -0.5),
                ]
            };
            for &(side, lift) in ring {
                let p = c + x * (side * w) + up * (lift * d);
                let r = 0.62 * d.min(w);
                b.ball(
                    p,
                    Vec3::new(r * 1.1, r, r * 1.25),
                    0.0,
                    [0.5; 3],
                    spine[((f * 3.0).round() as usize).min(3)],
                    10,
                );
            }
        }
    }
    if sp.has("shaggy") {
        // Long hair hanging from the back and belly in a skirt.
        b.part = area("mane");
        let (w, d) = depth(0.5);
        b.tube(
            a + fwd * (0.1 * k) - up * (d * 0.35),
            z - fwd * (0.1 * k) - up * (d * 0.35),
            x,
            10,
            &[0.0, 0.2, 0.8, 1.0],
            move |_| (w * 1.08, d * 0.95),
            |_| [0.5; 3],
            move |f| {
                let t = f * 3.0;
                let i = (t.floor() as usize).min(2);
                two(spine[i], spine[i + 1], 1.0 - (t - i as f32))
            },
            true,
        );
    }
    if sp.has("mane") {
        b.part = area("mane");
        let top = (head - neck_base).cross(x).normalize();
        b.tube(
            neck_base + top * nr,
            head + top * (nr * 0.8) + up * (0.1 * k),
            x,
            6,
            &[0.0, 0.5, 1.0],
            move |f| (nr * 0.3, nr * (0.8 - 0.35 * f)),
            |_| [0.5; 3],
            move |f| if f < 0.5 { one(jn) } else { one(jh) },
            true,
        );
    }

    // The head, by family.
    // Bodies smaller than a wolf's get a little smaller heads for their size, so they don't
    // read as babies; a cat's head is smaller again.
    let small = (sp.k0 * 2.05 / 2.05).powf(0.25).clamp(0.85, 1.0);
    let hs = 0.36 * sp.head * big * small * if fam == "feline" { 0.75 } else { 1.0 };
    let face_dir = (fwd * sp.pitch.cos() - up * sp.pitch.sin()).normalize();
    let jw = ix("jaw");
    let f = match fam {
        "lizard" if shelled => turtle_head(&mut b, head, face_dir, hs, jh, jw),
        "lizard" if frog => frog_head(&mut b, sp, z, head, face_dir, hs, jh, jw),
        "ursine" if sp.has("beak") => owl_head(&mut b, head, face_dir, hs, jh, jw),
        "canine" if sp.body == "rabbit" => rabbit_head(&mut b, head, face_dir, hs, jh, jw),
        "pachyderm" if sp.body == "hippo" => hippo_head(&mut b, head, face_dir, hs, jh, jw),
        "hoofed" if sp.has("snout") => boar_head(&mut b, sp, head, face_dir, hs, jh, jw),
        "hoofed" => wedge_head(&mut b, sp, head, face_dir, hs, jh, jw),
        "feline" => cat_head(&mut b, sp, head, face_dir, hs, nr, jh, jn, jw),
        "ursine" if sp.body == "gorilla" => ape_head(&mut b, head, face_dir, hs, jh, jw),
        "ursine" => bear_head(&mut b, sp, head, face_dir, hs, jh, jw),
        "pachyderm" if sp.has("trunk") => elephant_head(&mut b, sp, head, face_dir, hs, jh, &bone_at),
        "pachyderm" => rhino_head(&mut b, sp, head, face_dir, hs, jh, jw),
        "lizard" => croc_head(&mut b, sp, head, face_dir, hs, jh, jw),
        _ => dog_head(&mut b, sp, head, face_dir, hs, jh, jw),
    };
    let lid = if saddle { area("crown") } else { area("face") };
    for (n, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (c, out) = f.eyes[n];
        eye(&mut b, c, out, f.eye, f.pupil, -f.tilt * side, jh, lid);
        ears(&mut b, sp, f.ears[n], side, f.back, hs, jh, &bone_at);
    }

    // Legs: tapering, on paws, hooves, pads or claws. The upper leg is a drumstick whose round
    // top sits inside the shoulder; the hindquarter is one smooth mass from under the croup down
    // to the stifle, flush with the side.
    for side in ["l", "r"] {
        let n = |p: &str| format!("{p}_{side}");
        let s3 = if side == "l" { 1.0 } else { -1.0 };
        for (j1, j2, j3, j4, r) in [
            ("upperarm", "lowerarm", "hand", "", 0.15f32),
            ("thigh", "calf", "foot", "ball", 0.16),
        ] {
            let (p1, p2, p3) = (at(&n(j1)), at(&n(j2)), at(&n(j3)));
            let (b1, b2, b3) = (ix(&n(j1)), ix(&n(j2)), ix(&n(j3)));
            let hind = j1 == "thigh";
            // A lizard's sprawling legs are slim, or they'd arch over its back.
            let hop = sp.has("hop");
            if (rabbit || squirrel) && hind {
                // The folded hind leg: one big round haunch at the back of the body, resting
                // near the ground, and the long flat foot under it out to the toes.
                let (w, d) = depth(0.15);
                let (hr, long) = if squirrel {
                    (d * 0.78, 1.05)
                } else {
                    (d * 0.8, 1.0)
                };
                // Its back is the rabbit's rump; its top stays under the back line.
                let c = Vec3::new(s3 * w * 0.42, hr * 0.95, a.z + hr * 0.25);
                b.part = area("coat");
                b.egg(
                    c,
                    Vec3::new(w * 0.62, hr, hr * long),
                    x,
                    up,
                    0.0,
                    [0.5; 3],
                    b1,
                    12,
                );
                b.part = area("paws");
                let heel = Vec3::new(c.x, 0.0, c.z - hr * 0.55);
                let toe = Vec3::new(c.x, 0.0, c.z + hr * 1.05);
                b.egg(
                    (heel + toe) * 0.5 + up * (hr * 0.14),
                    Vec3::new(w * 0.22, hr * 0.16, (toe - heel).length() * 0.5),
                    x,
                    up,
                    0.0,
                    [0.5; 3],
                    ix(&n("foot")),
                    8,
                );
                continue;
            }
            let r = r
                * k
                * thick
                * match (lizard, hop, hind) {
                    (true, true, true) => 1.1,
                    (true, _, _) => 0.75,
                    (false, true, false) => 0.7,
                    (false, false, false) if squirrel => 0.75,
                    _ => 1.0,
                };
            let (top, rt);
            b.part = area("coat");
            if !lizard {
                // The shoulder or hip: a mass on the body's side, inside its outline, the leg
                // growing from its middle (as drawing guides build them). Its top sits under the
                // back line and its back inside the rump or chest.
                let f = if hind { 0.14 } else { 0.8 };
                let (w, d) = depth(f);
                let c0 = a + (z - a) * f;
                let mass_top = Vec3::new(s3 * w * 0.45, c0.y + d * if hind { 0.25 } else { 0.3 }, c0.z);
                let along = mass_top - p2;
                let c = mass_top * 0.55 + p2 * 0.45;
                // A deer's shoulders and hips are slimmer.
                let slim = if deer { 0.8 } else { 1.0 };
                let deep = if hind { d * 0.75 } else { d * 0.55 } * slim;
                b.egg(
                    c,
                    Vec3::new(
                        w * if hind { 0.55 } else { 0.48 } * slim,
                        along.length() * 0.62,
                        deep,
                    ),
                    x,
                    along.normalize(),
                    if hind { 0.2 } else { 0.0 },
                    [0.5; 3],
                    b1,
                    10,
                );
                top = c;
                rt = r * if hind { 1.15 } else { 1.1 };
            } else {
                top = if lizard {
                    p1 - up * (0.08 * k) + Vec3::new(-p1.x.signum() * 0.05 * k, 0.0, 0.0)
                } else {
                    Vec3::new(p1.x * 0.6, p1.y - 0.15 * k, p1.z - 0.04 * k)
                };
                rt = r * if lizard { 0.8 } else { 1.2 };
                b.ball(top, Vec3::new(rt * 0.85, rt, rt), 0.0, [0.5; 3], b1, 10);
            }
            let mid = if hind { r * 0.95 } else { r * 0.8 };
            for (a, z, ra, rz, bone, ar) in [
                (top, p2, rt, mid, b1, "legs"),
                (p2, p3, mid, r * 0.6, b2, "shins"),
            ] {
                b.part = area(ar);
                b.tube(
                    a,
                    z,
                    x,
                    8,
                    &[0.0, 0.3, 0.65, 1.0],
                    move |f| {
                        let r = ra + (rz - ra) * f * f;
                        (r * 0.85, r)
                    },
                    |_| [0.5; 3],
                    move |_| one(bone),
                    false,
                );
                // The joint rounds the bend as wide as the leg, never a knob proud of it.
                b.ball(
                    z,
                    Vec3::new(rz * 0.8, rz * 0.95, rz * 0.95),
                    0.0,
                    [0.5; 3],
                    bone,
                    8,
                );
            }
            let foot = if j4.is_empty() { b3 } else { ix(&n(j4)) };
            let ground = Vec3::new(p3.x, 0.0, p3.z + if hoofed { 0.0 } else { 0.06 * k });
            b.part = area("shins");
            let last = (r * 0.6, r * 0.62);
            if p3.y > r * 0.8 {
                b.tube(
                    p3,
                    ground + up * (r * 0.5),
                    x,
                    8,
                    &[0.0, 1.0],
                    move |_| last,
                    |_| [0.5; 3],
                    move |_| one(b3),
                    false,
                );
            }
            let ball = (!j4.is_empty()).then(|| at(&n(j4)));
            feet(&mut b, sp, ground, ball, r, s3, foot);
        }
    }

    // The tail along its bones, smoothed into one curve.
    let mut names: Vec<String> = bones
        .iter()
        .filter(|b| b.name.starts_with("tail_0"))
        .map(|b| b.name.clone())
        .collect();
    names.sort();
    let mut pts: Vec<Vec3> = names.iter().map(|n| at(n)).collect();
    pts.push(at("tail_end"));
    // Rooted inside the rump, so no tail floats off it.
    // A lizard's tail carries straight on from its body, as a snake's does.
    pts[0] = if rabbit {
        rump_end * 0.15 + a * 0.85 + up * (drop * 0.55)
    } else if lizard {
        a
    } else {
        pts[0] + (a + up * (drop * 0.5) - pts[0]) * 0.45
    };
    // A squirrel's tail is half of it: a great plume as long as the body, in an S up over
    // its back.
    if squirrel {
        let root = pts[0];
        let l = (z - rump_end).length();
        let back = -Vec3::Z;
        let curve: &[(f32, f32)] = &[(0.0, 0.0), (0.35, 0.2), (0.45, 0.6), (0.3, 1.0), (0.05, 1.15)];
        let n = pts.len();
        pts = (0..n)
            .map(|i| {
                let t = i as f32 / (n - 1) as f32 * (curve.len() - 1) as f32;
                let j = (t.floor() as usize).min(curve.len() - 2);
                let (p, q) = (curve[j], curve[j + 1]);
                let u = t - j as f32;
                root + back * ((p.0 + (q.0 - p.0) * u) * l) + Vec3::Y * ((p.1 + (q.1 - p.1) * u) * l)
            })
            .collect();
    }
    let m = pts.len() - 1;
    for _ in 0..2 {
        let was = pts.clone();
        for i in 1..m {
            pts[i] = was[i] * 0.5 + (was[i - 1] + was[i + 1]) * 0.25;
        }
    }
    let root = depth(0.0).0 * if lizard { 0.95 } else { 0.75 };
    let tail = sp.tail.as_str();
    let plume = depth(0.45).1;
    let r = |f: f32| match tail {
        "horse" => 0.045 * k * (1.0 + 1.2 * f),
        "bushy" => 0.05 * k * (1.0 + 0.9 * (f * PI).sin()) * (1.0 - 0.5 * f),
        // As thick as the body at its fullest, from a narrow root to a rounded tip.
        "squirrel" => plume * (0.3 + 0.75 * (f.max(0.02) * PI * 0.92).sin().sqrt()),
        "thin" if rodent(sp) => 0.06 * k * (1.0 - 0.75 * f),
        "thin" => 0.03 * k * (1.0 - 0.6 * f),
        "cat" | "long" => 0.045 * k * (1.0 - 0.3 * f),
        "tuft" => 0.025 * k,
        "lizard" => root * (0.05 + 0.95 * (1.0 - f).powf(0.8)),
        _ => 0.0,
    };
    if tail == "stub" && !names.is_empty() {
        b.part = area("tail");
        let p = pts[0];
        // A rabbit's is a round white puff.
        b.ball(
            p,
            Vec3::splat(if rabbit { 0.2 } else { 0.1 } * k),
            0.0,
            [0.5; 3],
            ix(&names[0]),
            8,
        );
    }
    if r(0.0) > 0.0 && !names.is_empty() {
        for i in 0..m {
            let (ra, rz) = (r(i as f32 / m as f32), r((i + 1) as f32 / m as f32));
            let bone = ix(&names[i.min(names.len() - 1)]);
            b.part = if i + 1 == m { area("tailTip") } else { area("tail") };
            // A lizard's tail is as deep as its rump, and no deeper.
            let flat = if tail == "lizard" {
                depth(0.0).1 / depth(0.0).0
            } else {
                1.0
            };
            b.tube(
                pts[i],
                pts[i + 1],
                x,
                8,
                &[0.0, 1.0],
                move |f| {
                    let r = ra + (rz - ra) * f;
                    (r, r * flat)
                },
                |_| [0.5; 3],
                move |_| one(bone),
                i + 1 == m,
            );
            b.ball(pts[i], Vec3::new(ra, ra * flat, ra), 0.0, [0.5; 3], bone, 6);
        }
        let end = pts[m];
        let last = ix(&names[names.len() - 1]);
        if tail == "tuft" || sp.has("tuft") {
            b.part = area("tuft");
            b.egg(
                end - up * (0.06 * k),
                Vec3::new(0.07 * k, 0.13 * k, 0.07 * k),
                x,
                up,
                0.3,
                [0.5; 3],
                last,
                8,
            );
        }
    }
    // A crest: a row of plates down the back and tail.
    if sp.has("crest") {
        b.part = area("spines");
        let mut ridge: Vec<(Vec3, u16, f32)> = (0..8)
            .map(|i| {
                let t = i as f32 / 7.0;
                let p = a + (z - a) * (0.1 + 0.8 * t);
                (
                    p + up * (depth(0.1 + 0.8 * t).1 * 0.95),
                    spine[((t * 3.0).round() as usize).min(3)],
                    0.09 * k,
                )
            })
            .collect();
        for i in 0..m {
            let h = 0.08 * k * (1.0 - i as f32 / m as f32);
            let deep = if lizard { depth(0.0).1 / depth(0.0).0 } else { 1.0 };
            ridge.push((
                pts[i] + up * (r(i as f32 / m as f32) * deep * 0.9),
                ix(&names[i.min(names.len() - 1)]),
                h,
            ));
        }
        for (p, bone, h) in ridge {
            for side in [-1.0f32, 1.0] {
                let base = p + x * (side * h * 0.6);
                pyramid(&mut b, base, base + up * h, fwd, h * 0.5, h * 0.25, bone);
            }
        }
    }

    // A mushroom's cap over the back, spotted, its gills beneath.
    if sp.has("cap") {
        let l = (z - a).length();
        let mid = (a + z) * 0.5 + up * (depth(0.5).1 * 0.6);
        const DOME: [(f32, f32); 6] = [
            (-0.05, 0.4),
            (-0.02, 1.15),
            (0.15, 1.25),
            (0.4, 1.05),
            (0.6, 0.6),
            (0.68, 0.1),
        ];
        let at_dy = |f: f32| -> (f32, f32) {
            let y = -0.02 + f * 0.7;
            let i = DOME
                .iter()
                .rposition(|d| d.0 <= y)
                .unwrap_or(0)
                .min(DOME.len() - 2);
            let (p, q) = (DOME[i], DOME[i + 1]);
            let t = (y - p.0) / (q.0 - p.0);
            let r = p.1 + (q.1 - p.1) * t;
            (r * 0.5 * l, r * 0.48 * l)
        };
        let bone = spine[1];
        b.part = area("gills");
        b.tube(
            mid + up * (-0.05 * l),
            mid + up * (-0.02 * l),
            x,
            14,
            &[0.0, 1.0],
            move |f| {
                let r = 0.4 + 0.75 * f;
                (r * 0.5 * l, r * 0.48 * l)
            },
            |_| [0.5; 3],
            move |_| one(bone),
            false,
        );
        b.part = area("cap");
        b.tube(
            mid + up * (-0.02 * l),
            mid + up * (0.68 * l),
            x,
            14,
            &[0.0, 0.25, 0.6, 0.88, 1.0],
            at_dy,
            |_| [0.5; 3],
            move |_| one(bone),
            true,
        );
    }

    let coats = paint(&b, saddle);
    finish(b, bones, s, painter, wear, &coats)
}

/// A dog's head: a round skull, a snout with a nose at its end, and a lower jaw.
fn dog_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let skull = head + up * (hs * 0.15);
    // A rodent's head is one long cone from the ears to a fine nose, with no step at the brow.
    let rodent = rodent(sp);
    b.part = area("face");
    let sk = if rodent {
        Vec3::new(hs * 0.62, hs * 0.58, hs * 0.75)
    } else {
        Vec3::new(hs * 0.78, hs * 0.75, hs * 0.85)
    };
    b.egg(skull, sk, x, up, 0.1, [0.5; 3], jh, 10);
    let root = skull + face * (hs * if rodent { 0.15 } else { 0.35 }) - up * (hs * 0.1);
    let tip = root + face * (hs * if rodent { 1.15 } else { 1.25 } * sp.muzzle.max(0.6));
    let (r0, r1) = (
        hs * if rodent { 0.56 } else { 0.58 },
        hs * if rodent { 0.12 } else { 0.28 },
    );
    b.part = area("muzzle");
    b.tube(
        root,
        tip,
        x,
        8,
        &[0.0, 0.5, 1.0],
        move |f| {
            let r = r0 + (r1 - r0) * f;
            (r * 0.95, r)
        },
        |_| [0.5; 3],
        move |_| one(jh),
        true,
    );
    b.part = area("jaw");
    b.tube(
        root - up * (r0 * 0.55),
        tip - up * (r1 * 0.75) - face * (r1 * 0.2),
        x,
        6,
        &[0.0, 1.0],
        move |f| {
            let r = (r0 + (r1 - r0) * f) * 0.6;
            (r * 0.9, r * 0.55)
        },
        |_| [0.5; 3],
        move |_| one(jw),
        true,
    );
    b.part = area("nose");
    b.egg(
        tip + face * (r1 * 0.15),
        Vec3::new(r1 * 0.7, r1 * 0.5, r1 * 0.5),
        x,
        up,
        0.0,
        [0.1; 3],
        jh,
        6,
    );
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.62 + face * 0.6 + up * 0.25).normalize();
        (skull + out * (hs * 0.76), out)
    });
    Face {
        eyes,
        eye: hs * 0.17,
        pupil: Pupil::Round,
        tilt: 0.25,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.45) + up * (hs * 0.55) - fwd * (hs * 0.15)),
        back: -fwd,
    }
}

/// A loft along `face` from `back` to `front` through rows of (along, width, depth).
#[allow(clippy::too_many_arguments)]
fn loft(
    b: &mut Build,
    back: Vec3,
    front: Vec3,
    rows: &'static [(f32, f32, f32)],
    hs: f32,
    wide: f32,
    narrow_jaw: Option<Vec3>,
    bone: u16,
) {
    let at_f = move |f: f32| {
        let i = rows
            .iter()
            .rposition(|r| r.0 <= f)
            .unwrap_or(0)
            .min(rows.len() - 2);
        let (a, z) = (rows[i], rows[i + 1]);
        let t = (f - a.0) / (z.0 - a.0);
        (hs * wide * (a.1 + (z.1 - a.1) * t), hs * (a.2 + (z.2 - a.2) * t))
    };
    if let Some(over) = narrow_jaw {
        b.push = Some(Box::new(move |f, dir: Vec3| {
            -at_f(f).0 * 0.55 * (-dir.dot(over)).max(0.0)
        }));
    }
    let fs: Vec<f32> = rows.iter().map(|r| r.0).collect();
    b.tube(
        back,
        front,
        Vec3::X,
        8,
        &fs,
        at_f,
        |_| [0.5; 3],
        move |_| one(bone),
        true,
    );
}

/// A horse's, deer's or cow's head: one narrow piece, nearly a triangle from the side, the face's
/// line straight and the jaw's rising from the deep jowl to the muzzle.
fn wedge_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let x = Vec3::X;
    let over = face.cross(x).normalize();
    let cow = matches!(sp.body.as_str(), "cow" | "ox" | "bull" | "yak" | "bison");
    let deer = matches!(sp.body.as_str(), "deer" | "stag" | "goat" | "sheep");
    let wide = if cow {
        1.25
    } else if deer {
        0.85
    } else {
        1.0
    };
    let len = hs * 2.1 * sp.muzzle.max(0.6) / 1.6;
    let back = head - over * (hs * 0.12) - face * (hs * 0.45);
    let front = back + face * len + over * (hs * if cow { 0.25 } else { 0.42 });
    const HORSE: [(f32, f32, f32); 7] = [
        (0.0, 0.25, 0.4),
        (0.08, 0.4, 0.75),
        (0.25, 0.4, 0.68),
        (0.6, 0.31, 0.46),
        (0.9, 0.26, 0.3),
        (0.97, 0.24, 0.27),
        (1.0, 0.17, 0.18),
    ];
    // A cow's muzzle is broad and square, nearly as wide as its jowl.
    const COW: [(f32, f32, f32); 7] = [
        (0.0, 0.25, 0.4),
        (0.08, 0.4, 0.72),
        (0.25, 0.38, 0.62),
        (0.6, 0.33, 0.48),
        (0.88, 0.36, 0.4),
        (0.97, 0.34, 0.36),
        (1.0, 0.26, 0.26),
    ];
    b.part = area("face");
    loft(
        b,
        back,
        front,
        if cow { &COW } else { &HORSE },
        hs,
        wide,
        Some(over),
        jh,
    );
    let m = back + (front - back) * 0.93;
    b.part = area("nose");
    for s in [-1.0f32, 1.0] {
        b.ball(
            m + face * (hs * 0.06) + x * (s * hs * 0.2 * wide) + over * (hs * 0.12),
            Vec3::splat(hs * 0.075),
            0.0,
            [0.1; 3],
            jh,
            6,
        );
    }
    b.part = area("jaw");
    // The lower lip tucked under the muzzle, and the small round chin just behind it, both
    // sunk into the jaw's line so nothing hangs below it.
    b.egg(
        m - over * (hs * 0.1) + face * (hs * 0.02),
        Vec3::new(hs * 0.19 * wide, hs * 0.08, hs * 0.16),
        x,
        over,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    b.egg(
        m - over * (hs * 0.11) - face * (hs * 0.17),
        Vec3::new(hs * 0.15 * wide, hs * 0.09, hs * 0.13),
        x,
        over,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    let jowl = back + (front - back) * 0.2;
    let crown = back + face * (len * 0.06) + over * (hs * 0.45);
    // A cow's horns sweep out from the poll and curve up and forward; antlers branch.
    if sp.horns == "goat" {
        // A goat's horns rise from the poll and sweep back in a curve.
        b.part = area("horns");
        for s in [-1.0f32, 1.0] {
            let r0 = crown + x * (s * hs * 0.14) - face * (hs * 0.05);
            let q = |v: Vec3| r0 + v * hs;
            let pts = [
                r0,
                q(over * 0.35 - face * 0.15 + x * (s * 0.05)),
                q(over * 0.6 - face * 0.5 + x * (s * 0.12)),
                q(over * 0.55 - face * 0.85 + x * (s * 0.18)),
            ];
            chain(b, &pts, hs * 0.08, hs * 0.02, jh);
        }
    }
    if sp.has("beard") {
        b.part = area("beard");
        let chin = back + (front - back) * 0.75 - over * (hs * 0.25);
        b.egg(
            chin - over * (hs * 0.2),
            Vec3::new(hs * 0.1, hs * 0.28, hs * 0.12),
            x,
            over,
            0.4,
            [0.5; 3],
            jw,
            6,
        );
    }
    if sp.horns == "cow" || sp.horns == "bull" {
        b.part = area("horns");
        for s in [-1.0f32, 1.0] {
            let r0 = crown + x * (s * hs * 0.3 * wide);
            let q = |v: Vec3| r0 + v * hs;
            let pts = [
                r0,
                q(x * (s * 0.35) + over * 0.05),
                q(x * (s * 0.6) + over * 0.25 + face * 0.1),
                q(x * (s * 0.68) + over * 0.5 + face * 0.2),
            ];
            chain(b, &pts, hs * 0.11, hs * 0.03, jh);
        }
    }
    if sp.has("antlers") {
        b.part = area("antlers");
        for s in [-1.0f32, 1.0] {
            let r0 = crown + x * (s * hs * 0.18) - face * (hs * 0.05);
            let q = |v: Vec3| r0 + v * hs;
            let beam = [
                r0,
                q(x * (s * 0.3) + over * 0.4 - face * 0.25),
                q(x * (s * 0.6) + over * 0.95 - face * 0.45),
                q(x * (s * 0.75) + over * 1.6 - face * 0.4),
                q(x * (s * 0.7) + over * 2.1 - face * 0.15),
            ];
            chain(b, &beam, hs * 0.07, hs * 0.025, jh);
            for (i, len) in [(1usize, 0.5f32), (2, 0.55), (3, 0.45)] {
                let p = beam[i];
                chain(
                    b,
                    &[
                        p,
                        p + (over * 0.8 + face * 0.7 + x * (s * 0.1)).normalize() * (hs * len),
                    ],
                    hs * 0.04,
                    hs * 0.015,
                    jh,
                );
            }
        }
    }
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.9 + face * 0.35 + over * 0.25).normalize();
        (
            jowl + over * (hs * 0.42) + x * (s * hs * 0.36 * wide) + face * (hs * 0.05),
            out,
        )
    });
    let spread = if sp.horns.is_empty() || sp.horns == "none" {
        1.0
    } else {
        1.6
    };
    Face {
        eyes,
        eye: hs * 0.2,
        pupil: Pupil::Bar,
        tilt: 0.1,
        ears: [-1.0f32, 1.0].map(|s| crown + x * (s * hs * 0.16 * wide.max(1.0) * spread)),
        back: -face,
    }
}

/// A boar's head: a long wedge dipping to a flat round snout, with tusks curling up beside it.
fn boar_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let face = (face - up * 0.25).normalize();
    let over = face.cross(x).normalize();
    let len = hs * 1.6 * sp.muzzle.max(0.6);
    let back = head - face * (hs * 0.3);
    let front = back + face * len + over * (hs * 0.3);
    const ROWS: [(f32, f32, f32); 5] = [
        (0.0, 0.4, 0.5),
        (0.15, 0.55, 0.7),
        (0.45, 0.42, 0.5),
        (0.85, 0.26, 0.28),
        (1.0, 0.24, 0.24),
    ];
    b.part = area("face");
    loft(b, back, front, &ROWS, hs, 1.0, None, jh);
    // The snout: a flat disc on the end.
    b.part = area("nose");
    b.tube(
        front - face * (hs * 0.04),
        front + face * (hs * 0.1),
        x,
        8,
        &[0.0, 1.0],
        move |_| (hs * 0.27, hs * 0.25),
        |_| [0.5; 3],
        move |_| one(jh),
        true,
    );
    b.part = area("jaw");
    b.egg(
        back + (front - back) * 0.55 - over * (hs * 0.3),
        Vec3::new(hs * 0.32, hs * 0.18, hs * 0.5),
        x,
        over,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    if sp.has("tusks") {
        b.part = area("tusks");
        for s in [-1.0f32, 1.0] {
            let r0 = back + (front - back) * 0.72 + x * (s * hs * 0.3) - over * (hs * 0.15);
            let pts = [
                r0,
                r0 + x * (s * hs * 0.12) + over * (hs * 0.12) - face * (hs * 0.02),
                r0 + x * (s * hs * 0.16) + over * (hs * 0.3) - face * (hs * 0.12),
            ];
            chain(b, &pts, hs * 0.06, hs * 0.015, jw);
        }
    }
    let jowl = back + (front - back) * 0.15;
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.8 + face * 0.45 + over * 0.3).normalize();
        (
            jowl + over * (hs * 0.4) + x * (s * hs * 0.42) + face * (hs * 0.15),
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.12,
        pupil: Pupil::Bar,
        tilt: 0.15,
        ears: [-1.0f32, 1.0].map(|s| back + over * (hs * 0.55) + x * (s * hs * 0.3)),
        back: -face,
    }
}

/// A cat's head: a big round skull, a short muzzle of two whisker pads and a chin, a small nose;
/// a lion's ruff behind it.
#[allow(clippy::too_many_arguments)]
fn cat_head(
    b: &mut Build,
    sp: &BeastShape,
    head: Vec3,
    face: Vec3,
    hs: f32,
    nr: f32,
    jh: u16,
    jn: u16,
    jw: u16,
) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let hs = hs * 0.85;
    let skull = head + up * (hs * 0.1);
    if sp.has("ruff") {
        b.part = area("mane");
        b.egg(
            skull - face * (hs * 0.3) - up * (hs * 0.15),
            Vec3::new(hs * 1.25, hs * 1.3, hs * 0.75),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            10,
        );
        b.egg(
            head - face * (hs * 0.9) - up * (hs * 0.7),
            Vec3::new(nr * 1.7, nr * 2.2, nr * 1.8),
            x,
            up,
            0.2,
            [0.5; 3],
            jn,
            10,
        );
    }
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.85, hs * 0.78, hs * 0.8),
        x,
        up,
        0.15,
        [0.5; 3],
        jh,
        10,
    );
    let pads = skull + face * (hs * (0.62 + 0.4 * sp.muzzle)) - up * (hs * 0.25);
    b.part = area("muzzle");
    for s in [-1.0f32, 1.0] {
        b.egg(
            pads + x * (s * hs * 0.17),
            Vec3::new(hs * 0.22, hs * 0.18, hs * 0.2),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            8,
        );
    }
    b.part = area("jaw");
    b.egg(
        pads - up * (hs * 0.17) - face * (hs * 0.06),
        Vec3::new(hs * 0.18, hs * 0.12, hs * 0.16),
        x,
        up,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    b.part = area("nose");
    b.egg(
        pads + up * (hs * 0.13) + face * (hs * 0.14),
        Vec3::new(hs * 0.1, hs * 0.07, hs * 0.06),
        x,
        up,
        0.3,
        [0.5; 3],
        jh,
        6,
    );
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.5 + face * 0.8 + up * 0.15).normalize();
        (skull + out * (hs * 0.74) + up * (hs * 0.05), out)
    });
    Face {
        eyes,
        eye: hs * 0.19,
        pupil: Pupil::Slit,
        tilt: 0.3,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.5) + up * (hs * 0.55) - fwd * (hs * 0.1)),
        back: -fwd,
    }
}

/// A bear's head: a round skull, a short broad muzzle ending in a big nose, small round ears.
fn bear_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let skull = head + up * (hs * 0.1);
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.82, hs * 0.72, hs * 0.8),
        x,
        up,
        0.1,
        [0.5; 3],
        jh,
        10,
    );
    // A bear's muzzle is short and broad, stepping down from the brow.
    let root = skull + face * (hs * 0.5) - up * (hs * 0.18);
    let tip = root + face * (hs * (0.25 + 0.4 * sp.muzzle));
    b.part = area("muzzle");
    b.tube(
        root,
        tip,
        x,
        8,
        &[0.0, 0.5, 1.0],
        move |f| (hs * (0.44 - 0.08 * f), hs * (0.38 - 0.08 * f)),
        |_| [0.5; 3],
        move |_| one(jh),
        true,
    );
    b.part = area("jaw");
    b.egg(
        root + (tip - root) * 0.5 - up * (hs * 0.3),
        Vec3::new(hs * 0.3, hs * 0.15, hs * 0.35),
        x,
        up,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    b.part = area("nose");
    b.egg(
        tip + up * (hs * 0.1),
        Vec3::new(hs * 0.2, hs * 0.13, hs * 0.12),
        x,
        up,
        0.0,
        [0.1; 3],
        jh,
        6,
    );
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.55 + face * 0.75 + up * 0.25).normalize();
        (skull + out * (hs * 0.72), out)
    });
    Face {
        eyes,
        eye: hs * 0.14,
        pupil: Pupil::Round,
        tilt: 0.1,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.55) + up * (hs * 0.55) - fwd * (hs * 0.1)),
        back: -fwd,
    }
}

/// An ape's head: a tall skull with a crest, a heavy brow, a flat muzzle low on the face.
fn ape_head(b: &mut Build, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let skull = head + up * (hs * 0.2);
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.72, hs * 0.82, hs * 0.72),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        10,
    );
    b.part = area("crown");
    b.egg(
        skull + up * (hs * 0.55) - face * (hs * 0.2),
        Vec3::new(hs * 0.4, hs * 0.4, hs * 0.55),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        8,
    );
    b.part = area("face");
    b.egg(
        skull + face * (hs * 0.55) + up * (hs * 0.18),
        Vec3::new(hs * 0.7, hs * 0.18, hs * 0.25),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        8,
    );
    b.part = area("muzzle");
    b.egg(
        skull + face * (hs * 0.52) - up * (hs * 0.35),
        Vec3::new(hs * 0.55, hs * 0.38, hs * 0.35),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        10,
    );
    b.part = area("jaw");
    b.egg(
        skull + face * (hs * 0.35) - up * (hs * 0.65),
        Vec3::new(hs * 0.45, hs * 0.2, hs * 0.35),
        x,
        up,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    b.part = area("nose");
    for s in [-1.0f32, 1.0] {
        b.ball(
            skull + face * (hs * 0.82) - up * (hs * 0.18) + x * (s * hs * 0.12),
            Vec3::splat(hs * 0.08),
            0.0,
            [0.1; 3],
            jh,
            6,
        );
    }
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.3 + face * 0.95).normalize();
        (
            skull + face * (hs * 0.6) + x * (s * hs * 0.25) + up * (hs * 0.02),
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.1,
        pupil: Pupil::Round,
        tilt: 0.0,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.7)),
        back: -face,
    }
}

/// An elephant's head: a great domed skull, the trunk hanging along its bones, ivory tusks.
fn elephant_head(
    b: &mut Build,
    sp: &BeastShape,
    head: Vec3,
    face: Vec3,
    hs: f32,
    jh: u16,
    bone: &BoneAt,
) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let hs = hs * 0.55;
    let skull = head + up * (hs * 0.25);
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.7, hs * 0.85, hs * 0.75),
        x,
        up,
        0.2,
        [0.5; 3],
        jh,
        10,
    );
    if sp.has("shaggy") {
        // A mammoth's cap of fur, high on its bulging forehead.
        b.part = area("mane");
        b.egg(
            skull + up * (hs * 0.55) + face * (hs * 0.1),
            Vec3::new(hs * 0.55, hs * 0.45, hs * 0.55),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            10,
        );
    }
    b.part = area("trunk");
    let mut pts = vec![(skull + face * (hs * 0.55) - up * (hs * 0.2), jh)];
    for n in ["trunk_01", "trunk_02", "trunk_03", "trunk_04", "trunk_end"] {
        if let Some(p) = bone(n) {
            pts.push(p);
        }
    }
    let n = pts.len();
    for i in 0..n - 1 {
        let ra = hs * (0.32 - 0.22 * i as f32 / (n - 1) as f32);
        let rz = hs * (0.32 - 0.22 * (i + 1) as f32 / (n - 1) as f32);
        let bone_i = pts[i.max(1)].1;
        b.tube(
            pts[i].0,
            pts[i + 1].0,
            x,
            8,
            &[0.0, 1.0],
            move |f| {
                let r = ra + (rz - ra) * f;
                (r, r)
            },
            |_| [0.5; 3],
            move |_| one(bone_i),
            i + 2 == n,
        );
        b.ball(pts[i].0, Vec3::splat(ra), 0.0, [0.5; 3], bone_i, 8);
    }
    if sp.has("ivory") {
        b.part = area("tusks");
        for s in [-1.0f32, 1.0] {
            let r0 = skull + face * (hs * 0.45) - up * (hs * 0.4) + x * (s * hs * 0.3);
            let q = |v: Vec3| r0 + v * hs;
            if sp.has("ivoryCurved") {
                // A mammoth's tusks sweep down, out and up again, curling in at the tips.
                let tusk = [
                    r0,
                    q(face * 0.5 - up * 0.6 + x * (s * 0.15)),
                    q(face * 1.1 - up * 0.65 + x * (s * 0.4)),
                    q(face * 1.5 - up * 0.2 + x * (s * 0.4)),
                    q(face * 1.55 + up * 0.35 + x * (s * 0.1)),
                ];
                chain(b, &tusk, hs * 0.12, hs * 0.04, jh);
            } else {
                let tusk = [
                    r0,
                    q(face * 0.45 - up * 0.35 + x * (s * 0.05)),
                    q(face * 0.9 - up * 0.35 + x * (s * 0.02)),
                    q(face * 1.15 - up * 0.1),
                ];
                chain(b, &tusk, hs * 0.09, hs * 0.03, jh);
            }
        }
    }
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.8 + face * 0.5 + up * 0.1).normalize();
        (skull + out * (hs * 0.7) - up * (hs * 0.05), out)
    });
    Face {
        eyes,
        eye: hs * 0.11,
        pupil: Pupil::Round,
        tilt: 0.1,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.6) - fwd * (hs * 0.15)),
        back: -fwd,
    }
}

/// A rhino's head: a long heavy wedge dipping to the mouth, two horns on the nose.
fn rhino_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let x = Vec3::X;
    let hs = hs * 0.5;
    let over = face.cross(x).normalize();
    let len = hs * 2.0 * sp.muzzle.max(0.6);
    let back = head - face * (hs * 0.4);
    let front = back + face * len + over * (hs * 0.2);
    const ROWS: [(f32, f32, f32); 5] = [
        (0.0, 0.45, 0.5),
        (0.15, 0.58, 0.72),
        (0.5, 0.48, 0.55),
        (0.88, 0.38, 0.38),
        (1.0, 0.3, 0.3),
    ];
    b.part = area("face");
    loft(b, back, front, &ROWS, hs, 1.0, None, jh);
    b.part = area("jaw");
    b.egg(
        back + (front - back) * 0.75 - over * (hs * 0.3),
        Vec3::new(hs * 0.35, hs * 0.2, hs * 0.4),
        x,
        over,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    if sp.has("noseHorn") {
        b.part = area("horns");
        let n0 = back + (front - back) * 0.88 + over * (hs * 0.3);
        cone(
            b,
            n0,
            n0 + (over * 1.0 + face * 0.35).normalize() * (hs * 0.95),
            hs * 0.2,
            jh,
        );
        let n1 = back + (front - back) * 0.6 + over * (hs * 0.45);
        cone(
            b,
            n1,
            n1 + (over * 1.0 + face * 0.2).normalize() * (hs * 0.45),
            hs * 0.15,
            jh,
        );
    }
    let jowl = back + (front - back) * 0.3;
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.9 + face * 0.35).normalize();
        (jowl + over * (hs * 0.2) + x * (s * hs * 0.52), out)
    });
    Face {
        eyes,
        eye: hs * 0.1,
        pupil: Pupil::Round,
        tilt: 0.1,
        ears: [-1.0f32, 1.0].map(|s| back + over * (hs * 0.55) + x * (s * hs * 0.35)),
        back: -face,
    }
}

/// A crocodile's head: a long V from above with a flat top line, the eyes and nostrils on low
/// bumps along it. Its depth is all below: the jaw deepest at the hinge behind the eyes,
/// tapering to the snout, the mouth's line running back past the eyes, teeth along it.
fn croc_head(b: &mut Build, sp: &BeastShape, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let face = Vec3::new(0.0, 0.0, face.z.signum().max(1.0));
    let len = hs * (0.8 + 0.9 * sp.muzzle);
    let back = head - face * (hs * 0.35) + up * (hs * 0.05);
    let front = back + face * len;
    // The upper head: the skull table and snout, a thin slab, its top line level.
    const TOP: [(f32, f32, f32); 5] = [
        (0.0, 0.5, 0.16),
        (0.2, 0.5, 0.15),
        (0.5, 0.33, 0.11),
        (0.9, 0.26, 0.08),
        (1.0, 0.25, 0.06),
    ];
    b.part = area("face");
    loft(b, back, front, &TOP, hs, 1.0, None, jh);
    // The lower jaw, deep at the back, its bottom line rising to the snout's tip. Its sides
    // are the body's color and only its underside pale, so no light band smiles along it.
    const JAW: [(f32, f32, f32); 5] = [
        (0.0, 0.48, 0.24),
        (0.2, 0.47, 0.2),
        (0.5, 0.31, 0.12),
        (0.9, 0.25, 0.06),
        (1.0, 0.24, 0.05),
    ];
    b.part = area("coat");
    loft(
        b,
        back - up * (hs * 0.3),
        front - up * (hs * 0.09),
        &JAW,
        hs,
        0.98,
        None,
        jw,
    );
    // Teeth along the mouth's line, pointing down from the upper jaw.
    b.part = area("keep");
    for i in 0..8 {
        let t = 0.18 + 0.75 * i as f32 / 7.0;
        let jr = TOP.iter().rposition(|r| r.0 <= t).unwrap_or(0).min(3);
        let w =
            hs * (TOP[jr].1 + (TOP[jr + 1].1 - TOP[jr].1) * (t - TOP[jr].0) / (TOP[jr + 1].0 - TOP[jr].0));
        let mouth = -hs * (0.13 - 0.06 * t);
        for s in [-1.0f32, 1.0] {
            let p = back + (front - back) * t + x * (s * w * 0.97) + up * mouth;
            let tooth = [p, p + face * (hs * 0.06), p - up * (hs * 0.08)];
            b.tri(tooth, [0.95, 0.92, 0.82], [one(jh); 3]);
            b.tri([tooth[0], tooth[2], tooth[1]], [0.95, 0.92, 0.82], [one(jh); 3]);
        }
    }
    // The nostrils: one low bump on the end of the snout.
    b.part = area("nose");
    b.egg(
        front - face * (hs * 0.1) + up * (hs * 0.06),
        Vec3::new(hs * 0.12, hs * 0.05, hs * 0.09),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        6,
    );
    // The eyes set into the bulges at the back of the skull table, low on their front,
    // looking out to the sides.
    b.part = area("face");
    // Each bulge is a mound sunk into the skull table, its sides sloping into it all round.
    let (bw, bh, bl) = (hs * 0.24, hs * 0.13, hs * 0.32);
    let bumps = [-1.0f32, 1.0].map(|s| back + face * (hs * 0.16) + x * (s * hs * 0.24) + up * (hs * 0.17));
    let slope = |f: f32| 1.0 - 0.7 * f * f;
    for p in bumps {
        b.tube(
            p - up * (bh * 0.6),
            p + up * bh,
            x,
            10,
            &[0.0, 0.4, 0.7, 0.88, 1.0],
            move |f| (bw * slope(f), bl * slope(f)),
            |_| [0.5; 3],
            move |_| one(jh),
            true,
        );
    }
    let eyes = [0usize, 1].map(|i| {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let out = (x * s * 0.6 + face * 0.8 + up * 0.15).normalize();
        // Low on the mound's front side, where it has risen about a third of its height.
        let f = 0.45;
        let (dx, dz) = (out.x, out.z);
        let t = slope(f) / ((dx / bw).powi(2) + (dz / bl).powi(2)).sqrt();
        (
            bumps[i] + up * (bh * (1.6 * f - 0.6)) + Vec3::new(dx * t, 0.0, dz * t),
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.095,
        pupil: Pupil::Slit,
        tilt: 0.0,
        ears: bumps,
        back: -face,
    }
}

/// A turtle's or tortoise's shell: a dome over the body, low or high, a flat plastron under
/// it, and a lip all round where they meet.
fn shell(b: &mut Build, sp: &BeastShape, pelvis: Vec3, chest: Vec3, k: f32, spine: [u16; 4]) {
    let (x, up) = (Vec3::X, Vec3::Y);
    let mid = (pelvis + chest) * 0.5;
    let half = (chest.z - pelvis.z) * 0.5 + 0.35 * k;
    let (wide, tall) = (half * 0.85, half * if sp.has("shellHigh") { 0.85 } else { 0.42 });
    let base = Vec3::new(0.0, mid.y * 0.55, mid.z);
    let dome = |f: f32| (1.0 - f * f).max(0.0).sqrt().max(0.08);
    let bones = move |_f: f32| two(spine[1], spine[2], 0.5);
    b.part = area("shell");
    b.tube(
        base,
        base + up * tall,
        x,
        12,
        &[0.0, 0.25, 0.5, 0.7, 0.85, 0.95, 1.0],
        move |f| (wide * dome(f), half * dome(f)),
        |_| [0.5; 3],
        bones,
        true,
    );
    // The lip, a little proud of the dome.
    b.tube(
        base - up * (0.06 * k),
        base + up * (0.05 * k),
        x,
        12,
        &[0.0, 1.0],
        move |_| (wide * 1.04, half * 1.04),
        |_| [0.5; 3],
        bones,
        false,
    );
    b.part = area("plastron");
    b.egg(
        base - up * (0.06 * k),
        Vec3::new(wide * 0.9, 0.08 * k, half * 0.92),
        x,
        up,
        0.0,
        [0.5; 3],
        spine[1],
        10,
    );
}

/// A turtle's head: a blunt rounded wedge with a beak, no teeth, the eyes at its sides.
fn turtle_head(b: &mut Build, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let hs = hs * 1.0;
    b.part = area("face");
    b.egg(
        head,
        Vec3::new(hs * 0.42, hs * 0.4, hs * 0.55),
        x,
        up,
        0.15,
        [0.5; 3],
        jh,
        10,
    );
    b.part = area("muzzle");
    b.egg(
        head + face * (hs * 0.42) - up * (hs * 0.05),
        Vec3::new(hs * 0.3, hs * 0.28, hs * 0.3),
        x,
        up,
        0.2,
        [0.5; 3],
        jh,
        8,
    );
    b.part = area("jaw");
    b.egg(
        head + face * (hs * 0.3) - up * (hs * 0.24),
        Vec3::new(hs * 0.3, hs * 0.13, hs * 0.35),
        x,
        up,
        0.0,
        [0.5; 3],
        jw,
        8,
    );
    b.part = area("nose");
    for s in [-1.0f32, 1.0] {
        b.ball(
            head + face * (hs * 0.7) + up * (hs * 0.06) + x * (s * hs * 0.07),
            Vec3::splat(hs * 0.03),
            0.0,
            [0.1; 3],
            jh,
            4,
        );
    }
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.8 + face * 0.55 + up * 0.15).normalize();
        (
            head + face * (hs * 0.18) + x * (s * hs * 0.36) + up * (hs * 0.1),
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.12,
        pupil: Pupil::Round,
        tilt: 0.0,
        ears: [head; 2],
        back: -face,
    }
}

/// A frog's head: one broad flat wedge running on from the body with no neck, round from
/// above, a wide mouth line, and big eyes bulging up from the top.
#[allow(clippy::too_many_arguments)]
fn frog_head(
    b: &mut Build,
    sp: &BeastShape,
    chest: Vec3,
    head: Vec3,
    face: Vec3,
    hs: f32,
    jh: u16,
    jw: u16,
) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let _ = sp;
    // The head is about the body's length over two and a half, running on from its front.
    let _ = head;
    let back = chest - Vec3::Z * (hs * 0.25);
    let front = back + (face + Vec3::Y * 0.1).normalize() * (hs * 1.05);
    const TOP: [(f32, f32, f32); 5] = [
        (0.0, 0.85, 0.32),
        (0.3, 0.85, 0.3),
        (0.6, 0.72, 0.24),
        (0.88, 0.5, 0.16),
        (1.0, 0.28, 0.1),
    ];
    b.part = area("face");
    loft(b, back, front, &TOP, hs, 1.0, None, jh);
    const JAW: [(f32, f32, f32); 5] = [
        (0.0, 0.82, 0.22),
        (0.3, 0.83, 0.2),
        (0.6, 0.7, 0.15),
        (0.88, 0.48, 0.1),
        (1.0, 0.26, 0.06),
    ];
    b.part = area("jaw");
    loft(
        b,
        back - up * (hs * 0.18),
        front - up * (hs * 0.1),
        &JAW,
        hs,
        1.0,
        None,
        jw,
    );
    b.part = area("crown");
    let at = back + (front - back) * 0.5;
    let bumps = [-1.0f32, 1.0].map(|s| at + x * (s * hs * 0.42) + up * (hs * 0.26));
    for p in bumps {
        b.ball(p, Vec3::new(hs * 0.2, hs * 0.18, hs * 0.2), 0.0, [0.5; 3], jh, 10);
    }
    let eyes = [0usize, 1].map(|i| {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let out = (x * s * 0.7 + face * 0.5 + up * 0.45).normalize();
        (
            bumps[i] + Vec3::new(out.x * hs * 0.2, out.y * hs * 0.18, out.z * hs * 0.2) * 0.9,
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.17,
        pupil: Pupil::Bar,
        tilt: 0.0,
        ears: bumps,
        back: -face,
    }
}

/// An owlbear's head: a bear's skull with an owl's face, a flat round disc of feathers, big
/// round eyes set in it, a hooked beak between them, and tufts for ears.
fn owl_head(b: &mut Build, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    // An owl's head, big and round; its face a flat disc rimmed darker, the eyes forward under
    // heavy feathered brows that slant down to a great hooked beak.
    let hs = hs * 1.05;
    let skull = head + up * (hs * 0.15) - face * (hs * 0.1);
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.82, hs * 0.78, hs * 0.72),
        x,
        up,
        0.05,
        [0.5; 3],
        jh,
        12,
    );
    let disc = skull + face * (hs * 0.5);
    b.part = area("rim");
    b.egg(
        disc + up * (hs * 0.02),
        Vec3::new(hs * 0.76, hs * 0.68, hs * 0.13),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        12,
    );
    b.part = area("disc");
    for s in [-1.0f32, 1.0] {
        b.egg(
            disc + face * (hs * 0.07) + x * (s * hs * 0.31) - up * (hs * 0.04),
            Vec3::new(hs * 0.36, hs * 0.44, hs * 0.1),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            12,
        );
    }
    // The brows: a dark wedge over each eye, high at the outside, low between them.
    b.part = area("rim");
    for s in [-1.0f32, 1.0] {
        let slope = (x * s * 1.0 + up * 0.55).normalize();
        let c = disc + face * (hs * 0.2) + x * (s * hs * 0.28) + up * (hs * 0.25);
        b.egg(
            c,
            Vec3::new(hs * 0.32, hs * 0.08, hs * 0.12),
            slope,
            slope.cross(face).normalize() * -s,
            0.0,
            [0.5; 3],
            jh,
            8,
        );
    }
    // A crest of long feathers swept back over the crown.
    b.part = area("back");
    for (i, s) in [-0.3f32, 0.0, 0.3].iter().enumerate() {
        let base = skull + up * (hs * 0.6) + x * (s * hs) - fwd * (hs * 0.1 * i as f32);
        pyramid(
            b,
            base,
            base + (up * 0.6 - fwd * 0.8 + x * (s * 0.5)).normalize() * (hs * 0.6),
            x,
            hs * 0.2,
            hs * 0.08,
            jh,
        );
    }
    b.part = area("beak");
    let root = disc + face * (hs * 0.2) + up * (hs * 0.02);
    let pts = [
        root,
        root + face * (hs * 0.22) - up * (hs * 0.04),
        root + face * (hs * 0.26) - up * (hs * 0.28),
        root + face * (hs * 0.12) - up * (hs * 0.44),
    ];
    chain(b, &pts, hs * 0.17, hs * 0.02, jh);
    b.part = area("beak");
    let low = root - up * (hs * 0.26);
    chain(
        b,
        &[
            low,
            low + face * (hs * 0.12) - up * (hs * 0.04),
            low + face * (hs * 0.15) - up * (hs * 0.1),
        ],
        hs * 0.1,
        hs * 0.02,
        jw,
    );
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.15 + face + up * 0.02).normalize();
        (
            disc + face * (hs * 0.24) + x * (s * hs * 0.3) + up * (hs * 0.06),
            out,
        )
    });
    Face {
        eyes,
        eye: hs * 0.21,
        pupil: Pupil::Round,
        tilt: 0.25,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.55) + up * (hs * 0.62) + fwd * (hs * 0.1)),
        back: -fwd,
    }
}

/// A rabbit's head: a round skull, a short blunt muzzle in two cheeks, a small nose, and the
/// eyes high on its sides.
fn rabbit_head(b: &mut Build, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let skull = head + up * (hs * 0.1);
    b.part = area("face");
    b.egg(
        skull,
        Vec3::new(hs * 0.6, hs * 0.62, hs * 0.75),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        10,
    );
    b.part = area("muzzle");
    let m = skull + face * (hs * 0.55) - up * (hs * 0.18);
    for s in [-1.0f32, 1.0] {
        b.egg(
            m + x * (s * hs * 0.14),
            Vec3::new(hs * 0.22, hs * 0.22, hs * 0.25),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            8,
        );
    }
    b.part = area("jaw");
    b.egg(
        m - up * (hs * 0.16) - face * (hs * 0.05),
        Vec3::new(hs * 0.15, hs * 0.1, hs * 0.15),
        x,
        up,
        0.0,
        [0.5; 3],
        jw,
        6,
    );
    b.part = area("nose");
    b.egg(
        m + face * (hs * 0.22) + up * (hs * 0.1),
        Vec3::new(hs * 0.08, hs * 0.06, hs * 0.05),
        x,
        up,
        0.0,
        [0.5; 3],
        jh,
        6,
    );
    let eyes = [-1.0f32, 1.0].map(|s| {
        let out = (x * s * 0.85 + face * 0.45 + up * 0.15).normalize();
        (skull + out * (hs * 0.62) + up * (hs * 0.05), out)
    });
    Face {
        eyes,
        eye: hs * 0.17,
        pupil: Pupil::Round,
        tilt: 0.1,
        ears: [-1.0f32, 1.0].map(|s| skull + x * (s * hs * 0.2) + up * (hs * 0.5) - fwd * (hs * 0.15)),
        back: -fwd,
    }
}

/// A hippo's head: a great box of a muzzle, broadest at the front, the eyes, ears and nostrils
/// all up on top so they clear the water.
fn hippo_head(b: &mut Build, head: Vec3, face: Vec3, hs: f32, jh: u16, jw: u16) -> Face {
    let (x, up) = (Vec3::X, Vec3::Y);
    let hs = hs * 0.4;
    let back = head - face * (hs * 0.4);
    let front = back + face * (hs * 1.6);
    const ROWS: [(f32, f32, f32); 5] = [
        (0.0, 0.55, 0.5),
        (0.3, 0.5, 0.42),
        (0.6, 0.5, 0.38),
        (0.85, 0.62, 0.42),
        (1.0, 0.58, 0.36),
    ];
    b.part = area("face");
    loft(b, back, front, &ROWS, hs, 1.0, None, jh);
    const JAW: [(f32, f32, f32); 5] = [
        (0.0, 0.5, 0.3),
        (0.3, 0.48, 0.25),
        (0.6, 0.5, 0.24),
        (0.85, 0.6, 0.26),
        (1.0, 0.55, 0.2),
    ];
    b.part = area("jaw");
    loft(
        b,
        back - up * (hs * 0.4),
        front - up * (hs * 0.35),
        &JAW,
        hs,
        1.0,
        None,
        jw,
    );
    b.part = area("nose");
    for s in [-1.0f32, 1.0] {
        b.egg(
            front - face * (hs * 0.15) + up * (hs * 0.33) + x * (s * hs * 0.2),
            Vec3::new(hs * 0.1, hs * 0.06, hs * 0.1),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            6,
        );
    }
    b.part = area("crown");
    let bumps = [-1.0f32, 1.0].map(|s| back + face * (hs * 0.25) + x * (s * hs * 0.35) + up * (hs * 0.42));
    for p in bumps {
        b.ball(p, Vec3::new(hs * 0.14, hs * 0.1, hs * 0.16), 0.0, [0.5; 3], jh, 8);
    }
    let eyes = [0usize, 1].map(|i| {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let out = (x * s * 0.75 + face * 0.55 + up * 0.25).normalize();
        (bumps[i] + out * (hs * 0.12), out)
    });
    Face {
        eyes,
        eye: hs * 0.1,
        pupil: Pupil::Round,
        tilt: 0.0,
        ears: [-1.0f32, 1.0].map(|s| back + x * (s * hs * 0.4) + up * (hs * 0.45) - face * (hs * 0.1)),
        back: -face,
    }
}

/// Ears by kind, at `base` on a side.
#[allow(clippy::too_many_arguments)]
fn ears(b: &mut Build, sp: &BeastShape, base: Vec3, side: f32, back: Vec3, hs: f32, jh: u16, bone: &BoneAt) {
    let (x, up) = (Vec3::X, Vec3::Y);
    b.part = area("ears");
    let lean = |tall: f32| (up * 1.0 + x * side * 0.3 + back * 0.15).normalize() * (hs * tall);
    let kind = if sp.body == "squirrel" {
        "squirrel"
    } else {
        sp.ears.as_str()
    };
    match kind {
        // A squirrel's ears are small, upright and rounded.
        "squirrel" => b.egg(
            base + lean(0.22),
            Vec3::new(hs * 0.22, hs * 0.3, hs * 0.07),
            x,
            (up + back * 0.2).normalize(),
            0.3,
            [0.5; 3],
            jh,
            8,
        ),
        "pointed" => pyramid(b, base, base + lean(0.55), x, hs * 0.42, hs * 0.15, jh),
        "cat" => pyramid(b, base, base + lean(0.42), x, hs * 0.4, hs * 0.13, jh),
        "kitty" => pyramid(b, base, base + lean(0.6), x, hs * 0.48, hs * 0.15, jh),
        "leaf" => pyramid(b, base, base + lean(0.5), x, hs * 0.24, hs * 0.1, jh),
        "tall" => {
            // A rabbit's long ears stand up and lean back, a flat leaf each.
            let tip = base + (up * 1.0 + back * 0.45 + x * side * 0.12).normalize() * (hs * 1.3);
            b.tube(
                base,
                tip,
                x,
                6,
                &[0.0, 0.3, 0.8, 1.0],
                move |f| {
                    (
                        hs * 0.3 * (1.0 - f * f).max(0.05).sqrt() * (0.7 + 0.6 * (f * PI).sin()),
                        hs * 0.07,
                    )
                },
                |_| [0.5; 3],
                move |_| one(jh),
                true,
            );
        }
        "small" => {
            // Small ears stand out to the side, a little drooped.
            let tip = base + (x * side * 1.0 + up * 0.2 + back * 0.3).normalize() * (hs * 0.35);
            pyramid(b, base, tip, up, hs * 0.18, hs * 0.07, jh)
        }
        // A rodent's round ears are big, thin and stand out.
        "round" if rodent(sp) => b.egg(
            base + up * (hs * 0.12) + x * (side * hs * 0.08),
            Vec3::new(hs * 0.3, hs * 0.3, hs * 0.05),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            8,
        ),
        "round" => b.egg(
            base + up * (hs * 0.08),
            Vec3::new(hs * 0.2, hs * 0.2, hs * 0.08),
            x,
            up,
            0.0,
            [0.5; 3],
            jh,
            8,
        ),
        "fan" => {
            // Great flat flaps against the sides of the head, on their own bones.
            let name = if side > 0.0 { "ear_l" } else { "ear_r" };
            let (p, i) = bone(name).unwrap_or((base, jh));
            let _ = p;
            let c = base + x * (side * hs * 0.12) - up * (hs * 0.25) - Vec3::Z * (hs * 0.1);
            b.egg(
                c,
                Vec3::new(hs * 0.06, hs * 0.62, hs * 0.5),
                x,
                up,
                0.3,
                [0.5; 3],
                i,
                10,
            );
        }
        _ => {}
    }
}

/// Feet by kind on `ground`: a paw (a long flat one out to the ball of the foot for a bear's
/// hind foot), a hoof, a round pad with nails, or a lizard's splayed claws.
fn feet(b: &mut Build, sp: &BeastShape, ground: Vec3, ball: Option<Vec3>, r: f32, side: f32, bone: u16) {
    let (x, up, fwd) = (Vec3::X, Vec3::Y, Vec3::Z);
    let claws = |b: &mut Build, front: Vec3, n: usize, spread: f32, len: f32| {
        b.part = area("keep");
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32 - 0.5;
            let p = front + x * (t * spread);
            cone(
                b,
                p,
                p + (fwd + x * (t * 0.6)).normalize() * len - up * (len * 0.3),
                r * 0.12,
                bone,
            );
        }
    };
    match sp.feet.as_str() {
        "hoof" => {
            b.part = area("hooves");
            b.tube(
                ground + up * (r * 0.75),
                ground,
                x,
                8,
                &[0.0, 1.0],
                move |f| (r * (0.68 + 0.12 * f), r * (0.68 + 0.12 * f)),
                |_| [0.5; 3],
                move |_| one(bone),
                true,
            );
        }
        "pad" => {
            b.part = area("shins");
            b.tube(
                ground + up * (r * 0.6),
                ground,
                x,
                10,
                &[0.0, 1.0],
                move |f| (r * (0.8 + 0.15 * f), r * (0.8 + 0.15 * f)),
                |_| [0.5; 3],
                move |_| one(bone),
                true,
            );
            b.part = area("keep");
            for t in [-0.4f32, 0.0, 0.4] {
                b.ball(
                    ground + up * (r * 0.15) + fwd * (r * 0.88) + x * (t * r),
                    Vec3::new(r * 0.18, r * 0.14, r * 0.1),
                    0.0,
                    [0.85, 0.8, 0.7],
                    bone,
                    6,
                );
            }
        }
        "claw" => {
            b.part = area("paws");
            b.egg(
                ground + up * (r * 0.35) + fwd * (r * 0.3) + x * (side * r * 0.3),
                Vec3::new(r * 1.1, r * 0.4, r * 1.0),
                x,
                up,
                0.0,
                [0.5; 3],
                bone,
                8,
            );
            // A frog's toes are soft, with no claws.
            if !sp.has("hop") {
                claws(
                    b,
                    ground + up * (r * 0.2) + fwd * (r * 1.1) + x * (side * r * 0.3),
                    4,
                    r * 1.2,
                    r * 0.35,
                );
            }
        }
        _ => {
            b.part = area("paws");
            // A bear walks on its soles; a rabbit's hind feet are long and flat too.
            let plantigrade = sp.family == "ursine" || sp.has("hop");
            match ball.filter(|_| plantigrade) {
                Some(ball) => {
                    let heel = Vec3::new(ground.x, 0.0, ground.z - 0.06 * sp.k0);
                    let toe = Vec3::new(ball.x, 0.0, ball.z);
                    let c = (heel + toe) * 0.5 + up * (r * 0.4);
                    b.egg(
                        c,
                        Vec3::new(r * 0.95, r * 0.45, (toe - heel).length() * 0.6 + r * 0.6),
                        x,
                        up,
                        0.0,
                        [0.5; 3],
                        bone,
                        8,
                    );
                    claws(
                        b,
                        Vec3::new(toe.x, r * 0.3, toe.z + r * 0.7),
                        4,
                        r * 1.2,
                        r * 0.45,
                    );
                }
                None if sp.has("knuckles") => {
                    // A fist down on its knuckles.
                    b.egg(
                        ground + up * (r * 0.75) + fwd * (r * 0.2),
                        Vec3::new(r * 0.9, r * 0.75, r * 0.85),
                        x,
                        up,
                        0.0,
                        [0.5; 3],
                        bone,
                        8,
                    );
                    b.egg(
                        ground + up * (r * 0.32) + fwd * (r * 0.45),
                        Vec3::new(r * 0.85, r * 0.32, r * 0.5),
                        x,
                        up,
                        0.0,
                        [0.5; 3],
                        bone,
                        8,
                    );
                }
                None => {
                    b.egg(
                        ground + up * (r * 0.45) + fwd * (r * 0.45),
                        Vec3::new(r * 0.95, r * 0.5, r * 1.25),
                        x,
                        up,
                        0.0,
                        [0.5; 3],
                        bone,
                        8,
                    );
                    if plantigrade {
                        claws(b, ground + up * (r * 0.3) + fwd * (r * 1.5), 4, r * 1.2, r * 0.45);
                    }
                }
            }
        }
    }
}

/// Paints every face by its area as the frame's painter does, the body's faces by the way they
/// face: the back above, the belly below, the coat between, the crown over the head.
/// Returns each face's mark for the shader to draw.
fn paint(b: &Build, saddle: bool) -> Vec<Option<Coat>> {
    let mut coats = vec![None; b.corners.len() / 3];
    for t in 0..b.corners.len() / 3 {
        let part = b.parts[t * 3] as usize;
        if part == 0 {
            continue;
        }
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let name = match AREAS[part] {
            "body" if saddle && n.y > 0.55 => "back",
            "body" if n.y < -0.5 => "belly",
            "body" => "coat",
            "coat" if saddle && n.y > 0.6 => "back",
            "coat" if n.y < -0.4 => "belly",
            "face" if saddle && n.y > 0.65 => "crown",
            a => a,
        };
        // A shell's plates: a checker of two tones, by which way each face looks.
        let tone = if name == "shell" {
            let band = (n.y.clamp(-1.0, 1.0).asin() * 2.2).round() as i32;
            let sector = (n.x.atan2(n.z) / (std::f32::consts::TAU / 7.0)).round() as i32;
            if (band + sector).rem_euclid(2) == 0 {
                0.8
            } else {
                1.0
            }
        } else {
            1.0
        };
        // A near-black iris is lifted to a deep brown, so the pupil and rim show against it.
        // An owlbear's face disc and rim, in colorations made before they had their own colors.
        let or = match name {
            "disc" => Some(("belly", 1.0)),
            "rim" => Some(("coat", 0.6)),
            _ => None,
        };
        coats[t] = Some(Coat {
            lift: Lift::Brown,
            or,
            ..Coat::of(name, tone)
        });
    }
    coats
}

/// How a face is painted: an area of the coloration at a tone, with any marks the body draws of
/// its own. Nothing here is a color: the coloration gives those, so a model can be repainted in
/// any of its creature's colorations.
#[derive(Clone, PartialEq)]
pub(super) struct Coat {
    pub area: &'static str,
    pub tone: f64,
    /// Marks the body draws itself, as a fish's bars, before the coloration's own.
    pub added: Vec<Added>,
    /// Whether the added marks stand alone, the coloration's own left off.
    pub only_added: bool,
    /// An area to paint instead when the coloration patches or stripes that area itself, as a
    /// coral snake's rings stand in for a snake's own markings.
    pub plain: Option<&'static str>,
    /// What a near-black iris (the `eyes` area) is lifted to, so its pupil shows.
    pub lift: Lift,
    /// An area to paint instead where the coloration doesn't name this one, as an owl's face
    /// disc goes in its belly's color in colorations made before it had one.
    pub or: Option<(&'static str, f64)>,
}

impl Coat {
    pub fn of(area: &'static str, tone: f64) -> Self {
        Self {
            area,
            tone,
            added: Vec::new(),
            only_added: false,
            plain: None,
            lift: Lift::None,
            or: None,
        }
    }

    /// What a model's paint carries of the coat besides its area and tone: the marks it draws
    /// of its own, whether they stand alone, and the area it goes plain in. Null for none.
    fn note(&self) -> Value {
        let mut note = serde_json::Map::new();
        if !self.added.is_empty() {
            let marks: Vec<Value> = self
                .added
                .iter()
                .map(|m| {
                    serde_json::json!({"style": m.style, "area": m.area, "tone": m.tone, "scale": m.scale,
                        "a": m.a, "b": m.b, "seed": m.seed})
                })
                .collect();
            note.insert("marks".into(), marks.into());
        }
        if self.only_added {
            note.insert("only".into(), true.into());
        }
        if let Some(plain) = self.plain {
            note.insert("plain".into(), plain.into());
        }
        if let Some(lift) = self.lift.name() {
            note.insert("lift".into(), lift.into());
        }
        if note.is_empty() {
            Value::Null
        } else {
            Value::Object(note)
        }
    }
}

/// What a near-black iris becomes: left as it is, a deep brown, or a bird's yellow.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lift {
    None,
    Brown,
    Yellow,
}

impl Lift {
    /// Its name as a model's paint notes it, none for none.
    fn name(self) -> Option<&'static str> {
        match self {
            Lift::None => None,
            Lift::Brown => Some("brown"),
            Lift::Yellow => Some("yellow"),
        }
    }
}

/// A mark a body draws of its own, in an area of the coloration's color at a tone.
#[derive(Clone, PartialEq)]
pub(super) struct Added {
    pub style: u32,
    pub area: &'static str,
    pub tone: f64,
    pub scale: f64,
    pub a: f64,
    pub b: f64,
    pub seed: f64,
}

/// The area and tone of a face's coat, and its note.
type Painted = (&'static str, f64, Value);

/// Paints each face as its coat says, in the painter's coloration: its color, its flesh's wear
/// where it has one, and the marks the shader draws over it. Gives back each face's marks, and
/// the area and tone it was painted in.
fn put_on(
    b: &mut Build,
    painter: &Painter,
    coats: &[Option<Coat>],
    wear: Option<&Wear>,
) -> (Vec<Vec<ShaderMark>>, Vec<Option<Painted>>) {
    use super::super::math::hash_at;
    use super::super::mesh::worn;
    let mut marks = vec![Vec::new(); coats.len()];
    let mut painted = vec![None; coats.len()];
    for (t, coat) in coats.iter().enumerate() {
        let Some(coat) = coat else { continue };
        let (area, tone) = match coat.or {
            Some(or) if !painter.names(coat.area) => (or.0, coat.tone * or.1),
            _ => (coat.area, coat.tone),
        };
        let p = [b.corners[t * 3], b.corners[t * 3 + 1], b.corners[t * 3 + 2]];
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        let name = match coat.plain {
            Some(plain) if painter.shader_marks_of(plain).iter().any(|m| m.style >= 5) => plain,
            _ => area,
        };
        painted[t] = Some((area, tone, coat.note()));
        let mut found = if coat.only_added {
            Vec::new()
        } else {
            painter.shader_marks_of(name)
        };
        for (i, m) in coat.added.iter().enumerate() {
            let color = painter.paint_marked(m.area, m.tone, [0.0; 3], false);
            found.insert(
                i,
                ShaderMark {
                    style: m.style,
                    color,
                    scale: m.scale,
                    a: m.a,
                    b: m.b,
                    seed: m.seed,
                },
            );
        }
        found.truncate(2);
        let spotted = !found.is_empty();
        let mut c = painter
            .paint_marked(name, tone, mid.to_array().map(f64::from), !spotted)
            .map(|v| v as f32);
        if name == "eyes" {
            c = lifted(c, coat.lift.name());
        }
        // A flesh's wear: its colors by a hash of the face, its corners jittered. Spotted areas
        // keep their ground color clean under the spots.
        let kept = matches!(name, "eyes" | "pupils") || spotted;
        if let Some(w) = wear.filter(|w| !kept && w.only.as_ref().is_none_or(|o| o.iter().any(|a| a == name)))
        {
            let at = mid.to_array().map(f64::from);
            let rgb = worn(c.map(f64::from), &w.style, hash_at(&at, w.seed + 1));
            if !rgb.iter().any(|v| v.is_nan()) {
                c = rgb.map(|v| v as f32);
            }
            if w.jitter != 0.0 {
                for k in 0..3 {
                    let q = b.corners[t * 3 + k].to_array().map(f64::from);
                    let d = [0, 1, 2]
                        .map(|i| ((hash_at(&q, w.seed + 2 + i as i64) - 0.5) * 2.0 * w.jitter) as f32);
                    b.corners[t * 3 + k] += Vec3::from_array(d);
                }
            }
        }
        marks[t] = found;
        for k in 0..3 {
            b.colors[t * 3 + k] = c;
        }
    }
    (marks, painted)
}

/// The mesh a builder made, painted as `coats` say, sized `s` times its own.
fn finish(
    mut b: Build,
    bones: &[Bone],
    s: f64,
    painter: &Painter,
    wear: Option<Wear>,
    coats: &[Option<Coat>],
) -> BodyMesh {
    let (marks, painted) = put_on(&mut b, painter, coats, wear.as_ref());
    // Marks go to the shader per corner, sized as the body is grown.
    let patterns: Vec<[[u32; 4]; 2]> = if marks.iter().any(|m| !m.is_empty()) {
        (0..b.corners.len())
            .map(|i| {
                let face = &marks[i / 3];
                [0, 1].map(|k| face.get(k).map_or([0; 4], |m| m.packed(s)))
            })
            .collect()
    } else {
        Vec::new()
    };
    // A flesh's wear on every face but the eyes, and the teeth and claws kept in their colors.
    // Reached by the area it's painted from, as `put_on` wears it, or else its part's.
    let wears: Vec<u16> = b
        .parts
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let name = AREAS[p as usize];
            let painted_as = painted.get(i / 3).and_then(|p| p.as_ref()).map_or(name, |p| p.0);
            let kept = matches!(name, "keep" | "eyes" | "pupils");
            let only = wear
                .as_ref()
                .and_then(|w| w.only.as_ref())
                .is_none_or(|o| o.iter().any(|a| a == painted_as));
            u16::from(wear.is_some() && !kept && only)
        })
        .collect();
    let wear_list: Vec<Wear> = wear.into_iter().collect();
    let n = b.corners.len();
    // Each face's paint: its coat's area at its tone, or the color it was built in.
    let mut paint_list: Vec<Paint> = Vec::new();
    let mut paint_notes: Vec<Value> = Vec::new();
    let mut paints = Vec::with_capacity(n);
    for (i, c) in b.colors.iter().enumerate() {
        let (paint, note) = match painted.get(i / 3).cloned().flatten() {
            Some((area, tone, note)) => (Paint::Area(area.to_string(), tone), note),
            None => (Paint::Rgb(c.map(f64::from)), Value::Null),
        };
        let k = (0..paint_list.len())
            .find(|&k| paint_list[k] == paint && paint_notes[k] == note)
            .unwrap_or_else(|| {
                paint_list.push(paint.clone());
                paint_notes.push(note);
                paint_list.len() - 1
            });
        paints.push(k as u16);
    }
    BodyMesh {
        bones: bones
            .iter()
            .map(|b| Bone {
                at: b.at.map(|v| v * s),
                ..b.clone()
            })
            .collect(),
        positions: b
            .corners
            .iter()
            .flat_map(|p| (*p * s as f32).to_array())
            .collect(),
        colors: b.colors.iter().flatten().copied().collect(),
        skin_index: b.skins.iter().flat_map(|k| k.0).collect(),
        skin_weight: b.skins.iter().flat_map(|k| k.1).collect(),
        mail: vec![0.0; n],
        patterns,
        pattern_at: Vec::new(),
        scale: s,
        glow: false,
        glows: Vec::new(),
        flows: Vec::new(),
        tinted: Vec::new(),
        parts: vec![0; n],
        part_names: vec!["body".into()],
        paints,
        paint_notes: if paint_notes.iter().all(Value::is_null) {
            Vec::new()
        } else {
            paint_notes
        },
        paint_list,
        wears,
        wear_list,
        frame_painting: painter.frame.clone(),
    }
}
