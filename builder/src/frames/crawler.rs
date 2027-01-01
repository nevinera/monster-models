//! Crawlers, a port of the old client's `character/crawler.js`: a body low between many jointed
//! legs. A spider has eight long legs round a round body, fangs, a cluster of eyes and a great
//! abdomen behind; a scorpion has eight short legs, two pincers ahead and a tail curled up over
//! its back with a sting at the end; a beetle has six legs, a horn, jaws, and a hard shell over its
//! back that opens in halves. A crab has two great pincers before a wide flat shell, its eyes on
//! stalks; an ant (and a hivari, its great spined kin) a head, a narrow waist and a swollen
//! abdomen, with jaws and feelers; a wasp an ant's body with wings, hovering with its legs
//! hanging, a sting at its tail. A moth hovers too, on four great wings beating slowly, its
//! thorax furred, its abdomen soft and its feelers feathered.
//!
//! A look gives its height (to the top of its knees or tail), build (thicker or thinner), limbs
//! (its legs' thickness) and its coloration. Shapes are in the species' own feet, scaled so the
//! top of it is the look's height. Each faces +z, its feet on y = 0, its left toward +x.
//!
//! A shape gives `y`, the body's height; `legs`, each leg's angle out from the side (degrees,
//! forward positive) and its hip's place along the body; `hipOut` and `reach`; `rise`, how far the
//! knees lift above the hips; `thick`; `kind`, the body plan; `hover`, off the ground, legs
//! hanging; and `spines`, a hivari's.

use std::f64::consts::PI;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::{V3, add, lerp, mul};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["carapace", "markings", "claws", "eyes", "dark", "wings"],
)];

/// A moth's areas: a crawler's, with its fur and its hindwings.
const MOTH_AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &[
        "carapace", "markings", "claws", "eyes", "dark", "wings", "ruff", "hindwing",
    ],
)];

const RAD: f64 = PI / 180.0;
const SCORPION_TAIL: [&str; 5] = ["tail_01", "tail_02", "tail_03", "tail_04", "tail_05"];

/// A crawler's shape, read once.
#[derive(Clone)]
struct Sp {
    kind: String,
    y: f64,
    legs: Vec<[f64; 2]>,
    hip_out: f64,
    reach: f64,
    rise: f64,
    thick: f64,
    hover: bool,
    spines: bool,
    /// SPIKE: a spider's profile: front body, abdomen and its length, front eyes, feelers.
    profile: [f64; 4],
    palps: bool,
}

impl Sp {
    fn of(shape: &Shape) -> Self {
        let legs = shape
            .get("legs")
            .and_then(|v| v.as_array())
            .map(|legs| {
                legs.iter()
                    .map(|leg| [0, 1].map(|k| leg.get(k).and_then(|v| v.as_f64()).unwrap_or(f64::NAN)))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            kind: shape.text("kind").unwrap_or("").to_string(),
            y: shape.n("y", f64::NAN),
            legs,
            hip_out: shape.n("hipOut", f64::NAN),
            reach: shape.n("reach", f64::NAN),
            rise: shape.n("rise", f64::NAN),
            thick: shape.n("thick", f64::NAN),
            hover: shape.truthy("hover"),
            spines: shape.truthy("spines"),
            profile: [
                shape.n("front", 1.0),
                shape.n("abdomen", 1.0),
                shape.n("long", 1.0),
                shape.n("eyes", 1.0),
            ],
            palps: shape.truthy("palps"),
        }
    }

    fn is(&self, kind: &str) -> bool {
        self.kind == kind
    }
}

fn crawler_of(look: &Look, bodies: &Bodies) -> Option<Sp> {
    shape_of(bodies, &look.body, &["crawler"], "spider").map(|s| Sp::of(&s))
}

/// Each leg's joints: hip, knee (up and out), ankle and foot (on the ground).
struct Leg {
    hip: V3,
    knee: V3,
    ankle: V3,
    foot: V3,
}

fn leg_joints(sp: &Sp, [angle, z]: [f64; 2]) -> Leg {
    let d = [(angle * RAD).cos(), 0.0, (angle * RAD).sin()];
    let hip = [sp.hip_out * d[0], sp.y - 0.1, z + 0.3 * sp.hip_out * d[2]];
    let knee = add(add(hip, mul(d, 0.38 * sp.reach)), [0.0, sp.rise, 0.0]);
    let mut foot = add(hip, mul(d, sp.reach));
    // A hovering crawler's legs hang below it, bent back a little.
    foot[1] = if sp.hover { hip[1] - 0.9 * sp.reach } else { 0.0 };
    if sp.hover {
        foot[2] -= 0.3 * sp.reach;
    }
    let ankle = add(lerp(knee, foot, 0.6), mul(d, 0.1 * sp.reach));
    Leg {
        hip,
        knee,
        ankle,
        foot,
    }
}

fn joints(sp: &Sp) -> Vec<Joint> {
    let y = sp.y;
    let head_z = if sp.is("scorpion") {
        1.0
    } else if sp.is("ant") || sp.is("moth") {
        0.7
    } else {
        0.8
    };
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, y, 0.0]),
        joint("head", Some("pelvis"), [0.0, y, head_z]),
        joint(
            "abdomen",
            Some("pelvis"),
            [0.0, y, if sp.is("ant") { -0.5 } else { -0.4 }],
        ),
    ];
    for (i, leg) in sp.legs.iter().enumerate() {
        let Leg { hip, knee, ankle, .. } = leg_joints(sp, *leg);
        let n = |k: usize| format!("leg_{}_0{k}_l", i + 1);
        out.push(joint(n(1), Some("pelvis"), hip));
        out.push(joint(n(2), Some(&n(1)), knee));
        out.push(joint(n(3), Some(&n(2)), ankle));
    }
    if sp.is("spider") {
        out.push(joint("fang_l", Some("head"), [0.14, y - 0.05, 1.05]));
    }
    if sp.is("beetle") {
        out.push(joint("jaw_l", Some("head"), [0.18, y - 0.1, 1.45]));
    }
    if sp.is("ant") {
        out.push(joint("jaw_l", Some("head"), [0.16, y - 0.05, 1.2]));
    }
    if sp.is("moth") {
        out.push(joint("wing_l", Some("pelvis"), [0.2, y + 0.28, 0.3]));
    } else if sp.hover {
        out.push(joint("wing_l", Some("pelvis"), [0.12, y + 0.3, 0.2]));
    }
    if sp.is("scorpion") || sp.is("crab") {
        out.push(joint("claw_01_l", Some("pelvis"), [0.35, y, 1.0]));
        out.push(joint("claw_02_l", Some("claw_01_l"), [1.0, y + 0.15, 1.5]));
        out.push(joint("claw_03_l", Some("claw_02_l"), [0.8, y + 0.15, 2.2]));
        out.push(joint("finger_l", Some("claw_03_l"), [0.95, y + 0.15, 2.75]));
    }
    if sp.is("scorpion") {
        let tail = [
            [0.0, y + 0.1, -1.8],
            [0.0, y + 0.75, -2.35],
            [0.0, y + 1.5, -2.5],
            [0.0, y + 2.15, -2.2],
            [0.0, y + 2.5, -1.6],
        ];
        for (i, p) in tail.iter().enumerate() {
            let parent = if i > 0 { SCORPION_TAIL[i - 1] } else { "abdomen" };
            out.push(joint(SCORPION_TAIL[i], Some(parent), *p));
        }
        out.push(joint("tail_end", Some("tail_05"), [0.0, y + 2.4, -1.05]));
    }
    if sp.is("beetle") {
        out.push(joint("shell_l", Some("abdomen"), [0.1, y + 0.55, -0.1]));
    }
    out
}

/// The mesh of a look.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = crawler_of(look, bodies)?;
    let canonical = mirrored(&joints(&sp), 1.0);
    let g = |p: V3| glam::Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
    let legs = sp
        .legs
        .iter()
        .map(|leg| {
            let Leg {
                hip,
                knee,
                ankle,
                foot,
            } = leg_joints(&sp, *leg);
            [g(hip), g(knee), g(ankle), g(foot)]
        })
        .collect();
    let shape = crate::frames::beast::crawler::CrawlerShape {
        kind: sp.kind.clone(),
        y: sp.y as f32,
        legs,
        limb: ((0.8 + 0.4 * look.limbs) * sp.thick) as f32,
        build: (0.8 + 0.4 * look.build) as f32,
        hover: sp.hover,
        spines: sp.spines,
        height: look.height as f32,
        profile: sp.profile.map(|v| v as f32),
        palps: sp.palps,
    };
    let groups = if sp.is("moth") {
        MOTH_AREA_GROUPS
    } else {
        AREA_GROUPS
    };
    let painter = Painter::for_frame(look, bodies, groups, 1.0);
    Some(crate::frames::beast::crawler::mesh(&shape, &painter, &canonical))
}

/// A leg's turn: swung forward by `swing`, its tip lifted by `lift`, on the leg pointing out at
/// `angle` degrees on its side.
fn leg_turn(angle: f64, side: &str, swing: f64, lift: f64) -> V3 {
    let (s, cos) = ((angle * RAD).sin(), (angle * RAD).cos());
    if side == "l" {
        [-s * lift, -swing, cos * lift]
    } else {
        [-s * lift, swing, -cos * lift]
    }
}

/// Every leg at once: `pose(i, side)` gives [swing, lift, knee] for leg i.
fn all_legs(q: &mut Pose, sp: &Sp, pose: impl Fn(usize, &str) -> V3) {
    for (i, [angle, _]) in sp.legs.iter().enumerate() {
        for side in ["l", "r"] {
            let [swing, lift, knee] = pose(i, side);
            q.turn(
                &format!("leg_{}_01_{side}", i + 1),
                leg_turn(*angle, side, swing, lift),
            );
            q.turn(
                &format!("leg_{}_02_{side}", i + 1),
                leg_turn(*angle, side, 0.0, knee),
            );
        }
    }
}

/// Walking: legs in two sets, each leg of a set stepping together, the sets taking turns.
fn gait(q: &mut Pose, sp: &Sp, u: f64, swing: f64, lift: f64) {
    all_legs(q, sp, |i, side| {
        let a = TAU * (u + 0.5 * ((i + if side == "l" { 0 } else { 1 }) % 2) as f64);
        [
            swing * a.sin(),
            lift * a.cos().max(0.0),
            -0.3 * lift * a.cos().max(0.0),
        ]
    });
}

/// The front legs raised and waving, the rest braced.
fn raised(q: &mut Pose, sp: &Sp, up: f64, wave: f64) {
    let many = sp.legs.len() > 3;
    all_legs(q, sp, |i, _| {
        if i == 0 {
            [0.3 * up, 0.9 * up + wave, -0.4 * up]
        } else if i == 1 && many {
            [0.1 * up, 0.35 * up, 0.0]
        } else {
            [0.0, -0.1 * up, 0.0]
        }
    });
}

/// The scorpion's tail lifted and swaying.
fn tail(q: &mut Pose, sp: &Sp, lift: f64, sway: f64) {
    if sp.is("scorpion") {
        for (i, n) in SCORPION_TAIL.iter().enumerate() {
            q.turn(n, [lift * if i > 0 { 1.0 } else { 0.4 }, sway, 0.0]);
        }
    }
}

/// Pincers reaching and opening.
fn claws(q: &mut Pose, sp: &Sp, open: f64, reach: f64) {
    if sp.is("scorpion") || sp.is("crab") {
        q.both("claw_01", [0.0, -0.3 * reach, 0.1 * reach]);
        q.both("claw_02", [0.0, 0.3 * reach, 0.0]);
        q.both("finger", [0.0, open, 0.0]);
    }
}

/// Fangs or jaws opening.
fn fangs(q: &mut Pose, sp: &Sp, k: f64) {
    if sp.is("spider") {
        q.both("fang", [k, 0.0, 0.0]);
    } else if sp.is("beetle") || sp.is("ant") {
        q.both("jaw", [0.0, k, 0.0]);
    }
}

/// A beetle's shell opening.
fn shell(q: &mut Pose, sp: &Sp, k: f64) {
    if sp.is("beetle") {
        q.both("shell", [-0.3 * k, -0.4 * k, 0.9 * k]);
    }
}

/// Puts a clip in, in place of one of the same name, or after the rest.
fn set(clips: &mut Vec<Posed>, clip: Posed) {
    match clips.iter_mut().find(|c| c.name == clip.name) {
        Some(c) => *c = clip,
        None => clips.push(clip),
    }
}

/// A clip whose pose is made from the shape.
fn posed(sp: &Sp, name: &str, duration: f64, speed: f64, pose: impl Fn(&Sp, f64) -> Pose + 'static) -> Posed {
    let sp = sp.clone();
    Posed::new(name, duration, speed, move |t| pose(&sp, t))
}

fn death(sp: &Sp, t: f64) -> Pose {
    let u = t / 2.2;
    let roll = ease(u / 0.5);
    let curl = ease((u - 0.3) / 0.6);
    let kick = hump(u, 0.1, 0.25, 0.45, 0.65) * (TAU * u * 5.0).sin();
    let mut q = Pose::default();
    all_legs(&mut q, sp, |i, _| {
        [
            0.2 * kick * if i % 2 == 1 { 1.0 } else { -1.0 },
            -0.6 * curl,
            -1.2 * curl,
        ]
    });
    q.turn("pelvis", [0.0, 0.0, PI * roll])
        .turn("abdomen", [-0.15 * curl, 0.0, 0.0]);
    tail(&mut q, sp, -0.3 * curl, 0.0);
    claws(&mut q, sp, 0.0, -0.5 * curl);
    shell(&mut q, sp, 0.0);
    q.lift([0.0, 0.25 * roll * sp.y - 0.8 * curl * sp.y, 0.0]);
    q
}

fn crawler_poses(sp: &Sp) -> Vec<Posed> {
    let stride = sp.reach;
    let mut clips = vec![
        posed(sp, "Idle_Loop", 3.0, 0.0, |sp, t| {
            let u = t / 3.0;
            let breathe = (TAU * u).sin();
            let mut q = Pose::default();
            all_legs(&mut q, sp, |i, side| {
                [
                    0.04 * (TAU * u + i as f64 + if side == "l" { 0.0 } else { 2.0 }).sin(),
                    0.0,
                    0.0,
                ]
            });
            q.turn("abdomen", [0.04 * breathe, 0.0, 0.0]);
            fangs(&mut q, sp, 0.1 * breathe.max(0.0));
            claws(&mut q, sp, 0.15 * (-breathe).max(0.0), 0.0);
            tail(&mut q, sp, 0.05 * breathe, 0.1 * (TAU * u * 0.5).sin());
            q.lift([0.0, 0.03 * breathe, 0.0]);
            q
        }),
        posed(sp, "Walk_Loop", 1.0, 1.2 * stride, |sp, t| {
            let mut q = Pose::default();
            gait(&mut q, sp, t, 0.22, 0.3);
            tail(&mut q, sp, 0.0, 0.08 * (TAU * t).sin());
            claws(&mut q, sp, 0.0, 0.2);
            q.lift([0.0, 0.03 * (TAU * t * 2.0).sin(), 0.0]);
            q
        }),
        posed(sp, "Run_Fwd_Loop", 0.5, 3.5 * stride, |sp, t| {
            let mut q = Pose::default();
            gait(&mut q, sp, t / 0.5, 0.32, 0.4);
            tail(&mut q, sp, 0.1, 0.1 * (TAU * t * 2.0).sin());
            claws(&mut q, sp, 0.0, 0.3);
            q.turn("abdomen", [0.06, 0.0, 0.0])
                .lift([0.0, 0.05 * (TAU * t * 4.0).sin(), 0.0]);
            q
        }),
        // Up on its front, then down and in at what's ahead.
        posed(sp, "Bite", 0.9, 0.0, |sp, t| {
            let u = t / 0.9;
            let rear = hump(u, 0.0, 0.3, 0.32, 0.45);
            let strike = hump(u, 0.32, 0.45, 0.6, 1.0);
            let open = hump(u, 0.1, 0.3, 0.42, 0.5);
            let mut q = Pose::default();
            raised(&mut q, sp, 0.4 * rear, 0.0);
            q.turn("pelvis", [-0.25 * rear + 0.15 * strike, 0.0, 0.0]);
            fangs(&mut q, sp, -0.5 * open + 0.4 * strike);
            claws(&mut q, sp, 0.6 * open, rear + strike);
            tail(&mut q, sp, 0.1 * rear, 0.0);
            q.lift([0.0, 0.1 * rear, 0.5 * strike]);
            q
        }),
        posed(sp, "Rear", 2.2, 0.0, |sp, t| {
            let u = t / 2.2;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let wave = 0.25 * (TAU * u * 3.0).sin() * up;
            let mut q = Pose::default();
            raised(&mut q, sp, up, wave);
            q.turn("pelvis", [-0.45 * up, 0.0, 0.0])
                .turn("abdomen", [0.2 * up, 0.0, 0.0]);
            fangs(&mut q, sp, -0.4 * up);
            claws(&mut q, sp, 0.5 * up + 0.2 * wave, 1.4 * up);
            tail(&mut q, sp, 0.1 * up, 0.15 * (TAU * u * 9.0).sin() * up);
            shell(&mut q, sp, up);
            q.lift([0.0, 0.25 * up, -0.2 * up]);
            q
        }),
        posed(sp, "Hit", 0.5, 0.0, |sp, t| {
            let q0 = hump(t / 0.5, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            all_legs(&mut q, sp, |_, _| [0.0, 0.2 * q0, 0.0]);
            q.turn("pelvis", [-0.2 * q0, 0.15 * q0, 0.0])
                .turn("abdomen", [0.15 * q0, 0.0, 0.0]);
            tail(&mut q, sp, -0.15 * q0, 0.0);
            q.lift([0.0, 0.05 * q0, -0.3 * q0]);
            q
        }),
        // Over onto its back, the legs curling in.
        posed(sp, "Death", 2.2, 0.0, death),
    ];
    if sp.is("spider") {
        // Down low, then a leap at what's ahead, the front legs up to seize it.
        set(
            &mut clips,
            posed(sp, "Pounce", 1.4, 0.0, |sp, t| {
                let u = t / 1.4;
                let crouch = hump(u, 0.0, 0.25, 0.3, 0.38) + hump(u, 0.7, 0.78, 0.82, 1.0) * 0.6;
                let air = hump(u, 0.3, 0.5, 0.55, 0.75);
                let mut q = Pose::default();
                all_legs(&mut q, sp, |i, _| {
                    if i < 2 {
                        [0.4 * air, 0.7 * air, -0.5 * air]
                    } else {
                        [-0.3 * air, -0.2 * crouch, 0.4 * crouch]
                    }
                });
                q.turn("pelvis", [-0.3 * air, 0.0, 0.0]);
                fangs(&mut q, sp, -0.5 * air);
                q.lift([0.0, -0.5 * crouch + 1.6 * air, 3.5 * ease((u - 0.3) / 0.45)]);
                q
            }),
        );
        // The abdomen brought under and forward, spinning a web at what's ahead.
        set(
            &mut clips,
            posed(sp, "Web", 1.6, 0.0, |sp, t| {
                let u = t / 1.6;
                let curl = hump(u, 0.1, 0.35, 0.7, 0.95);
                let mut q = Pose::default();
                raised(&mut q, sp, 0.5 * curl, 0.0);
                q.turn("pelvis", [-0.35 * curl, 0.0, 0.0])
                    .turn("abdomen", [-curl, 0.0, 0.0]);
                all_legs(&mut q, sp, |i, _| {
                    if i == 3 {
                        [-0.4 * curl, 0.5 * curl, 0.0]
                    } else if i == 0 {
                        [0.3 * curl, 0.9 * curl, -0.4 * curl]
                    } else {
                        [0.0, 0.0, 0.0]
                    }
                });
                q.lift([0.0, 0.3 * curl, 0.0]);
                q
            }),
        );
    }
    if sp.is("crab") {
        // Both pincers raised high, then brought down together on what's ahead.
        set(
            &mut clips,
            posed(sp, "Crush", 1.3, 0.0, |_, t| {
                let u = t / 1.3;
                let up = hump(u, 0.05, 0.35, 0.45, 0.55);
                let down = hump(u, 0.45, 0.55, 0.7, 1.0);
                let mut q = Pose::default();
                q.both("claw_01", [-up + 0.4 * down, 0.0, 0.0]);
                q.both("claw_02", [-0.5 * up, 0.0, 0.0]);
                q.both("finger", [0.0, 0.6 * up, 0.0]);
                q.turn("pelvis", [-0.2 * up + 0.15 * down, 0.0, 0.0])
                    .lift([0.0, 0.1 * up, 0.3 * down]);
                q
            }),
        );
    }
    if sp.is("ant") {
        // Down low, then a lunge with the jaws wide, snapping shut.
        set(
            &mut clips,
            posed(sp, "Lunge", 1.1, 0.0, |sp, t| {
                let u = t / 1.1;
                let crouch = hump(u, 0.0, 0.25, 0.3, 0.4);
                let go = hump(u, 0.3, 0.45, 0.6, 1.0);
                let mut q = Pose::default();
                all_legs(&mut q, sp, |i, _| {
                    if i == 0 {
                        [0.4 * go, 0.4 * go, 0.0]
                    } else {
                        [-0.2 * go, -0.15 * crouch, 0.3 * crouch]
                    }
                });
                fangs(&mut q, sp, -0.6 * hump(u, 0.2, 0.35, 0.5, 0.55) + 0.3 * go);
                q.turn("head", [0.15 * go, 0.0, 0.0])
                    .lift([0.0, -0.2 * crouch, 1.2 * go]);
                q
            }),
        );
        // The abdomen curled under and forward, spraying at what's ahead.
        set(
            &mut clips,
            posed(sp, "Spray", 1.4, 0.0, |sp, t| {
                let u = t / 1.4;
                let curl = hump(u, 0.1, 0.35, 0.7, 0.95);
                let mut q = Pose::default();
                q.turn("abdomen", [-0.9 * curl, 0.0, 0.0])
                    .turn("pelvis", [-0.25 * curl, 0.0, 0.0]);
                raised(&mut q, sp, 0.3 * curl, 0.0);
                q.lift([0.0, 0.15 * curl, 0.0]);
                q
            }),
        );
    }
    if sp.hover && !sp.is("moth") {
        // Flying: tipped forward, legs trailing.
        let flying = |name: &str, duration: f64, tip: f64, speed: f64| {
            posed(sp, name, duration, speed, move |sp, t| {
                let mut q = Pose::default();
                q.turn("pelvis", [tip, 0.0, 0.0]);
                all_legs(&mut q, sp, |_, _| [-0.3, 0.0, 0.0]);
                q.lift([0.0, 0.08 * ((TAU * t) / duration).sin(), 0.0]);
                q
            })
        };
        set(&mut clips, flying("Walk_Loop", 1.0, 0.15, 6.0));
        set(&mut clips, flying("Run_Fwd_Loop", 0.6, 0.3, 16.0));
        set(&mut clips, flying("Fly_Loop", 0.8, 0.25, 12.0));
        // The abdomen swung under and forward, the sting driven at what's ahead.
        set(
            &mut clips,
            posed(sp, "Sting", 0.9, 0.0, |_, t| {
                let u = t / 0.9;
                let draw = hump(u, 0.0, 0.3, 0.35, 0.45);
                let stab = hump(u, 0.35, 0.5, 0.65, 1.0);
                let mut q = Pose::default();
                q.turn("abdomen", [0.3 * draw - 1.3 * stab, 0.0, 0.0])
                    .turn("pelvis", [-0.2 * stab, 0.0, 0.0])
                    .lift([0.0, 0.2 * draw - 0.2 * stab, 0.4 * stab]);
                q
            }),
        );
        // Up, then a dive at what's ahead, sting first.
        set(
            &mut clips,
            posed(sp, "Dive", 1.4, 0.0, |_, t| {
                let u = t / 1.4;
                let up = hump(u, 0.0, 0.3, 0.4, 0.5);
                let dive = hump(u, 0.4, 0.55, 0.7, 1.0);
                let mut q = Pose::default();
                q.turn("pelvis", [0.7 * dive, 0.0, 0.0])
                    .turn("abdomen", [-dive, 0.0, 0.0])
                    .lift([0.0, 1.2 * up - 1.2 * dive, 2.0 * dive]);
                q
            }),
        );
        // Rising and hanging there, wings loud, abdomen pumping.
        set(
            &mut clips,
            posed(sp, "Buzz", 1.6, 0.0, |sp, t| {
                let u = t / 1.6;
                let up = hump(u, 0.0, 0.25, 0.75, 1.0);
                let mut q = Pose::default();
                q.turn("abdomen", [0.3 * (TAU * u * 6.0).sin() * up, 0.0, 0.0]);
                fangs(&mut q, sp, -0.4 * up);
                q.lift([0.0, 0.6 * up, 0.0]);
                q
            }),
        );
        // Falling out of the air onto its back.
        set(
            &mut clips,
            posed(sp, "Death", 2.2, 0.0, |sp, t| {
                let mut q = death(sp, t);
                q.lift([0.0, -sp.y * 0.85 * ease(t / 0.8), 0.0]);
                q
            }),
        );
    }
    if sp.is("moth") {
        moth_poses(sp, &mut clips);
    }
    if sp.is("scorpion") || sp.is("crab") {
        // Pincers out and snapping, the body pushed forward.
        set(
            &mut clips,
            posed(sp, "Pinch", 1.0, 0.0, |sp, t| {
                let u = t / 1.0;
                let reach = hump(u, 0.05, 0.35, 0.6, 0.95);
                let open = hump(u, 0.05, 0.25, 0.4, 0.48);
                let mut q = Pose::default();
                claws(&mut q, sp, 0.7 * open, 1.2 * reach);
                q.turn("pelvis", [0.1 * reach, 0.0, 0.0]);
                tail(&mut q, sp, 0.1 * reach, 0.0);
                q.lift([0.0, 0.0, 0.4 * reach]);
                q
            }),
        );
    }
    if sp.is("scorpion") {
        // The tail drawn back, then driven forward over the head, the sting at what's ahead.
        set(
            &mut clips,
            posed(sp, "Sting", 1.3, 0.0, |sp, t| {
                let u = t / 1.3;
                let draw = hump(u, 0.0, 0.3, 0.35, 0.45);
                let stab = hump(u, 0.35, 0.5, 0.65, 1.0);
                let back = [-0.3, -0.1, 0.0, 0.2, 0.2];
                let ahead = [0.9, 0.5, 0.0, -0.35, -0.4];
                let mut q = Pose::default();
                for (i, n) in SCORPION_TAIL.iter().enumerate() {
                    q.turn(n, [back[i] * draw + ahead[i] * stab, 0.0, 0.0]);
                }
                q.turn("pelvis", [0.15 * stab, 0.0, 0.0]);
                claws(&mut q, sp, 0.3 * draw, 0.6 * draw);
                q.lift([0.0, -0.1 * stab, 0.3 * stab]);
                q
            }),
        );
    }
    if sp.is("beetle") {
        // Head down, a rush forward, and the horn tossed up through what's ahead.
        set(
            &mut clips,
            posed(sp, "Charge", 1.5, 0.0, |sp, t| {
                let u = t / 1.5;
                let low = hump(u, 0.0, 0.2, 0.55, 0.65);
                let rush = ease((u - 0.15) / 0.45);
                let toss = hump(u, 0.55, 0.65, 0.75, 1.0);
                let mut q = Pose::default();
                gait(&mut q, sp, u * 3.0, 0.35 * (1.0 - toss), 0.4 * (1.0 - toss));
                q.turn("pelvis", [0.15 * low - 0.4 * toss, 0.0, 0.0])
                    .turn("head", [0.3 * low - 0.5 * toss, 0.0, 0.0]);
                fangs(&mut q, sp, 0.4 * toss);
                q.lift([0.0, -0.15 * low + 0.2 * toss, 3.0 * rush]);
                q
            }),
        );
    }
    clips
}

/// A moth's own clips: it drifts and weaves rather than darting, buffets with its wings, shows
/// them off, and spirals down when it dies.
fn moth_poses(sp: &Sp, clips: &mut Vec<Posed>) {
    // Hovering on the spot, wandering a little round it.
    set(
        clips,
        posed(sp, "Idle_Loop", 2.4, 0.0, |sp, t| {
            let u = t / 2.4;
            let mut q = Pose::default();
            all_legs(&mut q, sp, |i, _| {
                [-0.1 + 0.05 * (TAU * u + i as f64).sin(), 0.0, 0.0]
            });
            q.turn("pelvis", [0.05, 0.12 * (TAU * u).sin(), 0.08 * (TAU * u).cos()])
                .turn("abdomen", [0.06 * (TAU * u * 2.0).sin(), 0.0, 0.0])
                .lift([
                    0.25 * (TAU * u).sin(),
                    0.12 * (TAU * u * 2.0).sin(),
                    0.1 * (TAU * u).cos(),
                ]);
            q
        }),
    );
    // Flying: tipped forward a little, weaving side to side and rising and falling as it goes.
    let drifting = |name: &str, duration: f64, tip: f64, speed: f64, weave: f64| {
        posed(sp, name, duration, speed, move |sp, t| {
            let u = t / duration;
            let mut q = Pose::default();
            all_legs(&mut q, sp, |_, _| [-0.35, 0.0, 0.0]);
            q.turn(
                "pelvis",
                [
                    tip,
                    0.2 * weave * (TAU * u).cos(),
                    -0.15 * weave * (TAU * u).sin(),
                ],
            )
            .turn("abdomen", [0.05 * (TAU * u * 2.0).sin(), 0.0, 0.0])
            .lift([0.4 * weave * (TAU * u).sin(), 0.15 * (TAU * u * 2.0).sin(), 0.0]);
            q
        })
    };
    set(clips, drifting("Walk_Loop", 2.4, 0.1, 4.0, 1.0));
    set(clips, drifting("Run_Fwd_Loop", 1.2, 0.2, 11.0, 0.6));
    set(clips, drifting("Fly_Loop", 2.4, 0.15, 8.0, 1.0));
    // Up and back, wings raised high, then a lunge at what's ahead, beating them down on it
    // twice.
    set(
        clips,
        posed(sp, "Buffet", 1.2, 0.0, |_, t| {
            let u = t / 1.2;
            let draw = hump(u, 0.0, 0.3, 0.32, 0.4);
            let surge = hump(u, 0.32, 0.45, 0.7, 1.0);
            let wings = 1.1 * draw - 0.55 * hump(u, 0.33, 0.42, 0.45, 0.52)
                + 0.9 * hump(u, 0.5, 0.56, 0.58, 0.62)
                - 0.55 * hump(u, 0.6, 0.66, 0.7, 0.8);
            let mut q = Pose::default();
            q.both("wing", [0.0, 0.0, wings])
                .turn("pelvis", [-0.35 * draw + 0.3 * surge, 0.0, 0.0])
                .turn("abdomen", [0.3 * draw - 0.2 * surge, 0.0, 0.0])
                .lift([0.0, 0.3 * draw - 0.2 * surge, -0.3 * draw + 1.1 * surge]);
            q
        }),
    );
    // Rising, wings spread wide and trembling to show them, the abdomen curled up.
    set(
        clips,
        posed(sp, "Display", 2.0, 0.0, |_, t| {
            let u = t / 2.0;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let mut q = Pose::default();
            q.both(
                "wing",
                [
                    0.0,
                    0.0,
                    (-0.15 + 0.12 * (TAU * u * 16.0).sin()) * up + 0.7 * (1.0 - up),
                ],
            )
            .turn("pelvis", [-0.3 * up, 0.0, 0.0])
            .turn("abdomen", [0.35 * up, 0.0, 0.0])
            .lift([0.0, 0.5 * up, 0.0]);
            q
        }),
    );
    // Fluttering down in a spiral, landing flat with its wings spread and its legs curled.
    set(
        clips,
        posed(sp, "Death", 2.4, 0.0, |sp, t| {
            let u = t / 2.4;
            let fall = ease(u / 0.7);
            let curl = ease((u - 0.6) / 0.35);
            let turning = 3.0 * PI * fall;
            let round = 0.5 * (1.0 - fall);
            let mut q = Pose::default();
            all_legs(&mut q, sp, |_, _| [-0.2, -0.6 * curl, -curl]);
            q.turn("pelvis", [0.2 * (1.0 - fall), turning, 0.25 * fall])
                .turn("abdomen", [-0.1 * curl, 0.0, 0.0])
                .lift([
                    round * turning.sin(),
                    -(sp.y - 0.3) * fall,
                    round * (turning.cos() - 1.0),
                ]);
            q
        }),
    );
}

/// How a hovering crawler's wings beat in a clip: beats a second, how far, and how far its
/// body bobs with them. A moth's are slow and wide, in a whole number of beats a loop.
fn wingbeat(sp: &Sp, clip: &Posed) -> (f64, f64, f64) {
    if !sp.is("moth") {
        return (9.0, 0.6, 0.0);
    }
    let rate = if clip.name == "Run_Fwd_Loop" { 3.3 } else { 2.5 };
    let beats = (clip.duration * rate).round().max(1.0);
    (beats / clip.duration, 0.75, 0.1)
}

/// A look's clips: a hovering crawler's wings beat through every one, unless the clip moves them
/// itself, but still once it's dead.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let Some(sp) = crawler_of(look, bodies) else {
        return Vec::new();
    };
    let mut clips = crawler_poses(&sp);
    if sp.hover {
        for clip in &mut clips {
            let pose = std::mem::replace(&mut clip.pose, Box::new(|_| Pose::default()));
            let dead = clip.name == "Death";
            let (rate, wide, bob) = wingbeat(&sp, clip);
            // A moth's wings are held a little raised, beating up past it more than down.
            let held = if sp.is("moth") { 0.3 } else { 0.0 };
            let stop = if sp.is("moth") { 1.8 } else { 0.8 };
            clip.pose = Box::new(move |t| {
                let mut q = pose(t);
                if q.get("wing_l").is_some() {
                    return q;
                }
                let k = if dead { (1.0 - t / stop).max(0.0) } else { 1.0 };
                let phase = TAU * t * rate;
                q.both("wing", [0.0, 0.0, k * (held + wide * phase.sin())]);
                if bob > 0.0 {
                    // Lifted by each downstroke, as the wings sweep down.
                    let [x, y, z] = q.pelvis.unwrap_or_default();
                    q.lift([x, y - k * bob * (phase - 0.5).sin(), z]);
                }
                q
            });
        }
    }
    clips
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = crawler_of(look, bodies) else {
        return Vec::new();
    };
    let mut roles: Roles = vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", None),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Rear")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ];
    let mut over =
        |role: &'static str, clip: Option<&'static str>| match roles.iter_mut().find(|(r, _)| *r == role) {
            Some(entry) => entry.1 = clip,
            None => roles.push((role, clip)),
        };
    if sp.is("spider") {
        over("attack", Some("Bite"));
        over("bigAttack", Some("Pounce"));
        over("cast", Some("Web"));
    } else if sp.is("scorpion") {
        over("attack", Some("Pinch"));
        over("bigAttack", Some("Sting"));
    } else if sp.is("crab") {
        over("attack", Some("Pinch"));
        over("bigAttack", Some("Crush"));
    } else if sp.is("moth") {
        over("fly", Some("Fly_Loop"));
        over("attack", Some("Buffet"));
        over("battleCry", Some("Display"));
    } else if sp.hover {
        over("fly", Some("Fly_Loop"));
        over("attack", Some("Sting"));
        over("bigAttack", Some("Dive"));
        over("battleCry", Some("Buzz"));
    } else if sp.is("ant") {
        over("attack", Some("Bite"));
        over("bigAttack", Some(if sp.spines { "Lunge" } else { "Spray" }));
        over("cast", if sp.spines { None } else { Some("Spray") });
    } else {
        over("attack", Some("Bite"));
        over("bigAttack", Some("Charge"));
    }
    roles
}

#[cfg(test)]
#[test]
fn every_crawlers_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["crawler"]);
}
