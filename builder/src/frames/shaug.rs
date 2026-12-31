//! Shaugs, the abyss's demons, each a body part made a whole body or parts in the wrong
//! places. One frame builds them all: the body's shape names which by `kind`, and each kind has
//! its own skeleton, mesh and clips. Unsettling in shape and motion, never gory.
//!
//! Shapes are in each kind's own feet, scaled so its top is at the look's height. Each faces
//! +z, its left toward +x.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "mouth", "eyes", "eyeWhites", "dark", "teeth"],
)];

/// The kinds of shaug.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A hand walking on two fingers, an eye on its back.
    Hand,
    /// A squat body with a mouth in its chest and tongues for arms.
    Tongues,
    /// A great pair of lips on bird legs.
    Mouth,
    /// An open ribcage walking on its ribs, a heart inside.
    Ribcage,
    /// A column of faces, hopping.
    Faces,
    /// A body walking on its hands, its legs waving above with eyes in their soles.
    Inverted,
    /// A crouched body with a neck three times its length, its head along the ground.
    Neck,
    /// A ring of arms holding hands, cartwheeling.
    Wheel,
    /// A chain of heads, each facing its own way, walking on human arms.
    Heads,
    /// A limp doll on strings, held up by two great hands.
    Puppet,
    /// A tiny body flying on two great ears.
    Ears,
    /// Two bodies joined at the back, one walking each way.
    Twins,
}

/// Each kind's name, as a body's shape gives it.
pub const KINDS: [&str; 12] = [
    "hand", "tongues", "mouth", "ribcage", "faces", "inverted", "neck", "wheel", "heads", "puppet", "ears",
    "twins",
];

impl Kind {
    fn of(name: &str) -> Kind {
        match name {
            "tongues" => Kind::Tongues,
            "mouth" => Kind::Mouth,
            "ribcage" => Kind::Ribcage,
            "faces" => Kind::Faces,
            "inverted" => Kind::Inverted,
            "neck" => Kind::Neck,
            "wheel" => Kind::Wheel,
            "heads" => Kind::Heads,
            "puppet" => Kind::Puppet,
            "ears" => Kind::Ears,
            "twins" => Kind::Twins,
            _ => Kind::Hand,
        }
    }

    /// Its top, in its own feet.
    pub fn top(self) -> f64 {
        match self {
            Kind::Hand => 2.2,
            Kind::Tongues => 3.5,
            Kind::Mouth => 4.0,
            Kind::Ribcage => 3.0,
            Kind::Faces => 5.0,
            Kind::Inverted => 6.1,
            Kind::Neck => 4.9,
            Kind::Wheel => 5.6,
            Kind::Heads => 1.5,
            Kind::Puppet => 11.6,
            Kind::Ears => 6.9,
            Kind::Twins => 5.7,
        }
    }
}

/// A look's kind.
pub fn kind_of(look: &Look, bodies: &Bodies) -> Kind {
    let shape = shape_of(bodies, &look.body, &["shaug"], "");
    Kind::of(shape.as_ref().and_then(|s| s.text("kind")).unwrap_or("hand"))
}

/// The ribcage's ribs, and the heads in the chain.
pub const RIBS: usize = 4;
pub const HEADS: usize = 6;
/// The wheel's arms, and its radius.
pub const ARMS: usize = 7;
pub const WHEEL_R: f64 = 2.3;
/// The faces in a stack.
pub const FACES: usize = 5;
/// A tongue's bones.
pub const TONGUE: usize = 6;
/// The neck's bones.
pub const NECK: [[f64; 3]; 7] = [
    [0.0, 3.75, 0.25],
    [0.0, 4.45, 0.75],
    [0.0, 4.75, 1.6],
    [0.0, 4.35, 2.5],
    [0.0, 3.4, 3.25],
    [0.0, 2.2, 3.85],
    [0.0, 1.05, 4.35],
];

fn leg(out: &mut Vec<Joint>, name: &str, parent: &str, pts: &[[f64; 3]]) {
    let mut prev = parent.to_string();
    for (i, p) in pts.iter().enumerate() {
        let n = if i == 0 {
            format!("{name}_l")
        } else {
            format!("{name}_{i}_l")
        };
        out.push(joint(n.clone(), Some(&prev), *p));
        prev = n;
    }
}

/// A kind's skeleton, in its own feet.
pub fn joints(kind: Kind) -> Vec<Joint> {
    let mut j = vec![joint("root", None, [0.0, 0.0, 0.0])];
    match kind {
        Kind::Hand => {
            j.push(joint("pelvis", Some("root"), [0.0, 1.6, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 1.6, 0.0]));
            for (name, x) in [("index", 0.2), ("middle", -0.2)] {
                j.push(joint(name, Some("body"), [x, 1.5, 0.65]));
                j.push(joint(format!("{name}_1"), Some(name), [x * 1.1, 1.3, 1.25]));
                j.push(joint(
                    format!("{name}_2"),
                    Some(&format!("{name}_1")),
                    [x * 1.15, 0.1, 1.4],
                ));
            }
            j.push(joint("ring", Some("body"), [-0.55, 1.5, 0.58]));
            j.push(joint("pinky", Some("body"), [-0.85, 1.52, 0.42]));
            j.push(joint("thumb", Some("body"), [0.62, 1.5, -0.05]));
            j.push(joint("thumb_1", Some("thumb"), [1.05, 1.25, -0.4]));
            j.push(joint("thumb_2", Some("thumb_1"), [1.2, 0.85, -0.75]));
        }
        Kind::Tongues => {
            j.push(joint("pelvis", Some("root"), [0.0, 1.3, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 1.3, 0.0]));
            j.push(joint("jaw", Some("body"), [0.0, 2.05, 0.2]));
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[[0.42, 1.3, 0.0], [0.48, 0.7, 0.18], [0.48, 0.08, 0.0]],
            );
            let pts = [
                [0.9, 2.8, 0.1],
                [1.25, 2.6, 0.18],
                [1.45, 2.1, 0.25],
                [1.55, 1.5, 0.3],
                [1.55, 0.95, 0.38],
                [1.5, 0.45, 0.5],
            ];
            let mut prev = "body".to_string();
            for (i, p) in pts.iter().enumerate() {
                let n = format!("tongue_{i}_l");
                j.push(joint(n.clone(), Some(&prev), *p));
                prev = n;
            }
        }
        Kind::Mouth => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.9, -0.2]));
            j.push(joint("body", Some("pelvis"), [0.0, 2.9, -0.2]));
            j.push(joint("jaw", Some("body"), [0.0, 3.0, -0.5]));
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[
                    [0.42, 2.75, -0.25],
                    [0.48, 1.85, 0.3],
                    [0.48, 0.95, -0.3],
                    [0.48, 0.1, -0.05],
                ],
            );
        }
        Kind::Ribcage => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.5, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 2.5, 0.0]));
            j.push(joint("heart", Some("body"), [0.0, 2.05, 0.1]));
            for k in 0..RIBS {
                let z = 0.85 - 0.57 * k as f64;
                leg(
                    &mut j,
                    &format!("rib_{k}"),
                    "body",
                    &[[0.18, 2.7, z], [1.2, 2.45, z * 1.15], [1.65, 0.08, z * 1.35]],
                );
            }
        }
        Kind::Faces => {
            j.push(joint("pelvis", Some("root"), [0.0, 0.5, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 0.5, 0.0]));
            let mut prev = "body".to_string();
            for k in 0..FACES {
                let n = format!("face_{k}");
                j.push(joint(n.clone(), Some(&prev), [0.0, 0.5 + 0.98 * k as f64, 0.0]));
                prev = n;
            }
        }
        Kind::Inverted => {
            j.push(joint("pelvis", Some("root"), [0.0, 3.55, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 3.55, 0.0]));
            j.push(joint("head", Some("body"), [0.0, 1.95, 0.05]));
            j.push(joint("jaw", Some("head"), [0.0, 1.55, 0.15]));
            leg(
                &mut j,
                "arm",
                "body",
                &[[0.55, 2.15, 0.0], [0.68, 1.15, 0.1], [0.68, 0.12, 0.05]],
            );
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[[0.28, 3.7, 0.0], [0.38, 4.85, 0.25], [0.42, 5.85, 0.0]],
            );
        }
        Kind::Neck => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.5, -0.7]));
            j.push(joint("body", Some("pelvis"), [0.0, 2.5, -0.7]));
            let mut prev = "body".to_string();
            for (i, p) in NECK.iter().enumerate() {
                let n = format!("neck_{i}");
                j.push(joint(n.clone(), Some(&prev), *p));
                prev = n;
            }
            j.push(joint("head", Some(&prev), [0.0, 0.62, 4.6]));
            j.push(joint("jaw", Some("head"), [0.0, 0.4, 4.75]));
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[[0.4, 2.45, -0.7], [0.48, 1.4, -0.15], [0.48, 0.1, -0.6]],
            );
            leg(
                &mut j,
                "arm",
                "body",
                &[[0.62, 3.45, -0.1], [0.85, 2.3, 0.15], [0.85, 1.1, 0.4]],
            );
        }
        Kind::Wheel => {
            // High enough that the elbows bent out between the hands clear the ground.
            let c = [0.0, WHEEL_R + 0.95, 0.0];
            j.push(joint("pelvis", Some("root"), c));
            j.push(joint("body", Some("pelvis"), c));
            j.push(joint("eye", Some("pelvis"), c));
            for i in 0..ARMS {
                let a = TAU * i as f64 / ARMS as f64;
                let b = TAU * (i as f64 + 0.5) / ARMS as f64;
                let s = [0.0, c[1] + WHEEL_R * a.cos(), WHEEL_R * a.sin()];
                let e = [0.0, c[1] + (WHEEL_R + 0.55) * b.cos(), (WHEEL_R + 0.55) * b.sin()];
                j.push(joint(format!("arm_{i}"), Some("body"), s));
                j.push(joint(format!("elbow_{i}"), Some(&format!("arm_{i}")), e));
            }
        }
        Kind::Heads => {
            j.push(joint("pelvis", Some("root"), [0.0, 1.0, 1.75]));
            j.push(joint("body", Some("pelvis"), [0.0, 1.0, 1.75]));
            let mut prev = "body".to_string();
            for k in 0..HEADS {
                let z = 1.75 - 0.82 * k as f64;
                let n = format!("seg_{k}");
                j.push(joint(n.clone(), Some(&prev), [0.0, 1.0, z]));
                j.push(joint(format!("arm_{k}_l"), Some(&n), [0.36, 0.85, z]));
                j.push(joint(
                    format!("arm_{k}_1_l"),
                    Some(&format!("arm_{k}_l")),
                    [0.72, 1.2, z + 0.05],
                ));
                prev = n;
            }
        }
        Kind::Puppet => {
            j.push(joint("pelvis", Some("root"), [0.0, 3.0, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 3.0, 0.0]));
            j.push(joint("head", Some("body"), [0.0, 4.6, 0.0]));
            leg(
                &mut j,
                "arm",
                "body",
                &[[0.5, 4.35, 0.0], [0.58, 3.55, 0.05], [0.6, 2.75, 0.1]],
            );
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[[0.22, 2.9, 0.0], [0.26, 1.6, 0.08], [0.28, 0.35, 0.05]],
            );
            j.push(joint("bar", Some("root"), [0.0, 8.6, 0.0]));
            j.push(joint("grip_l", Some("bar"), [0.75, 8.7, 0.0]));
        }
        Kind::Ears => {
            j.push(joint("pelvis", Some("root"), [0.0, 4.6, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 4.6, 0.0]));
            j.push(joint("ear_l", Some("body"), [0.2, 4.75, 0.0]));
        }
        Kind::Twins => {
            j.push(joint("pelvis", Some("root"), [0.0, 2.85, 0.0]));
            j.push(joint("body", Some("pelvis"), [0.0, 2.85, 0.0]));
            for (t, z) in [("f", 1.0), ("b", -1.0)] {
                let chest = format!("chest_{t}");
                j.push(joint(chest.clone(), Some("pelvis"), [0.0, 3.0, 0.12 * z]));
                j.push(joint(format!("head_{t}"), Some(&chest), [0.0, 4.75, 0.3 * z]));
                leg(
                    &mut j,
                    &format!("leg_{t}"),
                    "pelvis",
                    &[[0.3, 2.85, 0.2 * z], [0.33, 1.5, 0.35 * z], [0.33, 0.1, 0.25 * z]],
                );
                leg(
                    &mut j,
                    &format!("arm_{t}"),
                    &chest,
                    &[[0.58, 4.25, 0.25 * z], [0.7, 3.4, 0.4 * z], [0.7, 2.6, 0.5 * z]],
                );
            }
        }
    }
    j
}

/// The mesh of a look.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let kind = kind_of(look, bodies);
    let canonical = mirrored(&joints(kind), 1.0);
    let s = look.height / kind.top();
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    Some(crate::frames::beast::shaug::mesh(
        kind,
        look.build as f32,
        s,
        &painter,
        &canonical,
    ))
}

pub(super) fn wave(t: f64, f: f64, p: f64) -> f64 {
    (TAU * t * f + p).sin()
}

/// A leg of `n` bones swinging at phase `ph` by `amount`, lifted as it comes forward: for legs
/// hanging down, swinging about x.
pub(super) fn stride(q: &mut Pose, name: &str, side: &str, n: usize, ph: f64, amount: f64) {
    let swing = ph.sin();
    let lift = (-ph.cos()).max(0.0);
    let bone = |i: usize| {
        if i == 0 {
            format!("{name}_{side}")
        } else {
            format!("{name}_{i}_{side}")
        }
    };
    q.turn(&bone(0), [-amount * swing - 0.25 * amount * lift, 0.0, 0.0]);
    if n > 1 {
        q.turn(&bone(1), [0.9 * amount * lift, 0.0, 0.0]);
    }
    if n > 2 {
        q.turn(&bone(2), [-0.5 * amount * lift, 0.0, 0.0]);
    }
}

/// Splayed legs, pointing out to the side, swinging forward and back about y and lifting
/// about z, at phase `ph`.
pub(super) fn scuttle(q: &mut Pose, base: &str, ph: f64, amount: f64) {
    let swing = amount * ph.sin();
    let lift = 0.6 * amount * ph.cos().max(0.0);
    q.turn(&format!("{base}_l"), [0.0, -swing, lift]);
    q.turn(&format!("{base}_r"), [0.0, -swing, -lift]);
}

/// A kind's clips, each posed at every moment.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let kind = kind_of(look, bodies);
    let mut out = match kind {
        Kind::Hand => hand(),
        Kind::Tongues => tongues(),
        Kind::Mouth => mouth(),
        Kind::Ribcage => ribcage(),
        Kind::Faces => faces(),
        Kind::Inverted => inverted(),
        Kind::Neck => neck(),
        Kind::Wheel => wheel(),
        Kind::Heads => heads(),
        Kind::Puppet => puppet(),
        Kind::Ears => ears(),
        Kind::Twins => twins(),
    };
    let top = kind.top();
    let floor = match kind {
        Kind::Wheel => WHEEL_R - 0.3,
        Kind::Ears => 4.2,
        Kind::Puppet => 2.4,
        Kind::Faces => 0.0,
        _ => 0.0,
    };
    if !out.iter().any(|p| p.name == "Hit") {
        out.push(Posed::new("Hit", 0.5, 0.0, |t| {
            let k = hump(t / 0.5, 0.0, 0.12, 0.3, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.35 * k, 0.15 * k, 0.1 * k])
                .stretch("body", [1.0 + 0.06 * k, 1.0 - 0.08 * k, 1.0 + 0.06 * k])
                .lift([0.0, 0.0, -0.15 * k]);
            q
        }));
    }
    if !out.iter().any(|p| p.name == "Death") {
        let drop = (top * 0.25).max(floor);
        out.push(Posed::new("Death", 1.8, 0.0, move |t| {
            let u = t / 1.8;
            let fall = ease(u / 0.55);
            let shake = hump(u, 0.0, 0.05, 0.3, 0.45) * (TAU * u * 14.0).sin();
            let mut q = Pose::default();
            q.turn("pelvis", [0.15 * shake, 0.0, 1.35 * fall])
                .lift([0.25 * fall, -drop * fall, 0.0]);
            q
        }));
    }
    out
}

/// Bone names `{base}_{i}` for a chain.
pub(super) fn chain_turn(q: &mut Pose, base: &str, side: &str, n: usize, f: impl Fn(usize) -> [f64; 3]) {
    for i in 0..n {
        let name = if side.is_empty() {
            format!("{base}_{i}")
        } else {
            format!("{base}_{i}_{side}")
        };
        q.turn(&name, f(i));
    }
}

fn hand() -> Vec<Posed> {
    let fingers = |q: &mut Pose, ph: f64, amount: f64| {
        for (name, p) in [("index", 0.0), ("middle", std::f64::consts::PI)] {
            let swing = (ph + p).sin();
            let lift = (-(ph + p).cos()).max(0.0);
            q.turn(name, [-amount * swing - 0.3 * amount * lift, 0.0, 0.0]);
            q.turn(&format!("{name}_1"), [1.0 * amount * lift, 0.0, 0.0]);
        }
    };
    let curl = |q: &mut Pose, t: f64, k: f64| {
        q.turn("ring", [0.25 * k * wave(t, 1.7, 0.0), 0.0, 0.0])
            .turn("pinky", [0.3 * k * wave(t, 2.3, 1.0), 0.0, 0.0])
            .turn(
                "thumb",
                [0.0, 0.2 * k * wave(t, 0.6, 2.0), 0.1 * k * wave(t, 0.9, 0.0)],
            );
    };
    vec![
        // Drumming its fingertips, one then the other, and the curled fingers twitching.
        Posed::new("Idle_Loop", 3.0, 0.0, move |t| {
            let mut q = Pose::default();
            let tap = |p: f64| (hump((t * 2.0 + p).fract(), 0.0, 0.1, 0.2, 0.35)).max(0.0);
            q.turn("index", [-0.25 * tap(0.0), 0.0, 0.0])
                .turn("index_1", [0.5 * tap(0.0), 0.0, 0.0])
                .turn("middle", [-0.25 * tap(0.5), 0.0, 0.0])
                .turn("middle_1", [0.5 * tap(0.5), 0.0, 0.0])
                .turn(
                    "body",
                    [0.04 * wave(t, 0.33, 0.0), 0.12 * wave(t, 0.33, 1.0), 0.0],
                );
            curl(&mut q, t, 1.0);
            q
        }),
        Posed::new("Walk_Loop", 0.9, 2.0, move |t| {
            let ph = TAU * t / 0.9;
            let mut q = Pose::default();
            fingers(&mut q, ph, 0.5);
            q.turn("body", [0.05, 0.0, 0.1 * ph.sin()])
                .lift([0.0, 0.08 * (2.0 * ph).cos().abs(), 0.0]);
            curl(&mut q, t, 0.6);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.5, 4.2, move |t| {
            let ph = TAU * t / 0.5;
            let mut q = Pose::default();
            fingers(&mut q, ph, 0.75);
            q.turn("body", [0.15, 0.0, 0.14 * ph.sin()])
                .lift([0.0, 0.12 * (2.0 * ph).cos().abs(), 0.0]);
            curl(&mut q, t, 1.0);
            q
        }),
        // Rears up on its fingertips, its thumb and curled fingers spread, and snatches.
        Posed::new("Attack", 1.0, 0.0, |t| {
            let u = t / 1.0;
            let rear = hump(u, 0.0, 0.35, 0.5, 0.75);
            let snap = hump(u, 0.4, 0.5, 0.65, 0.95);
            let mut q = Pose::default();
            q.turn("body", [-0.7 * rear + 0.5 * snap, 0.0, 0.0])
                .turn("index", [0.5 * rear - 0.4 * snap, 0.0, 0.0])
                .turn("middle", [0.5 * rear - 0.4 * snap, 0.0, 0.0])
                .turn("thumb", [0.0, -0.6 * rear + 0.9 * snap, 0.4 * rear])
                .turn("ring", [-0.9 * rear + 1.2 * snap, 0.0, 0.0])
                .turn("pinky", [-0.9 * rear + 1.2 * snap, 0.0, 0.0])
                .lift([0.0, 0.35 * rear, 0.6 * snap]);
            q
        }),
        // Flips onto its back, fingers curling in, twitching.
        Posed::new("Death", 1.8, 0.0, |t| {
            let u = t / 1.8;
            let fall = ease(u / 0.45);
            let curl = ease((u - 0.3) / 0.5);
            let twitch = hump(u, 0.5, 0.6, 0.85, 1.0) * (TAU * u * 9.0).sin();
            let mut q = Pose::default();
            q.turn("body", [0.0, 0.0, 3.0 * fall])
                .lift([0.6 * fall, -0.2 * fall, 0.0])
                .turn("index", [1.2 * curl + 0.2 * twitch, 0.0, 0.0])
                .turn("index_1", [1.2 * curl, 0.0, 0.0])
                .turn("middle", [1.2 * curl - 0.2 * twitch, 0.0, 0.0])
                .turn("middle_1", [1.2 * curl, 0.0, 0.0])
                .turn("thumb", [0.0, 0.8 * curl, 0.0])
                .turn("ring", [0.6 * curl, 0.0, 0.0])
                .turn("pinky", [0.6 * curl, 0.0, 0.0]);
            q
        }),
    ]
}

/// The tongues hanging and swinging, each bone lagging the one before.
fn lash(q: &mut Pose, side: &str, t: f64, amount: f64, f: f64, p: f64) {
    let s = if side == "l" { 1.0 } else { -1.0 };
    chain_turn(q, "tongue", side, TONGUE, |i| {
        let lag = 0.7 * i as f64;
        [
            amount * wave(t, f, p - lag),
            0.0,
            s * 0.5 * amount * wave(t, f * 0.7, p + 1.0 - lag),
        ]
    });
}

fn tongues() -> Vec<Posed> {
    let mouth = |q: &mut Pose, k: f64| {
        q.turn("jaw", [k, 0.0, 0.0]);
    };
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| {
            let mut q = Pose::default();
            lash(&mut q, "l", t, 0.18, 0.5, 0.0);
            lash(&mut q, "r", t, 0.18, 0.5, 2.0);
            mouth(&mut q, 0.15 + 0.15 * wave(t, 0.25, 0.0).max(0.0));
            q.turn("body", [0.0, 0.08 * wave(t, 0.25, 0.0), 0.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.2, 1.5, move |t| {
            let ph = TAU * t / 1.2;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 3, ph, 0.45);
            stride(&mut q, "leg", "r", 3, ph + std::f64::consts::PI, 0.45);
            lash(&mut q, "l", t, 0.3, 1.0 / 1.2, 0.0);
            lash(&mut q, "r", t, 0.3, 1.0 / 1.2, std::f64::consts::PI);
            q.turn("body", [0.05, 0.0, 0.14 * ph.sin()])
                .lift([0.0, 0.06 * (2.0 * ph).cos(), 0.0]);
            mouth(&mut q, 0.2);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.7, 3.0, move |t| {
            let ph = TAU * t / 0.7;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 3, ph, 0.7);
            stride(&mut q, "leg", "r", 3, ph + std::f64::consts::PI, 0.7);
            lash(&mut q, "l", t, 0.45, 1.0 / 0.7, 0.0);
            lash(&mut q, "r", t, 0.45, 1.0 / 0.7, 1.0);
            q.turn("body", [0.2, 0.0, 0.2 * ph.sin()])
                .lift([0.0, 0.1 * (2.0 * ph).cos(), 0.0]);
            mouth(&mut q, 0.4);
            q
        }),
        // The right tongue rears back and lashes forward, a wave running out to its tip.
        Posed::new("Attack", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let mut q = Pose::default();
            lash(&mut q, "l", t, 0.2, 1.0, 0.0);
            chain_turn(&mut q, "tongue", "r", TONGUE, |i| {
                let back = hump(u, 0.0, 0.3, 0.35, 0.45);
                let whip = hump(u, 0.35 + 0.04 * i as f64, 0.5 + 0.04 * i as f64, 0.6, 0.95);
                [0.5 * back - 0.55 * whip, 0.0, 0.25 * back]
            });
            mouth(&mut q, 0.2 + 0.6 * hump(u, 0.3, 0.45, 0.6, 0.9));
            q.turn(
                "body",
                [
                    0.25 * hump(u, 0.3, 0.45, 0.6, 1.0),
                    -0.3 * hump(u, 0.2, 0.45, 0.6, 1.0),
                    0.0,
                ],
            );
            q
        }),
    ]
}

fn mouth() -> Vec<Posed> {
    vec![
        // Mumbling: the lips work as if talking, unevenly.
        Posed::new("Idle_Loop", 4.0, 0.0, |t| {
            let mut q = Pose::default();
            let talk = (wave(t, 1.5, 0.0) * wave(t, 0.5, 1.0)).max(0.0);
            q.turn("jaw", [0.08 + 0.25 * talk, 0.0, 0.0])
                .turn(
                    "body",
                    [
                        0.05 * wave(t, 0.25, 0.0),
                        0.15 * wave(t, 0.25, 1.0),
                        0.06 * wave(t, 0.5, 0.0),
                    ],
                )
                .stretch("body", [1.0 + 0.04 * talk, 1.0 - 0.03 * talk, 1.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.0, 2.6, |t| {
            let ph = TAU * t;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 4, ph, 0.5);
            stride(&mut q, "leg", "r", 4, ph + std::f64::consts::PI, 0.5);
            q.turn("jaw", [0.1 + 0.08 * (2.0 * ph).sin(), 0.0, 0.0])
                .turn("body", [0.06 * (2.0 * ph).cos(), 0.0, 0.08 * ph.sin()])
                .lift([0.0, 0.08 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.55, 5.0, |t| {
            let ph = TAU * t / 0.55;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 4, ph, 0.8);
            stride(&mut q, "leg", "r", 4, ph + std::f64::consts::PI, 0.8);
            q.turn("jaw", [0.5, 0.0, 0.0])
                .turn("body", [0.2, 0.0, 0.1 * ph.sin()])
                .lift([0.0, 0.14 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        // Gapes wide, lunges, and snaps shut.
        Posed::new("Attack", 0.9, 0.0, |t| {
            let u = t / 0.9;
            let open = hump(u, 0.0, 0.35, 0.45, 0.55);
            let lunge = hump(u, 0.3, 0.5, 0.6, 0.95);
            let mut q = Pose::default();
            q.turn("jaw", [1.1 * open, 0.0, 0.0])
                .turn("body", [-0.35 * open + 0.3 * lunge, 0.0, 0.0])
                .both("leg", [0.4 * lunge, 0.0, 0.0])
                .lift([0.0, -0.2 * lunge, 0.7 * lunge]);
            q
        }),
    ]
}

fn ribs(q: &mut Pose, ph: f64, amount: f64) {
    for k in 0..RIBS {
        let p = ph + if k % 2 == 0 { 0.0 } else { std::f64::consts::PI };
        let swing = amount * p.sin();
        let lift = 0.7 * amount * p.cos().max(0.0);
        q.turn(&format!("rib_{k}_l"), [0.0, -swing, lift]);
        let p = p + std::f64::consts::PI;
        let swing = amount * p.sin();
        let lift = 0.7 * amount * p.cos().max(0.0);
        q.turn(&format!("rib_{k}_r"), [0.0, swing, -lift]);
    }
}

fn ribcage() -> Vec<Posed> {
    let beat = |t: f64, rate: f64| {
        let u = (t * rate).fract();
        1.0 + 0.18 * hump(u, 0.0, 0.08, 0.1, 0.25) + 0.1 * hump(u, 0.25, 0.32, 0.34, 0.5)
    };
    vec![
        Posed::new("Idle_Loop", 2.0, 0.0, move |t| {
            let mut q = Pose::default();
            let b = beat(t, 1.0);
            q.stretch("heart", [b, b, b])
                .turn("body", [0.03 * wave(t, 0.5, 0.0), 0.0, 0.04 * wave(t, 0.5, 1.0)]);
            // One rib taps, testing the ground.
            let tap = hump((t / 2.0).fract(), 0.5, 0.6, 0.65, 0.8);
            q.turn("rib_0_l", [0.0, -0.2 * tap, 0.35 * tap]);
            q
        }),
        Posed::new("Walk_Loop", 1.0, 2.2, move |t| {
            let ph = TAU * t;
            let mut q = Pose::default();
            ribs(&mut q, ph, 0.35);
            let b = beat(t, 2.0);
            q.stretch("heart", [b, b, b])
                .lift([0.0, 0.05 * (2.0 * ph).cos(), 0.0])
                .turn("body", [0.0, 0.05 * ph.sin(), 0.04 * (2.0 * ph).sin()]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.5, 4.6, move |t| {
            let ph = TAU * t / 0.5;
            let mut q = Pose::default();
            ribs(&mut q, ph, 0.45);
            let b = beat(t, 4.0);
            q.stretch("heart", [b, b, b])
                .lift([0.0, 0.07 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        // Rears, the front ribs lifting wide, and slams down on them.
        Posed::new("Attack", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let rear = hump(u, 0.0, 0.35, 0.45, 0.6);
            let slam = hump(u, 0.45, 0.55, 0.7, 1.0);
            let mut q = Pose::default();
            q.turn("body", [-0.45 * rear + 0.2 * slam, 0.0, 0.0])
                .turn("rib_0_l", [0.0, -0.5 * rear, 0.9 * rear - 0.2 * slam])
                .turn("rib_0_r", [0.0, 0.5 * rear, -0.9 * rear + 0.2 * slam])
                .lift([0.0, 0.2 * rear, 0.3 * slam]);
            let b = beat(t, 3.0);
            q.stretch("heart", [b, b, b]);
            q
        }),
    ]
}

fn faces() -> Vec<Posed> {
    // Each face turning to look its own way, slowly or with a sudden snap.
    let looks = |q: &mut Pose, t: f64, k: f64| {
        for i in 0..FACES {
            let p = 1.7 * i as f64;
            let snap = ease(((t * 0.4 + p * 0.13).fract() - 0.5) / 0.06)
                - ease(((t * 0.4 + p * 0.13).fract() - 0.9) / 0.06);
            q.turn(
                &format!("face_{i}"),
                [
                    0.05 * k * wave(t, 0.3, p),
                    k * (0.35 * snap * if i % 2 == 0 { 1.0 } else { -1.0 }),
                    0.04 * k * wave(t, 0.4, p),
                ],
            );
        }
    };
    vec![
        Posed::new("Idle_Loop", 5.0, 0.0, move |t| {
            let mut q = Pose::default();
            looks(&mut q, t, 1.0);
            q
        }),
        // A hop: it squats, springs, and the faces above lag and wobble.
        Posed::new("Walk_Loop", 0.8, 2.0, move |t| {
            let u = t / 0.8;
            let air = (u * std::f64::consts::PI).sin();
            let squash = hump(u, 0.85, 0.95, 1.0, 1.01) + hump(u, -0.01, 0.0, 0.05, 0.15);
            let mut q = Pose::default();
            for i in 0..FACES {
                let lag = 0.12 * (i as f64 + 1.0);
                q.turn(
                    &format!("face_{i}"),
                    [
                        0.1 * (TAU * (u - lag)).sin(),
                        0.08 * (TAU * u + i as f64).sin(),
                        0.06 * (TAU * (u - lag)).cos(),
                    ],
                );
            }
            q.stretch(
                "body",
                [1.0 + 0.2 * squash, 1.0 - 0.25 * squash, 1.0 + 0.2 * squash],
            )
            .lift([0.0, 0.7 * air, 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.55, 3.6, move |t| {
            let u = t / 0.55;
            let air = (u * std::f64::consts::PI).sin();
            let mut q = Pose::default();
            for i in 0..FACES {
                let lag = 0.15 * (i as f64 + 1.0);
                q.turn(
                    &format!("face_{i}"),
                    [
                        0.18 * (TAU * (u - lag)).sin(),
                        0.0,
                        0.08 * (TAU * (u - lag)).cos(),
                    ],
                );
            }
            q.lift([0.0, 0.9 * air, 0.0]);
            q
        }),
        // The column bends forward and the top face bites down at you.
        Posed::new("Attack", 1.0, 0.0, |t| {
            let u = t / 1.0;
            let back = hump(u, 0.0, 0.3, 0.35, 0.5);
            let bend = hump(u, 0.35, 0.55, 0.65, 1.0);
            let mut q = Pose::default();
            for i in 0..FACES {
                q.turn(&format!("face_{i}"), [-0.12 * back + 0.28 * bend, 0.0, 0.0]);
            }
            q
        }),
    ]
}

fn inverted() -> Vec<Posed> {
    // The legs above, kicking slowly like an upturned insect's.
    let kick = |q: &mut Pose, t: f64, k: f64| {
        q.turn(
            "leg_l",
            [0.3 * k * wave(t, 0.6, 0.0), 0.0, -0.15 * k * wave(t, 0.4, 0.0)],
        )
        .turn("leg_1_l", [-0.5 * k * wave(t, 0.6, 1.0).max(0.0), 0.0, 0.0])
        .turn(
            "leg_r",
            [0.3 * k * wave(t, 0.6, 2.0), 0.0, 0.15 * k * wave(t, 0.4, 1.5)],
        )
        .turn("leg_1_r", [-0.5 * k * wave(t, 0.6, 3.0).max(0.0), 0.0, 0.0]);
    };
    vec![
        Posed::new("Idle_Loop", 5.0, 0.0, move |t| {
            let mut q = Pose::default();
            kick(&mut q, t, 0.8);
            q.turn("head", [0.0, 0.5 * wave(t, 0.2, 0.0), 0.15 * wave(t, 0.13, 0.0)])
                .turn("body", [0.0, 0.0, 0.04 * wave(t, 0.2, 0.0)]);
            q
        }),
        Posed::new("Walk_Loop", 1.1, 2.0, move |t| {
            let ph = TAU * t / 1.1;
            let mut q = Pose::default();
            stride(&mut q, "arm", "l", 3, ph, 0.45);
            stride(&mut q, "arm", "r", 3, ph + std::f64::consts::PI, 0.45);
            kick(&mut q, t * 2.0, 1.0);
            q.turn("body", [0.0, 0.0, 0.1 * ph.sin()])
                .turn("head", [0.0, 0.2 * ph.sin(), 0.0])
                .lift([0.0, 0.06 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.6, 4.0, move |t| {
            let ph = TAU * t / 0.6;
            let mut q = Pose::default();
            stride(&mut q, "arm", "l", 3, ph, 0.7);
            stride(&mut q, "arm", "r", 3, ph + std::f64::consts::PI, 0.7);
            kick(&mut q, t * 3.0, 1.2);
            q.turn("body", [-0.2, 0.0, 0.12 * ph.sin()])
                .lift([0.0, 0.1 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        // Both legs swing over like a scorpion's tail and stamp down in front.
        Posed::new("Attack", 1.0, 0.0, |t| {
            let u = t / 1.0;
            let over = hump(u, 0.1, 0.45, 0.6, 0.95);
            let mut q = Pose::default();
            q.both("leg", [1.5 * over, 0.0, 0.0])
                .both("leg_1", [0.3 * over, 0.0, 0.0])
                .turn("body", [0.25 * over, 0.0, 0.0])
                .turn("head", [-0.3 * over, 0.0, 0.0]);
            q
        }),
    ]
}

fn neck() -> Vec<Posed> {
    // The neck snaking, a wave running down it, and the head sniffing side to side at the ground.
    let snake = |q: &mut Pose, t: f64, k: f64, f: f64| {
        for i in 0..NECK.len() {
            let lag = 0.6 * i as f64;
            q.turn(
                &format!("neck_{i}"),
                [0.05 * k * wave(t, f, -lag), 0.1 * k * wave(t, f * 0.5, -lag), 0.0],
            );
        }
        q.turn(
            "head",
            [0.1 * k * wave(t, f, 0.5), 0.35 * k * wave(t, f * 0.7, 0.0), 0.0],
        );
    };
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| {
            let mut q = Pose::default();
            snake(&mut q, t, 1.0, 0.25);
            q.turn("jaw", [0.1 + 0.1 * wave(t, 0.5, 0.0), 0.0, 0.0])
                .both("arm", [0.05 * wave(t, 0.25, 0.0), 0.0, 0.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.2, 2.2, move |t| {
            let ph = TAU * t / 1.2;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 3, ph, 0.45);
            stride(&mut q, "leg", "r", 3, ph + std::f64::consts::PI, 0.45);
            stride(&mut q, "arm", "l", 3, ph + std::f64::consts::PI, 0.25);
            stride(&mut q, "arm", "r", 3, ph, 0.25);
            snake(&mut q, t, 1.4, 1.0 / 1.2);
            q.lift([0.0, 0.06 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.7, 4.0, move |t| {
            let ph = TAU * t / 0.7;
            let mut q = Pose::default();
            stride(&mut q, "leg", "l", 3, ph, 0.7);
            stride(&mut q, "leg", "r", 3, ph + std::f64::consts::PI, 0.7);
            snake(&mut q, t, 2.0, 1.0 / 0.7);
            q.turn("body", [0.15, 0.0, 0.0])
                .lift([0.0, 0.1 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        // The neck rears up in an S and the head strikes down, jaw wide.
        Posed::new("Attack", 1.1, 0.0, |t| {
            let u = t / 1.1;
            let rear = hump(u, 0.0, 0.4, 0.5, 0.6);
            let strike = hump(u, 0.5, 0.62, 0.75, 1.0);
            let mut q = Pose::default();
            for i in 0..NECK.len() {
                let up = if i < 3 { -0.3 } else { -0.15 };
                q.turn(&format!("neck_{i}"), [up * rear + 0.12 * strike, 0.0, 0.0]);
            }
            q.turn("head", [-0.6 * rear + 0.5 * strike, 0.0, 0.0])
                .turn("jaw", [0.9 * hump(u, 0.35, 0.55, 0.7, 0.85), 0.0, 0.0]);
            q
        }),
    ]
}

fn wheel() -> Vec<Posed> {
    // The arms flexing as if each grip shifts.
    let flex = |q: &mut Pose, t: f64, k: f64| {
        for i in 0..ARMS {
            q.turn(
                &format!("elbow_{i}"),
                [0.12 * k * wave(t, 1.3, i as f64 * 0.9), 0.0, 0.0],
            );
        }
    };
    let step = TAU / ARMS as f64;
    vec![
        Posed::new("Idle_Loop", 3.0, 0.0, move |t| {
            let mut q = Pose::default();
            flex(&mut q, t, 1.0);
            q.turn(
                "body",
                [
                    0.12 * wave(t, 1.0 / 3.0, 0.0),
                    0.0,
                    0.03 * wave(t, 2.0 / 3.0, 0.0),
                ],
            )
            .turn("eye", [0.0, 0.4 * wave(t, 1.0 / 3.0, 1.0), 0.0]);
            q
        }),
        // One arm's turn of the wheel each loop, so it rolls on seamlessly.
        Posed::new("Walk_Loop", 0.7, WHEEL_R * step / 0.7, move |t| {
            let mut q = Pose::default();
            flex(&mut q, t * 2.0, 1.0);
            q.turn("body", [step * t / 0.7, 0.0, 0.03 * wave(t, 1.0 / 0.7, 0.0)])
                .lift([0.0, 0.04 * wave(t, 2.0 / 0.7, 0.0), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.35, WHEEL_R * step / 0.35, move |t| {
            let mut q = Pose::default();
            flex(&mut q, t * 3.0, 0.6);
            q.turn("body", [step * t / 0.35, 0.0, 0.0]).lift([
                0.0,
                0.06 * wave(t, 2.0 / 0.35, 0.0).abs(),
                0.0,
            ]);
            q
        }),
        // Rocks back, then rolls hard forward over you and back.
        Posed::new("Attack", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let back = hump(u, 0.0, 0.25, 0.3, 0.4);
            let roll = hump(u, 0.3, 0.5, 0.6, 1.0);
            let mut q = Pose::default();
            flex(&mut q, t * 4.0, 1.5);
            q.turn("body", [-0.4 * back + 1.2 * roll, 0.0, 0.0]).lift([
                0.0,
                0.25 * roll,
                WHEEL_R * 1.2 * roll - 0.4 * back,
            ]);
            q
        }),
    ]
}

fn heads() -> Vec<Posed> {
    let crawl = |q: &mut Pose, t: f64, f: f64, amount: f64| {
        for k in 0..HEADS {
            let ph = TAU * t * f - 0.9 * k as f64;
            scuttle(q, &format!("arm_{k}"), ph, amount);
            q.turn(
                &format!("seg_{k}"),
                [0.0, 0.06 * (ph * 0.5).sin(), 0.05 * (ph * 0.5).cos()],
            );
        }
    };
    vec![
        // Still, but for heads twitching round one at a time and fingers drumming.
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| {
            let mut q = Pose::default();
            for k in 0..HEADS {
                let u = (t / 4.0 + 0.17 * k as f64).fract();
                let twitch = hump(u, 0.3, 0.33, 0.6, 0.65);
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                q.turn(
                    &format!("seg_{k}"),
                    [0.0, 0.18 * side * twitch, 0.1 * side * twitch],
                );
                let tap = 0.12 * hump((t * 1.3 + 0.21 * k as f64).fract(), 0.0, 0.06, 0.1, 0.2);
                q.turn(&format!("arm_{k}_l"), [0.0, 0.0, tap]);
                q.turn(&format!("arm_{k}_r"), [0.0, 0.0, -tap]);
            }
            q
        }),
        Posed::new("Walk_Loop", 1.0, 2.0, move |t| {
            let mut q = Pose::default();
            crawl(&mut q, t, 1.0, 0.35);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.5, 4.5, move |t| {
            let mut q = Pose::default();
            crawl(&mut q, t, 2.0, 0.45);
            q
        }),
        // The front rears, its first arms reach out to grab, and it lunges.
        Posed::new("Attack", 0.9, 0.0, |t| {
            let u = t / 0.9;
            let rear = hump(u, 0.0, 0.35, 0.45, 0.6);
            let grab = hump(u, 0.4, 0.55, 0.65, 0.95);
            let mut q = Pose::default();
            q.turn("body", [-0.5 * rear + 0.2 * grab, 0.0, 0.0])
                .turn("seg_1", [0.25 * rear, 0.0, 0.0])
                .turn("arm_0_l", [0.0, -0.9 * rear - 0.3 * grab, 0.7 * rear])
                .turn("arm_0_r", [0.0, 0.9 * rear + 0.3 * grab, -0.7 * rear])
                .turn("arm_0_1_l", [0.0, -0.6 * grab, 0.0])
                .turn("arm_0_1_r", [0.0, 0.6 * grab, 0.0])
                .lift([0.0, 0.1 * rear, 0.4 * grab]);
            q
        }),
    ]
}

fn puppet() -> Vec<Posed> {
    // Dangling: limbs swinging loosely, lagging the body, the head lolling.
    let dangle = |q: &mut Pose, t: f64, k: f64| {
        q.turn(
            "head",
            [
                0.45 + 0.1 * k * wave(t, 0.5, 0.0),
                0.0,
                0.3 * k * wave(t, 0.3, 0.0),
            ],
        )
        .turn(
            "arm_l",
            [0.1 * k * wave(t, 0.7, 0.4), 0.0, 0.08 * k * wave(t, 0.5, 0.0)],
        )
        .turn(
            "arm_r",
            [0.1 * k * wave(t, 0.7, 1.4), 0.0, -0.08 * k * wave(t, 0.5, 1.0)],
        )
        .turn(
            "arm_1_l",
            [-0.15 - 0.1 * k * wave(t, 0.9, 0.0).max(0.0), 0.0, 0.0],
        )
        .turn(
            "arm_1_r",
            [-0.15 - 0.1 * k * wave(t, 0.9, 1.0).max(0.0), 0.0, 0.0],
        )
        .turn("leg_l", [0.12 * k * wave(t, 0.6, 0.0), 0.0, 0.0])
        .turn("leg_r", [0.12 * k * wave(t, 0.6, 2.0), 0.0, 0.0])
        .turn("leg_1_l", [0.2 + 0.1 * k * wave(t, 0.6, 1.0), 0.0, 0.0])
        .turn("leg_1_r", [0.2 + 0.1 * k * wave(t, 0.6, 3.0), 0.0, 0.0]);
    };
    vec![
        // Hanging, swaying, until it twitches all at once.
        Posed::new("Idle_Loop", 5.0, 0.0, move |t| {
            let mut q = Pose::default();
            let jerk = hump(t / 5.0, 0.6, 0.62, 0.66, 0.75);
            dangle(&mut q, t, 1.0 + 3.0 * jerk);
            q.turn(
                "bar",
                [
                    0.04 * wave(t, 0.2, 0.0),
                    0.1 * wave(t, 0.15, 0.0),
                    0.05 * wave(t, 0.3, 0.0) + 0.2 * jerk,
                ],
            )
            .turn(
                "body",
                [
                    0.05 * wave(t, 0.2, 0.0),
                    0.2 * wave(t, 0.1, 0.0),
                    0.04 * wave(t, 0.4, 1.0),
                ],
            )
            .lift([0.0, 0.2 * jerk, 0.0]);
            q
        }),
        // Jerked along a step at a time, the feet dragging.
        Posed::new("Walk_Loop", 1.2, 2.0, move |t| {
            let u = t / 1.2;
            let mut q = Pose::default();
            let yank = |p: f64| hump((u + p).fract(), 0.0, 0.08, 0.15, 0.45);
            dangle(&mut q, t, 1.5);
            q.turn("leg_l", [-0.6 * yank(0.0), 0.0, 0.0])
                .turn("leg_1_l", [0.7 * yank(0.0), 0.0, 0.0])
                .turn("leg_r", [-0.6 * yank(0.5), 0.0, 0.0])
                .turn("leg_1_r", [0.7 * yank(0.5), 0.0, 0.0])
                .turn("bar", [0.0, 0.0, 0.25 * (yank(0.0) - yank(0.5))])
                .turn("body", [0.1, 0.0, 0.12 * (yank(0.0) - yank(0.5))])
                .lift([0.0, 0.25 * (yank(0.0) + yank(0.5)), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.7, 3.6, move |t| {
            let u = t / 0.7;
            let mut q = Pose::default();
            let yank = |p: f64| hump((u + p).fract(), 0.0, 0.08, 0.15, 0.45);
            dangle(&mut q, t * 2.0, 2.0);
            q.turn("leg_l", [-0.9 * yank(0.0), 0.0, 0.0])
                .turn("leg_r", [-0.9 * yank(0.5), 0.0, 0.0])
                .turn("body", [0.25, 0.0, 0.15 * (yank(0.0) - yank(0.5))])
                .turn("bar", [0.25, 0.0, 0.0])
                .lift([0.0, 0.4 * (yank(0.0) + yank(0.5)), 0.0]);
            q
        }),
        // The bar yanks up and the body flies at you, arms thrown out.
        Posed::new("Attack", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let up = hump(u, 0.0, 0.25, 0.3, 0.5);
            let fling = hump(u, 0.3, 0.42, 0.55, 0.95);
            let mut q = Pose::default();
            dangle(&mut q, t, 1.0);
            q.turn("bar", [-0.3 * up + 0.5 * fling, 0.0, 0.0])
                .both("arm", [-1.8 * fling, 0.0, 0.3 * fling])
                .turn("head", [-0.4 * fling, 0.0, 0.0])
                .lift([0.0, 0.6 * up, 0.9 * fling]);
            q
        }),
        // The hands let go: it drops in a heap, and they fade up and away.
        Posed::new("Death", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let fall = ease(u / 0.3);
            let mut q = Pose::default();
            q.turn("body", [0.9 * fall, 0.0, 0.3 * fall])
                .turn("head", [0.8 * fall, 0.0, 0.3 * fall])
                .both("leg", [-1.4 * fall, 0.0, 0.2 * fall])
                .both("leg_1", [1.4 * fall, 0.0, 0.0])
                .both("arm", [-0.4 * fall, 0.0, 0.6 * fall])
                .turn(
                    "bar",
                    [0.6 * ease((u - 0.2) / 0.6), 0.0, 0.4 * ease((u - 0.2) / 0.6)],
                )
                .lift([0.0, -2.3 * fall, 0.2 * fall]);
            q
        }),
    ]
}

fn ears() -> Vec<Posed> {
    let flap = |q: &mut Pose, t: f64, f: f64, amount: f64, tilt: f64| {
        let a = amount * wave(t, f, 0.0) + 0.1;
        q.both("ear", [0.0, 0.2 * amount * wave(t, f, 1.2), a]);
        q.turn("body", [tilt, 0.0, 0.0])
            .lift([0.0, -0.12 * wave(t, f, 0.5), 0.0]);
    };
    vec![
        Posed::new("Idle_Loop", 0.5, 0.0, move |t| {
            let mut q = Pose::default();
            flap(&mut q, t, 2.0, 0.55, 0.0);
            q
        }),
        Posed::new("Walk_Loop", 0.4, 3.0, move |t| {
            let mut q = Pose::default();
            flap(&mut q, t, 2.5, 0.65, 0.25);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.3, 6.0, move |t| {
            let mut q = Pose::default();
            flap(&mut q, t, 3.33, 0.75, 0.45);
            q
        }),
        // The ears swing forward, cupped round you, and it dives.
        Posed::new("Attack", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let cup = hump(u, 0.1, 0.4, 0.6, 0.9);
            let mut q = Pose::default();
            flap(&mut q, t, 2.0, 0.5 * (1.0 - cup), 0.5 * cup);
            q.both("ear", [0.0, -0.9 * cup, 0.2])
                .lift([0.0, -0.8 * cup, 0.7 * cup]);
            q
        }),
        // It folds its ears and tumbles to the ground.
        Posed::new("Death", 1.6, 0.0, |t| {
            let u = t / 1.6;
            let fall = ease(u / 0.6);
            let mut q = Pose::default();
            q.both("ear", [0.0, 0.0, -fall + 0.3 * hump(u, 0.0, 0.1, 0.2, 0.4)])
                .turn("body", [1.4 * fall, 0.0, 0.6 * fall])
                .lift([0.0, -4.35 * fall, 0.0]);
            q
        }),
    ]
}

fn twins() -> Vec<Posed> {
    let argue = |q: &mut Pose, t: f64, k: f64| {
        // Each turns to snap at the other over its shoulder, by turns.
        let a = wave(t, 0.4, 0.0);
        q.turn("head_f", [0.0, k * 0.9 * a.max(0.0), 0.1 * k * a])
            .turn("head_b", [0.0, k * 0.9 * (-a).max(0.0), -0.1 * k * a])
            .turn("chest_f", [0.0, 0.25 * k * a, 0.0])
            .turn("chest_b", [0.0, -0.25 * k * a, 0.0])
            .turn("arm_f_l", [-0.4 * k * a.max(0.0), 0.0, 0.3 * k * a.max(0.0)])
            .turn(
                "arm_b_r",
                [-0.4 * k * (-a).max(0.0), 0.0, -0.3 * k * (-a).max(0.0)],
            );
    };
    let walk = |q: &mut Pose, ph: f64, amount: f64| {
        use std::f64::consts::PI;
        stride(q, "leg_f", "l", 3, ph, amount);
        stride(q, "leg_f", "r", 3, ph + PI, amount);
        // The back legs walk backward, their feet going the other way.
        for (side, p) in [("l", 0.0), ("r", PI)] {
            let swing = (ph + p + PI).sin();
            let lift = (-(ph + p + PI).cos()).max(0.0);
            q.turn(
                &format!("leg_b_{side}"),
                [-amount * swing + 0.25 * amount * lift, 0.0, 0.0],
            );
            q.turn(&format!("leg_b_1_{side}"), [-0.9 * amount * lift, 0.0, 0.0]);
        }
    };
    vec![
        Posed::new("Idle_Loop", 5.0, 0.0, move |t| {
            let mut q = Pose::default();
            argue(&mut q, t, 1.0);
            q
        }),
        Posed::new("Walk_Loop", 1.1, 2.0, move |t| {
            let ph = TAU * t / 1.1;
            let mut q = Pose::default();
            walk(&mut q, ph, 0.4);
            argue(&mut q, t, 0.6);
            q.turn("body", [0.0, 0.12 * ph.sin(), 0.08 * ph.sin()])
                .lift([0.0, 0.05 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        Posed::new("Run_Fwd_Loop", 0.65, 3.8, move |t| {
            let ph = TAU * t / 0.65;
            let mut q = Pose::default();
            walk(&mut q, ph, 0.6);
            argue(&mut q, t * 2.0, 0.6);
            q.turn("body", [0.0, 0.15 * ph.sin(), 0.1 * ph.sin()])
                .lift([0.0, 0.08 * (2.0 * ph).cos(), 0.0]);
            q
        }),
        // The back one swings round to face you too, and both strike.
        Posed::new("Attack", 1.1, 0.0, |t| {
            let u = t / 1.1;
            let turn = hump(u, 0.0, 0.3, 0.6, 0.9);
            let hit = hump(u, 0.35, 0.5, 0.6, 0.85);
            let mut q = Pose::default();
            q.turn("chest_b", [0.0, 1.2 * turn, 0.0])
                .turn("head_b", [0.0, 1.4 * turn, 0.0])
                .turn("chest_f", [0.25 * hit, -0.2 * turn, 0.0])
                .both("arm_f", [-1.6 * hit, 0.0, 0.2 * hit])
                .turn("arm_b_l", [1.2 * hit, 0.0, 0.5 * hit]);
            q
        }),
    ]
}

/// The clip for each creature role.
pub fn roles(_look: &Look, _bodies: &Bodies) -> Roles {
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", Some("Walk_Loop")),
        ("attack", Some("Attack")),
        ("bigAttack", Some("Attack")),
        ("cast", Some("Attack")),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Attack")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_shaugs_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["shaug"]);
}

#[cfg(test)]
#[test]
fn every_shaug_kind_is_its_own() {
    let kinds: Vec<Kind> = KINDS.iter().map(|n| Kind::of(n)).collect();
    for (i, k) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(k), "{} is another kind", KINDS[i]);
    }
}
