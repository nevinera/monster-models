//! Elementals of many body plans, not just the person shape: a core with coals in orbit,
//! a waterspout, a magma serpent, a cairn, a crystal spider, an empty suit of armour full of
//! wind, a candle, an ooze, an ember hound, a storm cloud on lightning legs, a cluster of bubbles
//! and a cresting wave. The body's shape names the plan by `kind` and may name the element its
//! faces wear by `element`.
//!
//! Shapes are in each kind's own feet, scaled so its top is at the look's height. Each faces
//! +z, its left toward +x.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::paint::Painter;
use super::shaug::{scuttle, stride, wave};
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored, shape_of};

const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "mouth", "eyes", "eyeWhites", "dark", "teeth"],
)];

/// The kinds of elemental.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A glowing core with coals circling it on tilted rings.
    Orbit,
    /// A twisting column, foam at its foot and spray at its top.
    Spout,
    /// A rearing serpent of crust, glowing in its seams.
    Serpent,
    /// A stack of balanced stones with floating fists.
    Cairn,
    /// A split geode on crystal legs.
    Spider,
    /// An empty suit of armour with a wind spiralling inside.
    Shell,
    /// A pillar of wax with a flame for a head.
    Candle,
    /// A slumping heap with stones in it and eyes on stalks.
    Ooze,
    /// A four-legged beast with a flame mane.
    Hound,
    /// A storm cloud on lightning legs, rain hanging under it.
    Cloud,
    /// A cluster of bubbles with one great eye.
    Bubbles,
    /// A curling wall of water with eyes under its curl.
    Wave,
}

/// Each kind's name, as a body's shape gives it.
pub const KINDS: [&str; 12] = [
    "orbit", "spout", "serpent", "cairn", "spider", "shell", "candle", "ooze", "hound", "cloud", "bubbles",
    "wave",
];

impl Kind {
    fn of(name: &str) -> Kind {
        match name {
            "spout" => Kind::Spout,
            "serpent" => Kind::Serpent,
            "cairn" => Kind::Cairn,
            "spider" => Kind::Spider,
            "shell" => Kind::Shell,
            "candle" => Kind::Candle,
            "ooze" => Kind::Ooze,
            "hound" => Kind::Hound,
            "cloud" => Kind::Cloud,
            "bubbles" => Kind::Bubbles,
            "wave" => Kind::Wave,
            _ => Kind::Orbit,
        }
    }

    pub fn top(self) -> f64 {
        match self {
            Kind::Orbit => 4.6,
            Kind::Spout => 6.6,
            Kind::Serpent => 4.3,
            Kind::Cairn => 4.6,
            Kind::Spider => 3.0,
            Kind::Shell => 6.2,
            Kind::Candle => 5.4,
            Kind::Ooze => 2.6,
            Kind::Hound => 3.4,
            Kind::Cloud => 7.6,
            Kind::Bubbles => 5.2,
            Kind::Wave => 3.6,
        }
    }

    /// The element its faces wear by default.
    pub fn element(self) -> &'static str {
        match self {
            Kind::Orbit | Kind::Candle | Kind::Hound => "fire",
            Kind::Spout | Kind::Wave | Kind::Bubbles => "water",
            Kind::Serpent => "molten",
            Kind::Cairn | Kind::Ooze | Kind::Spider => "stone",
            Kind::Shell | Kind::Cloud => "air",
        }
    }
}

/// Whether a look's element glows: its shape's `glow`, or else whether it's a fire.
pub fn glows(look: &Look, bodies: &Bodies, element: &str) -> bool {
    let shape = shape_of(bodies, &look.body, &["ite"], "");
    match shape
        .as_ref()
        .and_then(|s| s.get("glow"))
        .and_then(|v| v.as_bool())
    {
        Some(g) => g,
        None => matches!(element, "fire" | "molten" | "flame"),
    }
}

pub fn kind_of(look: &Look, bodies: &Bodies) -> (Kind, String) {
    let shape = shape_of(bodies, &look.body, &["ite"], "");
    let kind = Kind::of(shape.as_ref().and_then(|s| s.text("kind")).unwrap_or("orbit"));
    let element = shape
        .as_ref()
        .and_then(|s| s.text("element"))
        .unwrap_or(kind.element())
        .to_string();
    (kind, element)
}

/// The orbit's rings, and how many chunks ride each.
pub const RINGS: usize = 3;
/// The spout's column bones.
pub const COLUMN: usize = 6;
/// The serpent's points from tail tip to head, and where its body bone sits among them.
pub const SERPENT: [[f64; 3]; 9] = [
    [0.0, 0.3, -3.2],
    [0.55, 0.35, -2.5],
    [0.25, 0.4, -1.7],
    [-0.4, 0.45, -1.0],
    [0.0, 0.6, -0.25],
    [0.0, 1.5, 0.25],
    [0.0, 2.55, 0.3],
    [0.0, 3.4, 0.75],
    [0.0, 3.55, 1.45],
];
pub const SERPENT_BASE: usize = 4;
/// The cairn's stones: each one's middle height and half sizes.
pub const STONES: [(f64, f64, f64); 5] = [
    (0.55, 0.9, 0.42),
    (1.38, 0.78, 0.4),
    (2.15, 0.66, 0.36),
    (2.85, 0.55, 0.33),
    (3.5, 0.45, 0.3),
];
/// The ooze's pseudopods.
pub const PODS: usize = 4;
/// The bubbles: each one's middle and radius.
pub const BUBBLES: [([f64; 3], f64); 7] = [
    ([0.0, 3.3, 0.0], 0.95),
    ([0.95, 3.9, -0.2], 0.55),
    ([-0.9, 2.7, 0.1], 0.6),
    ([0.7, 2.4, 0.35], 0.45),
    ([-0.55, 4.25, -0.3], 0.5),
    ([0.25, 4.6, 0.25], 0.32),
    ([-1.35, 3.6, -0.1], 0.35),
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

pub fn joints(kind: Kind) -> Vec<Joint> {
    let mut j = vec![joint("root", None, [0.0, 0.0, 0.0])];
    let mut base = |at: [f64; 3]| {
        j.push(joint("pelvis", Some("root"), at));
        j.push(joint("body", Some("pelvis"), at));
    };
    match kind {
        Kind::Orbit => base([0.0, 2.8, 0.0]),
        Kind::Spout => base([0.0, 0.1, 0.0]),
        Kind::Serpent => base(SERPENT[SERPENT_BASE]),
        Kind::Cairn => base([0.0, 0.55, 0.0]),
        Kind::Spider => base([0.0, 1.5, 0.0]),
        Kind::Shell => base([0.0, 3.2, 0.0]),
        Kind::Candle => base([0.0, 0.2, 0.0]),
        Kind::Ooze => base([0.0, 0.8, 0.0]),
        Kind::Hound => base([0.0, 1.85, -0.7]),
        Kind::Cloud => base([0.0, 6.2, 0.0]),
        Kind::Bubbles => base([0.0, 3.3, 0.0]),
        Kind::Wave => base([0.0, 0.3, 0.0]),
    }
    match kind {
        Kind::Orbit => {
            for i in 0..RINGS {
                j.push(joint(format!("ring_{i}"), Some("body"), [0.0, 2.8, 0.0]));
            }
        }
        Kind::Spout => {
            let mut prev = "body".to_string();
            for k in 0..COLUMN {
                let n = format!("col_{k}");
                j.push(joint(n.clone(), Some(&prev), [0.0, 0.1 + 1.05 * k as f64, 0.0]));
                prev = n;
            }
        }
        Kind::Serpent => {
            let mut prev = "body".to_string();
            for (i, p) in SERPENT[SERPENT_BASE + 1..].iter().enumerate() {
                let n = format!("neck_{i}");
                j.push(joint(n.clone(), Some(&prev), *p));
                prev = n;
            }
            j.push(joint("jaw", Some(&prev), [0.0, 3.45, 1.5]));
            let mut prev = "body".to_string();
            for (i, p) in SERPENT[..SERPENT_BASE].iter().rev().enumerate() {
                let n = format!("tail_{i}");
                j.push(joint(n.clone(), Some(&prev), *p));
                prev = n;
            }
        }
        Kind::Cairn => {
            let mut prev = "body".to_string();
            for (k, (y, _, _)) in STONES.iter().enumerate() {
                let n = format!("stone_{k}");
                j.push(joint(n.clone(), Some(&prev), [0.0, *y, 0.0]));
                prev = n;
            }
            j.push(joint("hand_l", Some("stone_2"), [1.35, 2.0, 0.1]));
            j.push(joint("foot_l", Some("pelvis"), [0.5, 0.15, 0.1]));
        }
        Kind::Spider => {
            for k in 0..3 {
                let z = 0.55 - 0.55 * k as f64;
                leg(
                    &mut j,
                    &format!("leg_{k}"),
                    "body",
                    &[[0.45, 1.5, z], [1.3, 2.35, z * 1.25], [1.9, 0.05, z * 1.6]],
                );
            }
        }
        Kind::Shell => {
            j.push(joint("helm", Some("body"), [0.0, 5.3, 0.0]));
            j.push(joint("wind", Some("pelvis"), [0.0, 3.2, 0.0]));
            j.push(joint("gauntlet_l", Some("body"), [0.95, 3.1, 0.2]));
            j.push(joint("greave_l", Some("pelvis"), [0.32, 1.3, 0.0]));
        }
        Kind::Candle => {
            j.push(joint("flame", Some("body"), [0.0, 3.55, 0.0]));
            j.push(joint("arm_l", Some("body"), [0.72, 2.5, 0.0]));
        }
        Kind::Ooze => {
            for i in 0..PODS {
                let a = TAU * (i as f64 + 0.5) / PODS as f64;
                j.push(joint(
                    format!("pod_{i}"),
                    Some("body"),
                    [0.9 * a.sin(), 0.5, 0.9 * a.cos()],
                ));
            }
            j.push(joint("eyes", Some("body"), [0.0, 2.0, 0.3]));
        }
        Kind::Hound => {
            j.push(joint("chest", Some("pelvis"), [0.0, 1.95, 0.5]));
            j.push(joint("head", Some("chest"), [0.0, 2.55, 1.25]));
            j.push(joint("jaw", Some("head"), [0.0, 2.4, 1.5]));
            leg(
                &mut j,
                "front",
                "chest",
                &[[0.35, 1.7, 0.55], [0.38, 0.95, 0.65], [0.38, 0.1, 0.6]],
            );
            leg(
                &mut j,
                "back",
                "pelvis",
                &[[0.35, 1.7, -0.8], [0.38, 0.95, -1.05], [0.38, 0.1, -0.85]],
            );
            j.push(joint("tail", Some("pelvis"), [0.0, 2.05, -1.2]));
        }
        Kind::Cloud => {
            leg(
                &mut j,
                "leg",
                "pelvis",
                &[
                    [0.6, 5.5, 0.0],
                    [1.05, 3.7, 0.35],
                    [0.55, 1.9, -0.2],
                    [0.85, 0.05, 0.1],
                ],
            );
        }
        Kind::Bubbles => {
            for (i, (p, _)) in BUBBLES.iter().enumerate() {
                j.push(joint(format!("bub_{i}"), Some("body"), *p));
            }
        }
        Kind::Wave => {
            j.push(joint("crest", Some("body"), [0.0, 1.8, -0.2]));
            j.push(joint("lip", Some("crest"), [0.0, 3.0, 0.45]));
        }
    }
    j
}

pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let (kind, element) = kind_of(look, bodies);
    let canonical = mirrored(&joints(kind), 1.0);
    let s = look.height / kind.top();
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    let glow = glows(look, bodies, &element);
    Some(crate::frames::beast::ite::mesh(
        kind,
        &element,
        glow,
        look.build as f32,
        s,
        &painter,
        &canonical,
    ))
}

pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let (kind, _) = kind_of(look, bodies);
    let mut out = match kind {
        Kind::Orbit => orbit(),
        Kind::Spout => spout(),
        Kind::Serpent => serpent(),
        Kind::Cairn => cairn(),
        Kind::Spider => spider(),
        Kind::Shell => shell(),
        Kind::Candle => candle(),
        Kind::Ooze => ooze(),
        Kind::Hound => hound(),
        Kind::Cloud => cloud(),
        Kind::Bubbles => bubbles(),
        Kind::Wave => wave_clips(),
    };
    out.push(Posed::new("Hit", 0.5, 0.0, |t| {
        let k = hump(t / 0.5, 0.0, 0.12, 0.3, 1.0);
        let mut q = Pose::default();
        q.turn("pelvis", [-0.3 * k, 0.12 * k, 0.08 * k])
            .stretch("body", [1.0 + 0.08 * k, 1.0 - 0.1 * k, 1.0 + 0.08 * k])
            .lift([0.0, 0.0, -0.15 * k]);
        q
    }));
    if !out.iter().any(|p| p.name == "Death") {
        // It sinks and slumps into a heap: an element going out.
        out.push(Posed::new("Death", 2.0, 0.0, |t| {
            let u = t / 2.0;
            let fall = ease(u / 0.7);
            let mut q = Pose::default();
            q.stretch("body", [1.0 + 0.5 * fall, 1.0 - 0.85 * fall, 1.0 + 0.5 * fall])
                .turn("pelvis", [0.1 * fall, 0.0, 0.15 * fall]);
            q
        }));
    }
    out
}

/// The four clips most kinds share: idle, walk and run by one pose function at a speed, and
/// an attack.
fn basic(
    pose: impl Fn(f64, f64) -> Pose + Copy + 'static,
    speeds: (f64, f64),
    attack: impl Fn(f64) -> Pose + 'static,
) -> Vec<Posed> {
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| pose(t, 0.0)),
        Posed::new("Walk_Loop", 1.0, speeds.0, move |t| pose(t, 1.0)),
        Posed::new("Run_Fwd_Loop", 0.5, speeds.1, move |t| pose(t * 2.0, 2.0)),
        Posed::new("Attack", 1.0, 0.0, attack),
    ]
}

fn orbit() -> Vec<Posed> {
    let spin = |q: &mut Pose, t: f64, k: f64| {
        for i in 0..RINGS {
            let tilt = [0.35, -0.6, 1.1][i];
            let rate = [0.5, -0.7, 0.35][i] * (1.0 + k);
            q.turn(&format!("ring_{i}"), [tilt, TAU * rate * t, 0.3 * i as f64]);
        }
    };
    basic(
        move |t, k| {
            let mut q = Pose::default();
            spin(&mut q, t, k);
            let pulse = 1.0 + 0.06 * wave(t, 1.0, 0.0);
            q.stretch("body", [pulse, pulse, pulse])
                .turn("body", [0.15 * k, 0.0, 0.0])
                .lift([0.0, 0.12 * wave(t, 0.5, 0.0), 0.0]);
            q
        },
        (2.4, 5.0),
        move |t| {
            let u = t;
            let flare = hump(u, 0.1, 0.4, 0.5, 0.9);
            let mut q = Pose::default();
            spin(&mut q, t, 3.0);
            let g = 1.0 + 0.4 * flare;
            q.stretch("body", [g, g, g]).lift([0.0, 0.2 * flare, 0.4 * flare]);
            q
        },
    )
}

fn spout() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            for i in 0..COLUMN {
                let lag = 0.5 * i as f64;
                q.turn(
                    &format!("col_{i}"),
                    [
                        0.06 * wave(t, 0.5, -lag) + 0.04 * k,
                        0.9 * t * TAU * 0.25 / COLUMN as f64 * (i as f64 + 1.0),
                        0.07 * wave(t, 0.4, 1.0 - lag),
                    ],
                );
            }
            q
        },
        (2.5, 5.0),
        |t| {
            let lash = hump(t, 0.2, 0.45, 0.55, 0.9);
            let mut q = Pose::default();
            for i in 0..COLUMN {
                q.turn(
                    &format!("col_{i}"),
                    [0.12 * lash * (i as f64 / COLUMN as f64), 0.0, 0.0],
                );
            }
            q.stretch("body", [1.0 + 0.2 * lash, 1.0 + 0.1 * lash, 1.0 + 0.2 * lash]);
            q
        },
    )
}

fn serpent() -> Vec<Posed> {
    let slither = |q: &mut Pose, t: f64, f: f64, amount: f64| {
        for i in 0..SERPENT_BASE {
            q.turn(
                &format!("tail_{i}"),
                [0.0, amount * wave(t, f, -0.9 * i as f64), 0.0],
            );
        }
        for i in 0..SERPENT.len() - SERPENT_BASE - 1 {
            q.turn(
                &format!("neck_{i}"),
                [
                    0.04 * wave(t, f * 0.5, i as f64),
                    0.5 * amount * wave(t, f * 0.5, 1.0 + 0.6 * i as f64),
                    0.0,
                ],
            );
        }
    };
    basic(
        move |t, k| {
            let mut q = Pose::default();
            slither(
                &mut q,
                t,
                if k == 0.0 { 0.3 } else { 1.0 },
                if k == 0.0 { 0.12 } else { 0.3 },
            );
            q.turn("jaw", [0.1 + 0.1 * wave(t, 0.5, 0.0).max(0.0), 0.0, 0.0]);
            q
        },
        (2.2, 4.4),
        move |t| {
            let rear = hump(t, 0.0, 0.35, 0.45, 0.55);
            let strike = hump(t, 0.45, 0.58, 0.7, 1.0);
            let mut q = Pose::default();
            q.turn("neck_0", [-0.2 * rear + 0.2 * strike, 0.0, 0.0])
                .turn("neck_1", [-0.3 * rear + 0.35 * strike, 0.0, 0.0])
                .turn("neck_2", [-0.2 * rear + 0.3 * strike, 0.0, 0.0])
                .turn("jaw", [0.9 * hump(t, 0.3, 0.5, 0.65, 0.8), 0.0, 0.0]);
            q
        },
    )
}

fn cairn() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            let ph = TAU * t;
            for i in 0..STONES.len() {
                let lag = 0.45 * i as f64;
                let a = if k == 0.0 { 0.03 } else { 0.07 };
                q.turn(
                    &format!("stone_{i}"),
                    [
                        0.5 * a * (ph - lag).cos(),
                        0.05 * wave(t, 0.2, i as f64),
                        a * (ph - lag).sin(),
                    ],
                );
            }
            let step = if k == 0.0 { 0.0 } else { 0.35 };
            q.turn("foot_l", [-step * ph.sin(), 0.0, 0.0])
                .turn("foot_r", [step * ph.sin(), 0.0, 0.0])
                .turn("hand_l", [0.2 * wave(t, 0.5, 0.0), 0.0, 0.1 * wave(t, 0.4, 0.0)])
                .turn("hand_r", [0.2 * wave(t, 0.5, 2.0), 0.0, -0.1 * wave(t, 0.4, 1.0)])
                .lift([0.0, 0.08 * k * (2.0 * ph).cos().abs(), 0.0]);
            q
        },
        (1.4, 2.6),
        |t| {
            let up = hump(t, 0.0, 0.35, 0.4, 0.5);
            let slam = hump(t, 0.4, 0.5, 0.65, 0.95);
            let mut q = Pose::default();
            q.turn("hand_l", [-1.6 * up + 1.2 * slam, 0.0, 0.2 * up])
                .turn("hand_r", [-1.6 * up + 1.2 * slam, 0.0, -0.2 * up])
                .turn("stone_1", [-0.12 * up + 0.15 * slam, 0.0, 0.0]);
            q
        },
    )
}

fn spider() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            if k > 0.0 {
                for i in 0..3 {
                    let ph = TAU * t + if i % 2 == 0 { 0.0 } else { std::f64::consts::PI };
                    scuttle(&mut q, &format!("leg_{i}"), ph, 0.32);
                }
                q.lift([0.0, 0.05 * (2.0 * TAU * t).cos(), 0.0]);
            } else {
                q.turn("body", [0.03 * wave(t, 0.5, 0.0), 0.1 * wave(t, 0.25, 0.0), 0.0]);
            }
            q
        },
        (2.2, 4.6),
        |t| {
            let rear = hump(t, 0.0, 0.35, 0.45, 0.6);
            let stab = hump(t, 0.45, 0.55, 0.7, 1.0);
            let mut q = Pose::default();
            q.turn("body", [-0.4 * rear + 0.2 * stab, 0.0, 0.0])
                .turn("leg_0_l", [0.0, -0.5 * rear, 0.9 * rear - 0.3 * stab])
                .turn("leg_0_r", [0.0, 0.5 * rear, -0.9 * rear + 0.3 * stab]);
            q
        },
    )
}

fn shell() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            q.turn(
                "helm",
                [
                    0.05 * wave(t, 0.4, 0.0),
                    0.2 * wave(t, 0.2, 0.0),
                    0.04 * wave(t, 0.3, 1.0),
                ],
            )
            .turn(
                "gauntlet_l",
                [0.15 * wave(t, 0.5, 0.0), 0.0, 0.1 * wave(t, 0.35, 0.0)],
            )
            .turn(
                "gauntlet_r",
                [0.15 * wave(t, 0.5, 1.5), 0.0, -0.1 * wave(t, 0.35, 2.0)],
            )
            .turn("greave_l", [-0.25 * k * (TAU * t).sin(), 0.0, 0.0])
            .turn("greave_r", [0.25 * k * (TAU * t).sin(), 0.0, 0.0])
            .turn("wind", [0.0, TAU * t * 0.75, 0.0])
            .turn("body", [0.12 * k, 0.0, 0.03 * wave(t, 0.3, 0.0)])
            .lift([0.0, 0.15 * wave(t, 0.35, 0.0), 0.0]);
            q
        },
        (2.4, 4.8),
        |t| {
            let wind = hump(t, 0.0, 0.3, 0.35, 0.45);
            let swing = hump(t, 0.35, 0.5, 0.6, 0.95);
            let mut q = Pose::default();
            q.turn("gauntlet_r", [-1.2 * wind + 1.6 * swing, 0.3 * wind, -0.4 * wind])
                .turn("body", [0.2 * swing, -0.3 * wind + 0.3 * swing, 0.0])
                .turn("wind", [0.0, TAU * t * 2.0, 0.0]);
            q
        },
    )
}

fn candle() -> Vec<Posed> {
    let flicker = |q: &mut Pose, t: f64, k: f64| {
        let f = 1.0 + 0.12 * wave(t, 3.1, 0.0) * wave(t, 1.7, 1.0) + 0.1 * k;
        q.stretch("flame", [1.0 - 0.05 * (f - 1.0), f, 1.0 - 0.05 * (f - 1.0)])
            .turn(
                "flame",
                [0.08 * wave(t, 1.3, 0.0) - 0.25 * k, 0.0, 0.1 * wave(t, 0.9, 1.0)],
            );
    };
    basic(
        move |t, k| {
            let mut q = Pose::default();
            flicker(&mut q, t, k);
            q.turn("body", [0.06 * k, 0.0, 0.04 * k * (TAU * t).sin()])
                .both("arm", [0.1 * wave(t, 0.5, 0.0), 0.0, 0.05 * wave(t, 0.3, 0.0)])
                .lift([0.0, 0.04 * k * (2.0 * TAU * t).cos().abs(), 0.0]);
            q
        },
        (1.2, 2.2),
        move |t| {
            let flare = hump(t, 0.2, 0.45, 0.55, 0.9);
            let mut q = Pose::default();
            flicker(&mut q, t, 0.0);
            q.stretch("flame", [1.0 + 0.5 * flare, 1.0 + 0.9 * flare, 1.0 + 0.5 * flare])
                .turn("flame", [0.6 * flare, 0.0, 0.0])
                .turn("body", [0.2 * flare, 0.0, 0.0]);
            q
        },
    )
}

fn ooze() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            let ph = TAU * t;
            let surge = (ph).sin();
            q.stretch(
                "body",
                [1.0 - 0.05 * surge * k, 1.0 + 0.06 * surge, 1.0 + 0.12 * surge * k],
            )
            .turn("eyes", [0.0, 0.4 * wave(t, 0.25, 0.0), 0.1 * wave(t, 0.4, 0.0)]);
            for i in 0..PODS {
                q.turn(
                    &format!("pod_{i}"),
                    [
                        0.15 * wave(t, 0.5 + 0.5 * k, i as f64 * 1.6),
                        0.1 * wave(t, 0.4, i as f64),
                        0.0,
                    ],
                );
            }
            q
        },
        (1.0, 2.0),
        |t| {
            let reach = hump(t, 0.2, 0.45, 0.6, 0.95);
            let mut q = Pose::default();
            q.stretch("body", [1.0 - 0.1 * reach, 1.0 + 0.3 * reach, 1.0 + 0.2 * reach])
                .turn("pod_0", [-0.6 * reach, 0.0, 0.0])
                .turn("pod_3", [-0.6 * reach, 0.0, 0.0])
                .lift([0.0, 0.0, 0.4 * reach]);
            q
        },
    )
}

fn hound() -> Vec<Posed> {
    use std::f64::consts::PI;
    basic(
        |t, k| {
            let mut q = Pose::default();
            let ph = TAU * t;
            if k > 0.0 {
                stride(&mut q, "front", "l", 3, ph, 0.45);
                stride(&mut q, "front", "r", 3, ph + PI, 0.45);
                stride(&mut q, "back", "l", 3, ph + PI, 0.45);
                stride(&mut q, "back", "r", 3, ph, 0.45);
                q.lift([0.0, 0.06 * (2.0 * ph).cos(), 0.0]);
            }
            q.turn("head", [0.05 * wave(t, 0.5, 0.0), 0.15 * wave(t, 0.25, 0.0), 0.0])
                .turn("tail", [0.2 * wave(t, 1.0, 0.0), 0.3 * wave(t, 0.7, 0.0), 0.0])
                .turn(
                    "jaw",
                    [0.15 + 0.1 * wave(t, 2.0, 0.0).max(0.0) * (1.0 + k), 0.0, 0.0],
                );
            q
        },
        (4.0, 8.0),
        |t| {
            let lunge = hump(t, 0.2, 0.45, 0.55, 0.9);
            let mut q = Pose::default();
            q.turn("chest", [-0.2 * lunge, 0.0, 0.0])
                .turn("head", [0.3 * lunge, 0.0, 0.0])
                .turn("jaw", [0.8 * hump(t, 0.15, 0.4, 0.5, 0.6), 0.0, 0.0])
                .both("front", [-0.6 * lunge, 0.0, 0.0])
                .lift([0.0, 0.3 * lunge, 0.8 * lunge]);
            q
        },
    )
}

fn cloud() -> Vec<Posed> {
    use std::f64::consts::PI;
    basic(
        |t, k| {
            let mut q = Pose::default();
            let ph = TAU * t;
            // The lightning legs flicker as they stride.
            let jit = |p: f64| 0.08 * (wave(t, 7.0, p) * wave(t, 3.0, p * 2.0));
            stride(&mut q, "leg", "l", 4, ph, 0.3 * k.min(1.0) + 0.05);
            stride(&mut q, "leg", "r", 4, ph + PI, 0.3 * k.min(1.0) + 0.05);
            for (n, p) in [
                ("leg_1_l", 0.0),
                ("leg_2_l", 1.0),
                ("leg_1_r", 2.0),
                ("leg_2_r", 3.0),
            ] {
                let cur = q.get(n).unwrap_or([0.0; 3]);
                q.turn(n, [cur[0] + jit(p), 0.0, jit(p + 0.5)]);
            }
            q.turn("body", [0.04 * wave(t, 0.3, 0.0), 0.08 * wave(t, 0.2, 0.0), 0.0])
                .lift([0.0, 0.15 * wave(t, 0.5, 0.0), 0.0]);
            q
        },
        (2.6, 5.2),
        |t| {
            let rise = hump(t, 0.0, 0.3, 0.4, 0.5);
            let stomp = hump(t, 0.4, 0.5, 0.6, 0.9);
            let mut q = Pose::default();
            q.turn("leg_l", [-0.9 * rise + 0.5 * stomp, 0.0, 0.0])
                .turn("leg_1_l", [0.6 * rise, 0.0, 0.0])
                .stretch("body", [1.0 + 0.1 * stomp, 1.0 - 0.1 * stomp, 1.0 + 0.1 * stomp])
                .lift([0.0, 0.3 * rise, 0.3 * stomp]);
            q
        },
    )
}

fn bubbles() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            for i in 0..BUBBLES.len() {
                let p = 1.3 * i as f64;
                let g = 1.0 + 0.08 * wave(t, 0.6 + 0.1 * i as f64, p);
                q.stretch(&format!("bub_{i}"), [g, 1.0 / g, g]);
            }
            q.turn(
                "body",
                [0.1 * k, 0.25 * wave(t, 0.15, 0.0), 0.06 * wave(t, 0.25, 0.0)],
            )
            .lift([0.0, 0.25 * wave(t, 0.35, 0.0), 0.0]);
            q
        },
        (2.0, 4.0),
        |t| {
            let swell = hump(t, 0.1, 0.4, 0.5, 0.8);
            let mut q = Pose::default();
            let g = 1.0 + 0.35 * swell;
            q.stretch("bub_0", [g, g, g])
                .lift([0.0, -0.2 * swell, 0.6 * swell]);
            q
        },
    )
}

fn wave_clips() -> Vec<Posed> {
    basic(
        |t, k| {
            let mut q = Pose::default();
            let u = (t * (0.5 + 0.5 * k)).fract();
            let curl = 0.25 * hump(u, 0.0, 0.5, 0.6, 1.0);
            q.turn("crest", [0.05 + curl, 0.0, 0.04 * wave(t, 0.3, 0.0)])
                .turn("lip", [0.15 + 1.2 * curl, 0.0, 0.0])
                .stretch("body", [1.0, 1.0 + 0.08 * (TAU * u).sin(), 1.0]);
            q
        },
        (3.0, 6.0),
        |t| {
            let rise = hump(t, 0.0, 0.4, 0.45, 0.55);
            let crash = hump(t, 0.45, 0.6, 0.7, 1.0);
            let mut q = Pose::default();
            q.turn("crest", [-0.2 * rise + 0.6 * crash, 0.0, 0.0])
                .turn("lip", [0.3 + 1.0 * crash, 0.0, 0.0])
                .stretch("body", [1.0, 1.0 + 0.3 * rise, 1.0])
                .lift([0.0, 0.0, 0.5 * crash]);
            q
        },
    )
}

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
fn every_ites_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["ite"]);
}

#[cfg(test)]
#[test]
fn every_ite_kind_is_its_own() {
    let kinds: Vec<Kind> = KINDS.iter().map(|n| Kind::of(n)).collect();
    for (i, k) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(k), "{} is another kind", KINDS[i]);
    }
}
