//! Dragons, a port of the old client's `character/dragon.js`: a long neck and tail, horns, and
//! wings on the back, each wing an arm (shoulder, elbow, wrist) with three long fingers and skin
//! between them and back to the flank. A dragon stands on four legs; a wyvern stands on two, its
//! body tipped up, with a sting on its tail. A `mouth` bone sits at the tip of the snout, for
//! breath and other effects to come out of.
//!
//! A look gives its height (to the top of the skull), build (thicker or thinner), limbs (its
//! legs' and wings' thickness), head (its head's size) and its coloration. Shapes are in the
//! species' own feet, scaled to the look's height. Each faces +z, its feet on y = 0, its left
//! toward +x. Wings rest spread; clips fold them.

use std::f64::consts::PI;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::{V3, add, mul, sub};
use super::super::mesh::{Bones, bone};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["scales", "belly", "horns", "eyes", "dark", "teeth"],
)];

const TAIL: [&str; 6] = ["tail_01", "tail_02", "tail_03", "tail_04", "tail_05", "tail_06"];

/// A look's species: its body's shape, or a dragon's.
fn dragon_of(look: &Look, bodies: &Bodies) -> Option<Shape> {
    shape_of(bodies, &look.body, &["dragon"], "dragon")
}

/// Turns a point about the hips, the front up by the species' tilt.
fn tipper(sp: &Shape) -> impl Fn(V3) -> V3 + use<> {
    let pivot = [0.0, sp.n("H", f64::NAN), -sp.n("L", f64::NAN) / 2.0];
    let tilt = sp.n("tilt", f64::NAN);
    let (c, s) = (tilt.cos(), tilt.sin());
    move |p: V3| {
        let (dy, dz) = (p[1] - pivot[1], p[2] - pivot[2]);
        [p[0], pivot[1] + dy * c + dz * s, pivot[2] + dz * c - dy * s]
    }
}

/// A direction tipped as the body is: where `p` goes less where the origin goes.
fn tipped_dir(tip: &impl Fn(V3) -> V3, p: V3) -> V3 {
    sub(tip(p), tip([0.0; 3]))
}

/// Whether a species stands on four legs.
fn four(sp: &Shape) -> bool {
    sp.num("legs") == Some(4.0)
}

/// The skeleton for a species, in its own feet. Everything but the legs is tipped by the tilt.
fn joints(sp: &Shape) -> Vec<Joint> {
    let (h, l, w) = (sp.n("H", f64::NAN), sp.n("L", f64::NAN), sp.n("w", f64::NAN));
    let (neck, size) = (sp.n("neck", f64::NAN), sp.n("head", f64::NAN));
    let (hz, cz) = (-l / 2.0, l / 2.0);
    let s3 = [0.0, h + 0.15, cz];
    let n1 = add(s3, mul([0.0, 0.75, 0.6], neck));
    let n2 = add(n1, mul([0.0, 0.95, 0.65], neck));
    let n3 = add(n2, mul([0.0, 0.75, 0.6], neck));
    let head = add(n3, mul([0.0, 0.45, 0.6], size));
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, h, hz]),
        joint("spine_01", Some("pelvis"), [0.0, h + 0.25, hz + 0.33 * l]),
        joint("spine_02", Some("spine_01"), [0.0, h + 0.3, hz + 0.66 * l]),
        joint("spine_03", Some("spine_02"), s3),
        joint("neck_01", Some("spine_03"), n1),
        joint("neck_02", Some("neck_01"), n2),
        joint("neck_03", Some("neck_02"), n3),
        joint("head", Some("neck_03"), head),
        joint("jaw", Some("head"), add(head, mul([0.0, -0.3, 0.2], size))),
        joint("mouth", Some("head"), add(head, mul([0.0, -0.28, 1.75], size))),
    ];
    let mut at = [0.0, h + 0.05, hz - 0.45];
    let steps = [
        [-0.25, -1.3],
        [-0.3, -1.35],
        [-0.25, -1.35],
        [-0.15, -1.25],
        [-0.05, -1.15],
        [0.0, -1.05],
    ];
    for (i, [dy, dz]) in steps.iter().enumerate() {
        let parent = if i > 0 { TAIL[i - 1] } else { "pelvis" };
        out.push(joint(TAIL[i], Some(parent), at));
        at = add(at, mul([0.0, *dy, *dz], sp.n("tail", f64::NAN)));
    }
    out.push(joint("tail_end", Some("tail_06"), at));
    // The wing: shoulder on the back behind the front legs, the elbow up and out, the wrist out
    // and a little forward.
    let k = sp.n("span", 0.0);
    let shoulder = [0.55, h + 0.55, cz - 0.45];
    let elbow = add(shoulder, mul([2.3, 1.2, -0.9], k));
    out.push(joint("wing_01_l", Some("spine_03"), shoulder));
    out.push(joint("wing_02_l", Some("wing_01_l"), elbow));
    out.push(joint(
        "wing_03_l",
        Some("wing_02_l"),
        add(elbow, mul([2.4, -0.5, 1.1], k)),
    ));
    let tip = tipper(sp);
    let mut tipped: Vec<Joint> = out
        .into_iter()
        .map(|(name, parent, p)| {
            let p = if name == "root" { p } else { tip(p) };
            (name, parent, p)
        })
        .collect();
    // Legs stand under the tipped body: under the shoulders, and under the hips.
    let hip = tip([w, h - 0.3, hz]);
    let hind = 0.5 * (hip[1] - 0.12);
    tipped.push(joint("thigh_l", Some("pelvis"), hip));
    tipped.push(joint(
        "calf_l",
        Some("thigh_l"),
        [w + 0.1, hip[1] - hind * 0.85, hz + 0.8],
    ));
    tipped.push(joint("foot_l", Some("calf_l"), [w + 0.1, 0.5, hz - 0.15]));
    tipped.push(joint("ball_l", Some("foot_l"), [w + 0.1, 0.12, hz + 0.45]));
    if four(sp) {
        tipped.push(joint("upperarm_l", Some("spine_03"), [w, h - 0.5, cz - 0.1]));
        tipped.push(joint(
            "lowerarm_l",
            Some("upperarm_l"),
            [w + 0.1, 0.52 * h, cz + 0.3],
        ));
        tipped.push(joint("hand_l", Some("lowerarm_l"), [w + 0.1, 0.3, cz + 0.05]));
    }
    tipped
}

/// The wing's finger tips, as offsets from the wrist, before the tilt.
const FINGERS: [V3; 3] = [[3.1, -0.4, -1.4], [1.6, -0.7, -3.1], [-0.4, -0.8, -3.4]];

fn tall_of(sp: &Shape) -> f64 {
    let bones = mirrored(&joints(sp), 1.0);
    let head = bones.iter().find(|b| b.name == "head").expect("a head").at;
    head[1] + 0.45 * sp.n("head", f64::NAN)
}

/// The mesh of a look, and the scale its clips move the pelvis by.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = dragon_of(look, bodies)?;
    let s = look.height / tall_of(&sp);
    let canonical = mirrored(&joints(&sp), 1.0);
    let tip = tipper(&sp);
    let build = 0.85 + 0.3 * look.build;
    let limb = 0.85 + 0.3 * look.limbs;
    let big = sp.n("head", f64::NAN) * (0.8 + 0.4 * look.head);
    let (h, l, span) = (sp.n("H", f64::NAN), sp.n("L", f64::NAN), sp.n("span", 0.0));
    let hz = -l / 2.0;

    // The trunk, rump to chest: each ring's place along the body, how far it drops, its half
    // width and depth, and its bones.
    let two =
        |a: &str, wa: f64, b: &str, wb: f64| -> Bones { vec![(a.to_string(), wa), (b.to_string(), wb)] };
    let trunk_rows: [(f64, f64, f64, f64, Bones); 7] = [
        (-0.14, 0.05, 0.42, 0.45, bone("pelvis")),
        (0.0, 0.0, 0.8, 0.85, bone("pelvis")),
        (0.3, -0.05, 0.95, 1.0, two("pelvis", 0.4, "spine_01", 0.6)),
        (0.55, -0.1, 1.0, 1.08, two("spine_01", 0.5, "spine_02", 0.5)),
        (0.8, -0.1, 1.0, 1.12, two("spine_02", 0.5, "spine_03", 0.5)),
        (1.0, -0.05, 0.9, 1.0, bone("spine_03")),
        (1.12, 0.15, 0.6, 0.62, two("spine_03", 0.5, "neck_01", 0.5)),
    ];
    let g = |p: V3| glam::Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
    let shares = |bones: &Bones| -> [(String, f32); 2] {
        let first = bones
            .first()
            .map_or((String::new(), 1.0), |(n, w)| (n.clone(), *w as f32));
        let second = bones
            .get(1)
            .map_or((first.0.clone(), 0.0), |(n, w)| (n.clone(), *w as f32));
        [first, second]
    };
    let shape = crate::frames::beast::dragon::DragonShape {
        trunk: trunk_rows
            .iter()
            .map(|(t, dy, rx, rz, bones)| {
                (
                    g(tip([0.0, h + 0.5 - rz * build + dy, hz + t * l])),
                    *rx as f32,
                    *rz as f32,
                    shares(bones),
                )
            })
            .collect(),
        face: g(tipped_dir(&tip, [0.0, -0.22, 1.0])),
        lifted: g(tipped_dir(&tip, [0.0, 1.0, 0.0])),
        fingers: FINGERS.map(|f| g(mul(tipped_dir(&tip, f), span))),
        flank: g(tip([0.85, h + 0.1, hz - 0.05 * l])),
        four: four(&sp),
        wings: span > 0.0,
        horns: sp.text("horns").unwrap_or("").to_string(),
        tip: sp.text("tip").unwrap_or("").to_string(),
        neck: sp.n("neck", 1.0) as f32,
        neck_girth: sp.n("neckGirth", 1.0) as f32,
        build: build as f32,
        limb: limb as f32,
        big: big as f32,
        s,
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, look.height / s);
    let whole = crate::frames::beast::dragon::mesh(&shape, &painter, &canonical);
    Some(heads(&sp, whole))
}

/// The bones of a hydra's neck and head the copies of it are grafted from.
const NECK: [&str; 5] = ["neck_01", "neck_02", "neck_03", "head", "jaw"];

/// A hydra's extra necks, each a copy of the first and its head, fanned out about the chest:
/// `neck<i>_01` to `_03`, `head<i>` and `jaw<i>` from 2 up. A body with one head is left as it is.
fn heads(sp: &Shape, mesh: BodyMesh) -> BodyMesh {
    let base = mesh
        .bones
        .iter()
        .find(|b| b.name == "spine_03")
        .map_or([0.0; 3], |b| b.at);
    let source = mesh.clone();
    super::quadruped::fan(sp.n("heads", 1.0))
        .into_iter()
        .enumerate()
        .fold(mesh, |out, (i, angle)| {
            let n = i + 2;
            let map = vec![
                ("spine_03", "spine_03".to_string()),
                ("neck_01", format!("neck{n}_01")),
                ("neck_02", format!("neck{n}_02")),
                ("neck_03", format!("neck{n}_03")),
                ("head", format!("head{n}")),
                ("jaw", format!("jaw{n}")),
            ];
            // Leaned out to the side about the chest, and turned a little out too.
            let (lc, ls) = ((angle * 0.85).cos(), (angle * 0.85).sin());
            let (tc, ts) = ((angle * 0.45).cos(), (angle * 0.45).sin());
            let turn = |p: V3| {
                let [x, y, z] = [p[0] - base[0], p[1] - base[1], p[2] - base[2]];
                let (x, y) = (x * lc - y * ls, x * ls + y * lc);
                let (x, z) = (x * tc - z * ts, x * ts + z * tc);
                [base[0] + x, base[1] + y, base[2] + z]
            };
            super::quadruped::graft(out, &source, &map, &NECK, false, &turn)
        })
}

/// The wings: folded along the body by `fold` (0 spread, 1 folded), raised by `lift` (radians, up
/// positive), each part lagging the one before by `lag` of a flap.
fn wings(q: &mut Pose, fold: f64, lift: f64, lag: f64) {
    // Folded in a Z: the upper arm back and lifted, the forearm forward so the wrist sits up by
    // the shoulder, the hand back again so the fingers trail along the body.
    q.both("wing_01", [0.0, 1.4 * fold, 0.4 * fold + lift]);
    q.both("wing_02", [0.0, -2.2 * fold, 0.4 * fold + lift * lag]);
    q.both("wing_03", [0.0, 2.4 * fold, lift * lag * 0.6]);
}

/// The legs' turns for a gait at phase `u`: each swings `swing` radians at its own phase, folding
/// as it comes forward by `lift`.
fn gait(q: &mut Pose, u: f64, swing: f64, lift: f64, phases: &[(&str, f64)]) {
    for (leg, at) in phases {
        let a = TAU * (u + at);
        let angle = swing * a.sin();
        let fold = lift * (-a.cos()).max(0.0);
        let side = if leg.ends_with('l') { "l" } else { "r" };
        if leg.starts_with("front") {
            q.turn(&format!("upperarm_{side}"), [angle, 0.0, 0.0])
                .turn(&format!("lowerarm_{side}"), [fold, 0.0, 0.0])
                .turn(&format!("hand_{side}"), [fold * 0.5, 0.0, 0.0]);
        } else {
            q.turn(&format!("thigh_{side}"), [angle - fold * 0.3, 0.0, 0.0])
                .turn(&format!("calf_{side}"), [fold * 0.8, 0.0, 0.0])
                .turn(&format!("foot_{side}"), [-fold * 0.8, 0.0, 0.0]);
        }
    }
}

fn tail_sway(q: &mut Pose, u: f64, amount: f64, lift: f64) {
    for (i, n) in TAIL.iter().enumerate() {
        q.turn(n, [lift, amount * (TAU * u - 0.7 * i as f64).sin(), 0.0]);
    }
}

fn neck_bend(q: &mut Pose, x: f64, y: f64) {
    q.turn("neck_01", [x * 0.4, y * 0.3, 0.0])
        .turn("neck_02", [x * 0.35, y * 0.35, 0.0])
        .turn("neck_03", [x * 0.25, y * 0.35, 0.0]);
}

const FOUR_WALK: [(&str, f64); 4] = [
    ("back_l", 0.0),
    ("front_l", 0.25),
    ("back_r", 0.5),
    ("front_r", 0.75),
];
const TWO_WALK: [(&str, f64); 2] = [("back_l", 0.0), ("back_r", 0.5)];
const GALLOP: [(&str, f64); 4] = [
    ("back_l", 0.0),
    ("back_r", 0.08),
    ("front_l", 0.5),
    ("front_r", 0.58),
];

/// How long each clip lasts, its pose at each moment, and its speed along the ground in the
/// species' own feet a second; a breath also says when the breath comes out, in seconds.
fn dragon_poses(sp: &Shape) -> Vec<Posed> {
    let h = sp.n("H", f64::NAN);
    let tilt = sp.n("tilt", f64::NAN);
    let k = h / 4.0;
    let four = four(sp);
    let walk_legs = move |q: &mut Pose, u: f64, swing: f64, lift: f64| {
        gait(q, u, swing, lift, if four { &FOUR_WALK } else { &TWO_WALK });
    };
    let mut clips = vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| {
            let u = t / 4.0;
            let mut q = Pose::default();
            wings(&mut q, 1.0, 0.05 * (TAU * u).sin(), 0.0);
            neck_bend(&mut q, 0.05 * (TAU * u).sin(), 0.15 * (TAU * u * 0.5).sin());
            q.turn("spine_02", [0.02 * (TAU * u * 2.0).sin(), 0.0, 0.0]);
            tail_sway(&mut q, u, 0.08, 0.0);
            q.lift([0.0, 0.02 * k * (TAU * u * 2.0).sin(), 0.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.6, 4.0 * k, move |t| {
            let u = t / 1.6;
            let mut q = Pose::default();
            walk_legs(&mut q, u, 0.3, 0.6);
            wings(&mut q, 1.0, 0.0, 0.0);
            neck_bend(&mut q, 0.05 * (TAU * u * 2.0).sin(), 0.08 * (TAU * u).sin());
            q.turn("pelvis", [0.0, 0.0, 0.04 * (TAU * u).sin()]);
            tail_sway(&mut q, u, 0.15, 0.0);
            q.lift([0.0, -0.04 * k * (TAU * u * 2.0).cos(), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.8, 14.0 * k, move |t| {
            let u = t / 0.8;
            let flex = (TAU * u).sin();
            let mut q = Pose::default();
            if four {
                gait(&mut q, u, 0.55, 0.9, &GALLOP);
            } else {
                walk_legs(&mut q, u, 0.6, 1.0);
            }
            wings(&mut q, 0.55, 0.15 + 0.1 * flex, 0.5);
            q.turn("spine_01", [-0.08 * flex, 0.0, 0.0]);
            neck_bend(&mut q, 0.25 + 0.05 * flex, 0.0);
            tail_sway(&mut q, u, 0.08, -0.05);
            q.lift([0.0, 0.12 * k * (TAU * u - 1.0).sin(), 0.0]);
            q
        }),
        // A snap: the neck drawn back, then thrown forward and down, the jaw shutting at the end.
        Posed::new("Bite", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let back = hump(u, 0.0, 0.25, 0.3, 0.4);
            let strike = hump(u, 0.3, 0.45, 0.55, 0.95);
            let open = hump(u, 0.15, 0.3, 0.42, 0.5);
            let mut q = Pose::default();
            wings(&mut q, 1.0, 0.2 * back, 0.0);
            neck_bend(&mut q, -0.5 * back + 0.75 * strike, 0.0);
            q.turn("head", [-0.2 * strike, 0.0, 0.0])
                .turn("jaw", [0.8 * open, 0.0, 0.0]);
            walk_legs(&mut q, 0.0, 0.0, 0.0);
            tail_sway(&mut q, u, 0.1, 0.0);
            q.lift([0.0, -0.1 * strike * k, 0.5 * strike * k]);
            q
        }),
        // A sweep: the body turns, the tail swinging round from one side across to the other.
        Posed::new("Tail_Sweep", 1.5, 0.0, move |t| {
            let u = t / 1.5;
            let wind = hump(u, 0.0, 0.25, 0.3, 0.45);
            let swing = hump(u, 0.3, 0.55, 0.65, 1.0);
            let amount = 0.5 * wind - 0.75 * swing;
            let mut q = Pose::default();
            q.turn("pelvis", [0.0, -0.35 * amount, 0.0]);
            neck_bend(&mut q, 0.1, 0.5 * amount);
            wings(&mut q, 0.8, 0.2 * swing, 0.0);
            for (i, n) in TAIL.iter().enumerate() {
                q.turn(n, [0.05 * swing, amount * (0.6 + 0.12 * i as f64), 0.0]);
            }
            q.lift([0.0, -0.05 * swing * k, 0.0]);
            q
        }),
        // A roar: up off the front, wings spread and raised, head thrown back, jaw wide.
        Posed::new("Roar", 2.4, 0.0, move |t| {
            let u = t / 2.4;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let open = hump(u, 0.15, 0.25, 0.7, 0.8);
            let shake = 0.05 * (TAU * u * 9.0).sin() * open;
            let mut q = Pose::default();
            wings(&mut q, 1.0 - up, 0.35 * up, 0.0);
            q.turn("spine_02", [-0.15 * up, 0.0, 0.0])
                .turn("spine_03", [-0.12 * up, 0.0, 0.0]);
            neck_bend(&mut q, -0.55 * up, shake * 3.0);
            q.turn("head", [-0.2 * up, 0.0, 0.0])
                .turn("jaw", [0.6 * open, 0.0, 0.0]);
            if four {
                q.both("upperarm", [-0.4 * up, 0.0, 0.0]);
            }
            q.both("thigh", [-0.1 * up, 0.0, 0.0]);
            tail_sway(&mut q, u, 0.12 * up, 0.0);
            q.lift([0.0, 0.05 * up * k, 0.0]);
            q
        }),
        Posed::new("Hit", 0.55, 0.0, move |t| {
            let q0 = hump(t / 0.55, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            wings(&mut q, 1.0, 0.3 * q0, 0.0);
            neck_bend(&mut q, -0.35 * q0, 0.4 * q0);
            q.turn("spine_02", [0.0, 0.12 * q0, 0.06 * q0])
                .turn("jaw", [0.4 * q0, 0.0, 0.0]);
            tail_sway(&mut q, 0.0, 0.0, 0.0);
            q.lift([0.0, 0.0, -0.25 * q0 * k]);
            q
        }),
        // Down onto the belly, then over onto its side, the wings and neck going limp.
        Posed::new("Death", 2.2, 0.0, move |t| {
            let u = t / 2.2;
            let buckle = ease(u / 0.4);
            let roll = ease((u - 0.3) / 0.5);
            let mut q = Pose::default();
            if four {
                q.both("upperarm", [-0.5 * buckle, 0.0, 0.0]);
                q.both("lowerarm", [1.0 * buckle, 0.0, 0.0]);
            }
            q.both("thigh", [-0.5 * buckle, 0.0, 0.0]);
            q.both("calf", [1.1 * buckle, 0.0, 0.0]);
            q.both("foot", [-0.6 * buckle, 0.0, 0.0]);
            q.turn("pelvis", [tilt * buckle, 0.0, 0.9 * roll]);
            wings(&mut q, 1.0 - 0.4 * roll, -0.3 * roll, 0.0);
            neck_bend(&mut q, 0.5 * buckle, -0.6 * roll);
            q.turn("jaw", [0.4 * roll, 0.0, 0.0]);
            tail_sway(&mut q, 0.25, 0.3 * roll, 0.0);
            q.lift([0.0, -0.48 * h * buckle - 0.08 * h * roll, 0.0]);
            q
        }),
        // Flying: up off the ground, legs tucked, the wings beating, the tail out straight behind.
        Posed::new("Fly_Loop", 1.2, 20.0 * k, move |t| {
            let u = t / 1.2;
            let beat = (TAU * u).sin();
            let mut q = Pose::default();
            if four {
                q.both("upperarm", [-0.9, 0.0, 0.0]);
                q.both("lowerarm", [1.6, 0.0, 0.0]);
            }
            q.both("thigh", [0.9, 0.0, 0.0]);
            q.both("calf", [0.6, 0.0, 0.0]);
            q.both("foot", [0.4, 0.0, 0.0]);
            q.turn("pelvis", [tilt, 0.0, 0.0]);
            wings(&mut q, 0.0, 0.65 * beat, 0.6);
            neck_bend(&mut q, 0.35 - 0.05 * beat, 0.0);
            tail_sway(&mut q, u, 0.06, 0.1);
            q.lift([0.0, (0.9 + 0.12 * -beat) * h, 0.0]);
            q
        }),
    ];
    if sp.truthy("breath") {
        // Drawing breath (the head back and up, the chest lifting, wings half open), then fire:
        // the neck thrust forward and low, the jaw wide, the head sweeping across, then closing.
        let mut breath = Posed::new("Breath", 3.2, 0.0, move |t| {
            let u = t / 3.2;
            let draw = hump(u, 0.0, 0.2, 0.25, 0.32);
            let blow = hump(u, 0.25, 0.32, 0.82, 0.92);
            let open = hump(u, 0.26, 0.31, 0.83, 0.9);
            let sweep = (TAU * ((u - 0.3) / 0.55) * 0.5 - PI / 2.0).sin() * blow;
            let mut q = Pose::default();
            wings(&mut q, 1.0 - 0.5 * draw - 0.3 * blow, 0.35 * draw, 0.0);
            q.turn("spine_02", [-0.12 * draw + 0.05 * blow, 0.0, 0.0])
                .turn("spine_03", [-0.12 * draw, 0.0, 0.0]);
            neck_bend(&mut q, -0.6 * draw + 0.45 * blow, 0.7 * sweep);
            q.turn("head", [0.25 * draw - 0.15 * blow, 0.2 * sweep, 0.0])
                .turn("jaw", [0.55 * open, 0.0, 0.0]);
            if four {
                q.both("upperarm", [-0.15 * draw, 0.0, 0.0]);
            }
            tail_sway(&mut q, u, 0.1, 0.0);
            q.lift([0.0, 0.05 * draw * k, -0.15 * blow * k]);
            q
        });
        breath.breath = Some([0.32 * 3.2, 0.85 * 3.2]);
        clips.push(breath);
    } else {
        // A wyvern stabs with its tail, up over its back and down ahead of it.
        clips.push(Posed::new("Sting", 1.3, 0.0, move |t| {
            let u = t / 1.3;
            let raise = hump(u, 0.0, 0.35, 0.45, 0.6);
            let stab = hump(u, 0.4, 0.55, 0.65, 1.0);
            let mut q = Pose::default();
            for (i, n) in TAIL.iter().enumerate() {
                q.turn(
                    n,
                    [
                        -(0.35 * raise + 0.5 * stab) * if i < 2 { 0.5 } else { 1.0 },
                        0.0,
                        0.0,
                    ],
                );
            }
            wings(&mut q, 0.7, 0.3 * raise, 0.0);
            neck_bend(&mut q, 0.2 * stab - 0.2 * raise, 0.0);
            q.turn("spine_01", [0.1 * stab, 0.0, 0.0])
                .lift([0.0, -0.05 * stab * k, 0.2 * stab * k]);
            q
        }));
    }
    clips
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let Some(sp) = dragon_of(look, bodies) else {
        return Vec::new();
    };
    let heads = (sp.n("heads", 1.0) as usize).max(1);
    dragon_poses(&sp)
        .into_iter()
        .map(|clip| if heads > 1 { with_heads(clip, heads) } else { clip })
        .collect()
}

/// A hydra's other necks on top of a clip: each bends as the first does, a beat behind the one
/// before it, and sways on its own, out of step with the rest. A looping clip's beat comes round
/// from its end.
fn with_heads(clip: Posed, heads: usize) -> Posed {
    let Posed {
        name,
        duration,
        pose,
        speed,
        breath,
    } = clip;
    let looped = name.ends_with("_Loop");
    // Sways that come round a whole number of times in the clip, about every 2.5 s.
    let sways = (duration / 2.5).round().max(1.0);
    let mut posed = Posed::new(&name, duration, speed, move |t| {
        let mut q = pose(t);
        let zero = [0.0; 3];
        for n in 2..=heads {
            let back = t - 0.08 * (n - 1) as f64;
            let lag = pose(if looped {
                back.rem_euclid(duration)
            } else {
                back.max(0.0)
            });
            let at = TAU * sways * t / duration + 2.4 * n as f64;
            let sway = [0.06 * (at + 1.0).cos(), 0.12 * at.sin(), 0.0];
            for (i, bone) in NECK.iter().enumerate() {
                let mut v = lag.get(bone).unwrap_or(zero);
                if i < 3 {
                    v = [v[0] + sway[0], v[1] + sway[1], v[2]];
                }
                let name = if i < 3 {
                    format!("neck{n}_0{}", i + 1)
                } else {
                    format!("{bone}{n}")
                };
                q.turn(&name, v);
            }
        }
        q
    });
    posed.breath = breath;
    posed
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = dragon_of(look, bodies) else {
        return Vec::new();
    };
    let breath = sp.truthy("breath");
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", Some("Fly_Loop")),
        ("attack", Some("Bite")),
        ("bigAttack", Some(if breath { "Tail_Sweep" } else { "Sting" })),
        ("cast", None),
        ("shoot", None),
        ("breath", breath.then_some("Breath")),
        ("battleCry", Some("Roar")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_dragons_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["dragon"]);
}
