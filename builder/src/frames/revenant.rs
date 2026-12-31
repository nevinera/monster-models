//! The undead that aren't a person's shape: a swollen bloater on stubby legs, a torso dragging
//! itself on its arms, a hulk of fused skeletons, and a coffin walking on bone legs with arms
//! reaching out of it. The body's shape names which by `kind`. Those of a person's shape are
//! people's bodies (toon/undead.rs).
//!
//! Shapes are in each kind's own feet, scaled so its top is at the look's height. Each faces
//! +z, its left toward +x.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::paint::Painter;
use super::shaug::wave;
use super::{Joint, Pose, Posed, Roles, TAU, ease, hump, joint, mirrored, shape_of};

const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "mouth", "eyes", "eyeWhites", "dark", "teeth"],
)];

/// The kinds of revenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A swollen belly on stubby legs, tiny arms and a small head.
    Bloater,
    /// A torso dragging itself by its arms, its shirt in rags behind.
    Crawler,
    /// A hulk of fused skeletons: skulls in its mass, arms all over it, two great ones.
    Ossuary,
    /// A coffin on four bone legs, arms reaching up through its lid.
    Coffin,
}

/// Each kind's name, as a body's shape gives it.
pub const KINDS: [&str; 4] = ["bloater", "crawler", "ossuary", "coffin"];

impl Kind {
    fn of(name: &str) -> Kind {
        match name {
            "crawler" => Kind::Crawler,
            "ossuary" => Kind::Ossuary,
            "coffin" => Kind::Coffin,
            _ => Kind::Bloater,
        }
    }

    /// Its top, in its own feet.
    pub fn top(self) -> f64 {
        match self {
            Kind::Bloater => 4.6,
            Kind::Crawler => 2.1,
            Kind::Ossuary => 6.6,
            Kind::Coffin => 5.2,
        }
    }
}

pub fn kind_of(look: &Look, bodies: &Bodies) -> Kind {
    let shape = shape_of(bodies, &look.body, &["revenant"], "");
    Kind::of(shape.as_ref().and_then(|s| s.text("kind")).unwrap_or("bloater"))
}

/// The ossuary's small arms, each side, and the coffin's arms through its lid.
pub const SMALL_ARMS: usize = 3;
pub const REACHING: [[f64; 3]; 3] = [[0.25, 3.0, 1.2], [-0.35, 3.0, 0.1], [0.3, 3.0, -1.2]];

fn limb(out: &mut Vec<Joint>, name: &str, parent: &str, pts: &[[f64; 3]]) {
    let mut prev = parent.to_string();
    let side = if name.ends_with("_l") { "_l" } else { "" };
    let base = name.trim_end_matches("_l");
    for (i, p) in pts.iter().enumerate() {
        let n = if i == 0 {
            format!("{base}{side}")
        } else {
            format!("{base}_{i}{side}")
        };
        out.push(joint(n.clone(), Some(&prev), *p));
        prev = n;
    }
}

/// A kind's skeleton, in its own feet.
pub fn joints(kind: Kind) -> Vec<Joint> {
    let mut j = vec![joint("root", None, [0.0, 0.0, 0.0])];
    let mut base = |at: [f64; 3]| {
        j.push(joint("pelvis", Some("root"), at));
        j.push(joint("body", Some("pelvis"), at));
    };
    match kind {
        Kind::Bloater => base([0.0, 1.0, 0.0]),
        Kind::Crawler => base([0.0, 0.75, -0.3]),
        Kind::Ossuary => base([0.0, 2.6, 0.0]),
        Kind::Coffin => base([0.0, 2.5, 0.0]),
    }
    match kind {
        Kind::Bloater => {
            j.push(joint("head", Some("body"), [0.0, 4.05, 0.45]));
            limb(&mut j, "arm_l", "body", &[[1.25, 2.9, 0.45], [1.6, 2.4, 0.75]]);
            limb(&mut j, "leg_l", "pelvis", &[[0.6, 1.0, 0.0], [0.65, 0.08, 0.1]]);
        }
        Kind::Crawler => {
            j.push(joint("chest", Some("body"), [0.0, 1.2, 0.35]));
            j.push(joint("head", Some("chest"), [0.0, 1.65, 0.85]));
            limb(
                &mut j,
                "arm_l",
                "chest",
                &[[0.65, 1.35, 0.5], [1.15, 0.95, 1.0], [1.05, 0.1, 1.55]],
            );
            limb(&mut j, "rag", "body", &[[0.0, 0.6, -0.75], [0.0, 0.25, -1.4]]);
        }
        Kind::Ossuary => {
            j.push(joint("chest", Some("body"), [0.0, 4.3, 0.1]));
            limb(
                &mut j,
                "arm_l",
                "chest",
                &[[1.45, 4.9, 0.2], [2.35, 3.7, 0.55], [2.5, 2.35, 0.85]],
            );
            for i in 0..SMALL_ARMS {
                let y = 3.0 + 0.8 * i as f64;
                let z = 0.75 - 0.55 * i as f64;
                limb(
                    &mut j,
                    &format!("small_{i}_l"),
                    "chest",
                    &[[1.2, y, z], [1.95, y + 0.25, z + 0.35]],
                );
            }
            limb(
                &mut j,
                "leg_l",
                "pelvis",
                &[[0.85, 2.4, 0.0], [0.95, 1.25, 0.25], [0.95, 0.1, 0.0]],
            );
        }
        Kind::Coffin => {
            j.push(joint("lid", Some("body"), [0.0, 3.05, -2.6]));
            for (i, p) in REACHING.iter().enumerate() {
                limb(
                    &mut j,
                    &format!("reach_{i}"),
                    "body",
                    &[
                        *p,
                        [p[0] * 1.6, p[1] + 1.0, p[2] + 0.25],
                        [p[0] * 1.8, p[1] + 1.85, p[2] + 0.4],
                    ],
                );
            }
            for (name, z) in [("fore_l", 2.0), ("hind_l", -2.0)] {
                limb(
                    &mut j,
                    name,
                    "pelvis",
                    &[[0.8, 2.2, z], [1.75, 2.0, z * 1.15], [1.85, 0.08, z * 1.2]],
                );
            }
        }
    }
    j
}

pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let kind = kind_of(look, bodies);
    let canonical = mirrored(&joints(kind), 1.0);
    let s = look.height / kind.top();
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    Some(crate::frames::beast::revenant::mesh(
        kind,
        look.build as f32,
        s,
        &painter,
        &canonical,
    ))
}

pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let kind = kind_of(look, bodies);
    let mut out = match kind {
        Kind::Bloater => bloater(),
        Kind::Crawler => crawler(),
        Kind::Ossuary => ossuary(),
        Kind::Coffin => coffin(),
    };
    out.push(Posed::new("Hit", 0.5, 0.0, |t| {
        let k = hump(t / 0.5, 0.0, 0.12, 0.3, 1.0);
        let mut q = Pose::default();
        q.turn("pelvis", [-0.25 * k, 0.15 * k, 0.1 * k])
            .lift([0.0, 0.0, -0.15 * k]);
        q
    }));
    out
}

fn basic(
    pose: impl Fn(f64, f64) -> Pose + Copy + 'static,
    speeds: (f64, f64),
    attack: impl Fn(f64) -> Pose + 'static,
    death: impl Fn(f64) -> Pose + 'static,
) -> Vec<Posed> {
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| pose(t, 0.0)),
        Posed::new("Walk_Loop", 1.0, speeds.0, move |t| pose(t, 1.0)),
        Posed::new("Run_Fwd_Loop", 0.5, speeds.1, move |t| pose(t * 2.0, 2.0)),
        Posed::new("Attack", 1.0, 0.0, attack),
        Posed::new("Death", 2.0, 0.0, death),
    ]
}

/// It waddles side to side, its belly swaying and heaving; it heaves and spews forward; it
/// swells and bursts flat.
fn bloater() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let breathe = 1.0 + 0.04 * wave(t, 0.25, 0.0) + 0.03 * k * ph.cos();
            let mut q = Pose::default();
            q.stretch("body", [breathe, 1.0 / breathe.sqrt(), breathe])
                .turn("body", [0.04, 0.0, 0.12 * k * ph.sin()])
                .turn("leg_l", [0.45 * k * ph.sin(), 0.0, 0.0])
                .turn("leg_r", [-0.45 * k * ph.sin(), 0.0, 0.0])
                .both("arm", [0.25 * wave(t, 0.4, 0.0), 0.0, -0.2 * k * ph.sin()])
                .turn(
                    "head",
                    [
                        0.15 * wave(t, 0.2, 1.0),
                        0.3 * wave(t, 0.13, 0.0),
                        0.2 * k * ph.sin(),
                    ],
                )
                .lift([0.0, 0.06 * k * (2.0 * ph).cos().abs(), 0.0]);
            q
        },
        (1.4, 2.4),
        |t| {
            let heave = hump(t, 0.1, 0.4, 0.5, 0.9);
            let mut q = Pose::default();
            q.stretch("body", [1.0 + 0.2 * heave, 1.0 - 0.1 * heave, 1.0 + 0.2 * heave])
                .turn("body", [0.35 * heave, 0.0, 0.0])
                .turn("head", [-0.5 * heave, 0.0, 0.0])
                .both("arm", [-0.6 * heave, 0.0, -0.4 * heave]);
            q
        },
        |t| {
            let u = t / 2.0;
            let swell = hump(u, 0.0, 0.3, 0.35, 0.45);
            let flat = ease((u - 0.35) / 0.3);
            let mut q = Pose::default();
            q.stretch(
                "body",
                [
                    1.0 + 0.35 * swell + 0.4 * flat,
                    1.0 + 0.2 * swell - 0.75 * flat,
                    1.0 + 0.35 * swell + 0.4 * flat,
                ],
            )
            .lift([0.0, -0.5 * flat, 0.0]);
            q
        },
    )
}

/// It drags itself, one arm reaching ahead and pulling as the other plants, its body lurching
/// after; it rears up on one arm and claws with the other.
fn crawler() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let s = ph.sin();
            let mut q = Pose::default();
            // An arm reaching forward and up, then planting and pulling back.
            let reach = |p: f64| [-0.5 * k * p.sin(), 0.0, 0.0];
            let lift = |p: f64| [0.0, 0.0, 0.0f64.max(p.cos()) * 0.3 * k];
            let (rl, rr) = (reach(ph), reach(ph + TAU / 2.0));
            let (ll, lr) = (lift(ph), lift(ph + TAU / 2.0));
            q.turn("arm_l", [rl[0], 0.1 * k * s, ll[2]])
                .turn("arm_r", [rr[0], 0.1 * k * s, -lr[2]])
                .turn("arm_1_l", [0.4 * k * (ph + 1.0).sin().max(0.0), 0.0, 0.0])
                .turn(
                    "arm_1_r",
                    [0.4 * k * (ph + 1.0 + TAU / 2.0).sin().max(0.0), 0.0, 0.0],
                )
                .turn("chest", [0.08 * k * (2.0 * ph).sin(), 0.15 * k * s, 0.1 * k * s])
                .turn(
                    "head",
                    [
                        -0.2 + 0.1 * wave(t, 0.3, 0.0),
                        0.35 * wave(t, 0.11, 0.0) * (1.0 - k.min(1.0)),
                        0.0,
                    ],
                )
                .turn("rag", [0.1 * wave(t, 0.5, 0.0), 0.25 * k * s, 0.0])
                .turn("rag_1", [0.1 * wave(t, 0.7, 1.0), 0.3 * k * s, 0.0])
                .lift([0.0, 0.05 * k * (2.0 * ph).sin().abs(), 0.0]);
            q
        },
        (0.9, 1.6),
        |t| {
            let rear = hump(t, 0.05, 0.3, 0.6, 0.95);
            let swipe = hump(t, 0.35, 0.5, 0.55, 0.8);
            let mut q = Pose::default();
            q.turn("chest", [-0.4 * rear, 0.3 * swipe, 0.0])
                .turn("arm_l", [-1.6 * rear + 1.4 * swipe, 0.0, 0.3 * rear])
                .turn("arm_1_l", [0.6 * rear - 0.6 * swipe, 0.0, 0.0])
                .turn("head", [-0.3 * rear, 0.0, 0.0])
                .lift([0.0, 0.25 * rear, 0.0]);
            q
        },
        |t| {
            let fall = ease(t / 2.0 / 0.4);
            let mut q = Pose::default();
            q.turn("chest", [0.4 * fall, 0.0, 0.0])
                .both("arm", [0.0, 0.0, 0.9 * fall])
                .turn("head", [0.5 * fall, 0.6 * fall, 0.0])
                .lift([0.0, -0.4 * fall, 0.0]);
            q
        },
    )
}

/// It lumbers, the whole mass rolling over two bundled legs, its small arms never still, each
/// grasping at its own pace; it brings both great arms down together; it comes apart and slumps.
fn ossuary() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let s = ph.sin();
            let mut q = Pose::default();
            q.turn("body", [0.06 + 0.05 * k, 0.0, 0.1 * k * s])
                .turn("chest", [0.05 * wave(t, 0.25, 0.0), 0.12 * k * s, 0.0])
                .turn("leg_l", [0.5 * k * s, 0.0, 0.0])
                .turn("leg_r", [-0.5 * k * s, 0.0, 0.0])
                .turn("leg_1_l", [0.6 * k * (-s).max(0.0), 0.0, 0.0])
                .turn("leg_1_r", [0.6 * k * s.max(0.0), 0.0, 0.0])
                .both("arm", [-0.35 * k * s + 0.1 * wave(t, 0.3, 0.0), 0.0, 0.0])
                .lift([0.0, 0.08 * k * (2.0 * ph).cos().abs(), 0.0]);
            for i in 0..SMALL_ARMS {
                let f = 0.7 + 0.45 * i as f64;
                for (side, sign) in [("l", 1.0), ("r", -1.0)] {
                    let p = i as f64 * 1.9 + if sign > 0.0 { 0.0 } else { 2.3 };
                    let grasp = wave(t, f * (1.0 + 0.6 * k), p);
                    q.turn(
                        &format!("small_{i}_{side}"),
                        [0.6 * grasp, 0.3 * sign * wave(t, f * 0.7, p + 1.0), 0.0],
                    )
                    .turn(
                        &format!("small_{i}_1_{side}"),
                        [0.0, 0.0, 0.7 * sign * grasp.max(0.0)],
                    );
                }
            }
            q
        },
        (1.1, 1.9),
        |t| {
            let up = hump(t, 0.0, 0.35, 0.45, 0.55);
            let down = hump(t, 0.45, 0.58, 0.7, 1.0);
            let mut q = Pose::default();
            q.both("arm", [-2.2 * up + 0.6 * down, 0.0, -0.3 * up])
                .both("arm_1", [-0.6 * up, 0.0, 0.0])
                .turn("chest", [-0.3 * up + 0.45 * down, 0.0, 0.0]);
            q
        },
        |t| {
            let u = t / 2.0;
            let fall = ease(u / 0.6);
            let mut q = Pose::default();
            q.stretch("body", [1.0 + 0.4 * fall, 1.0 - 0.55 * fall, 1.0 + 0.4 * fall])
                .both("arm", [0.0, 0.0, 1.1 * fall])
                .both("leg", [0.0, 0.0, 0.5 * fall])
                .lift([0.0, -1.4 * fall, 0.0]);
            q
        },
    )
}

/// It scuttles on its four bone legs, the coffin rocking, its lid lifting and dropping, the arms
/// reaching and groping; it rears onto its hind legs, lid flung open, arms grabbing.
fn coffin() -> Vec<Posed> {
    basic(
        |t, k| {
            let ph = TAU * t;
            let mut q = Pose::default();
            q.turn("body", [0.04 * k * (2.0 * ph).sin(), 0.0, 0.06 * k * ph.sin()])
                .turn(
                    "lid",
                    [
                        -0.08 - 0.08 * wave(t, 0.37, 0.0).max(0.0) - 0.05 * k * (2.0 * ph).sin().abs(),
                        0.0,
                        0.0,
                    ],
                );
            for (leg, p) in [("fore_l", 0.0), ("hind_r", 0.0), ("fore_r", 0.5), ("hind_l", 0.5)] {
                let a = ph + TAU * p;
                let side = if leg.ends_with("_l") { 1.0 } else { -1.0 };
                let base = leg.trim_end_matches("_l").trim_end_matches("_r");
                let s = if leg.ends_with("_l") { "l" } else { "r" };
                q.turn(leg, [0.55 * k * a.sin(), 0.0, side * 0.3 * k * a.cos().max(0.0)])
                    .turn(
                        &format!("{base}_1_{s}"),
                        [0.0, 0.0, -side * 0.35 * k * a.cos().max(0.0)],
                    );
            }
            for i in 0..REACHING.len() {
                let p = i as f64 * 2.2;
                let f = 0.35 + 0.2 * i as f64;
                q.turn(
                    &format!("reach_{i}"),
                    [
                        0.35 * wave(t, f, p),
                        0.25 * wave(t, f * 0.6, p + 1.0),
                        0.3 * wave(t, f * 0.8, p + 2.0),
                    ],
                )
                .turn(
                    &format!("reach_{i}_1"),
                    [0.5 * wave(t, f * 1.3, p + 0.5).max(0.0), 0.0, 0.0],
                )
                .turn(
                    &format!("reach_{i}_2"),
                    [0.6 * wave(t, f * 2.1, p).max(0.0), 0.0, 0.0],
                );
            }
            q.lift([0.0, 0.05 * k * (2.0 * ph).cos().abs(), 0.0]);
            q
        },
        (1.3, 2.4),
        |t| {
            let rear = hump(t, 0.0, 0.3, 0.6, 0.95);
            let grab = hump(t, 0.35, 0.5, 0.6, 0.85);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.35 * rear, 0.0, 0.0])
                .turn("lid", [-0.9 * rear, 0.0, 0.0])
                .both("fore", [-0.6 * rear, 0.0, 0.0])
                .lift([0.0, 0.3 * rear, 0.0]);
            for i in 0..REACHING.len() {
                q.turn(&format!("reach_{i}"), [0.9 * grab - 0.3 * rear, 0.0, 0.0])
                    .turn(&format!("reach_{i}_2"), [0.8 * grab, 0.0, 0.0]);
            }
            q
        },
        |t| {
            let fall = ease(t / 2.0 / 0.5);
            let mut q = Pose::default();
            q.both("fore", [0.0, 0.0, 1.0 * fall])
                .both("hind", [0.0, 0.0, 1.0 * fall])
                .turn("lid", [-0.25 * fall, 0.0, 0.2 * fall])
                .lift([0.0, -1.9 * fall, 0.0]);
            for i in 0..REACHING.len() {
                q.turn(
                    &format!("reach_{i}"),
                    [0.0, 0.0, 1.2 * fall * if i % 2 == 0 { 1.0 } else { -1.0 }],
                );
            }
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
fn every_revenants_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["revenant"]);
}

#[cfg(test)]
#[test]
fn every_revenant_kind_is_its_own() {
    let kinds: Vec<Kind> = KINDS.iter().map(|n| Kind::of(n)).collect();
    for (i, k) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(k), "{} is another kind", KINDS[i]);
    }
}
