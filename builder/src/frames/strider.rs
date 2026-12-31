//! Striders, a port of the old client's `character/strider.js`: a body held level on two big legs,
//! balanced by a long tail, a neck forward to a long head with jaws. Each leg bends three ways: the
//! thigh forward to the knee, the shin back to the ankle, the long foot forward to the toes. Arms
//! are small, or there are none. A `jaw` bone opens the mouth and a `mouth` bone sits at its tip.
//!
//! A look gives its height (to the top of its head), build (stouter or slighter), head (its head's
//! size) and its coloration. Shapes are in the species' own units, scaled so its highest point is
//! at the look's height. Each faces +z, its left toward +x.
//!
//! Species settings: hip (how high the hips are), body (its length), fat (its thickness), neck
//! ([forward, up]), head (its length), skull (its depth), tail (its length), arms (their length, 0
//! for none), and features: sickle (a raised claw on each foot), crest (feathers along the head and
//! neck), stripes, beak (a bird's head), feathered, kick.

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::add;
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["hide", "markings", "claws", "eyes", "dark", "teeth"],
)];

const TAIL: [&str; 4] = ["tail_01", "tail_02", "tail_03", "tail_04"];

fn shape(look: &Look, bodies: &Bodies) -> Option<Shape> {
    shape_of(bodies, &look.body, &["strider"], "raptor")
}

/// The settings a strider is shaped by.
struct Sp {
    hip: f64,
    body: f64,
    fat: f64,
    neck: [f64; 2],
    head: f64,
    skull: f64,
    tail: f64,
    arms: f64,
}

impl Sp {
    fn of(sp: &Shape) -> Self {
        let neck = sp.nums("neck");
        Self {
            hip: sp.n("hip", f64::NAN),
            body: sp.n("body", f64::NAN),
            fat: sp.n("fat", f64::NAN),
            neck: [
                neck.first().copied().unwrap_or(f64::NAN),
                neck.get(1).copied().unwrap_or(f64::NAN),
            ],
            head: sp.n("head", f64::NAN),
            skull: sp.n("skull", f64::NAN),
            tail: sp.n("tail", f64::NAN),
            arms: sp.n("arms", f64::NAN),
        }
    }
}

/// The skeleton, in the species' own units.
fn joints(sp: &Sp) -> Vec<Joint> {
    let p = [0.0, sp.hip + 0.1, 0.0];
    let c = add(p, [0.0, 0.05, sp.body * 0.55]);
    let n = add(p, [0.0, 0.1, sp.body * 0.8]);
    let h = add(n, [0.0, sp.neck[1], sp.neck[0]]);
    let x = sp.fat * 0.6;
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), p),
        joint("spine_01", Some("pelvis"), c),
        joint("neck", Some("spine_01"), n),
        joint("head", Some("neck"), h),
        joint(
            "jaw",
            Some("head"),
            add(h, [0.0, -sp.skull * 0.45, sp.skull * 0.2]),
        ),
        joint("mouth", Some("head"), add(h, [0.0, -sp.skull * 0.3, sp.head])),
    ];
    for (i, name) in TAIL.iter().enumerate() {
        let parent = if i > 0 { TAIL[i - 1] } else { "pelvis" };
        let fi = i as f64;
        out.push(joint(
            *name,
            Some(parent),
            add(
                p,
                [
                    0.0,
                    -0.12 * sp.hip * (fi + 1.0) * 0.25,
                    -sp.body * 0.3 - (sp.tail * fi) / 4.0,
                ],
            ),
        ));
    }
    out.extend([
        joint(
            "arm_l",
            Some("spine_01"),
            add(c, [sp.fat * 0.75, -sp.fat * 0.35, sp.body * 0.15]),
        ),
        joint(
            "hand_l",
            Some("arm_l"),
            add(
                c,
                [
                    sp.fat * 0.85,
                    -sp.fat * 0.35 - sp.arms * 0.6,
                    sp.body * 0.15 + sp.arms * 0.5,
                ],
            ),
        ),
        joint("thigh_l", Some("pelvis"), [x, sp.hip, 0.0]),
        joint("shin_l", Some("thigh_l"), [x, sp.hip * 0.58, sp.hip * 0.22]),
        joint("ankle_l", Some("shin_l"), [x, sp.hip * 0.24, -sp.hip * 0.12]),
        joint("foot_l", Some("ankle_l"), [x, 0.04, sp.hip * 0.04]),
    ]);
    out
}

/// The mesh of a look, scaled so its highest point is at the look's height.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let shape = shape(look, bodies)?;
    let sp = Sp::of(&shape);
    let feathered = shape.truthy("feathered");
    let beak = shape.truthy("beak");
    let canonical = mirrored(&joints(&sp), 1.0);
    let build = 0.85 + 0.3 * look.build;
    let big = 0.85 + 0.3 * look.head;
    let shape = crate::frames::beast::strider::StriderShape {
        fat: sp.fat as f32,
        hip: sp.hip as f32,
        head: sp.head as f32,
        skull: sp.skull as f32,
        build: build as f32,
        big: big as f32,
        arms: if sp.arms.is_nan() { 0.0 } else { sp.arms as f32 },
        beak,
        feathered,
        sickle: shape.truthy("sickle"),
        crest: shape.truthy("crest"),
        stripes: shape.truthy("stripes"),
        height: look.height as f32,
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, 1.0);
    Some(crate::frames::beast::strider::mesh(&shape, &painter, &canonical))
}

/// The tail swaying side to side at phase `u`, each segment lagging, lifted by `lift`.
fn sway(q: &mut Pose, u: f64, amount: f64, lift: f64) {
    for (i, name) in TAIL.iter().enumerate() {
        let fi = i as f64;
        q.turn(
            name,
            [
                lift * if i > 0 { 0.5 } else { 1.0 },
                amount * (TAU * u - 0.7 * fi).sin(),
                0.0,
            ],
        );
    }
}

/// The legs stepping at phase `u`, `stride` radians each way: the knee bends on the lifted leg and
/// the ankle folds back under it.
fn step(q: &mut Pose, u: f64, stride: f64) {
    for (side, off) in [("l", 0.0), ("r", 0.5)] {
        let a = TAU * (u + off);
        let lift = a.sin().max(0.0);
        q.turn(
            &format!("thigh_{side}"),
            [-stride * a.cos() - 0.5 * stride * lift, 0.0, 0.0],
        );
        q.turn(&format!("shin_{side}"), [0.9 * stride * lift, 0.0, 0.0]);
        q.turn(&format!("ankle_{side}"), [-0.5 * stride * lift, 0.0, 0.0]);
        q.turn(
            &format!("foot_{side}"),
            [stride * a.cos() + 0.1 * stride * lift, 0.0, 0.0],
        );
    }
}

fn strider_poses(shape: &Shape) -> Vec<Posed> {
    let sp = Sp::of(shape);
    let (hip, fat) = (sp.hip, sp.fat);
    let rest = hip + 0.1;
    let beak = shape.truthy("beak");
    let mut clips = vec![Posed::new("Idle_Loop", 3.0, 0.0, |t| {
        let u = t / 3.0;
        let breathe = (TAU * u * 2.0).sin();
        let mut q = Pose::default();
        sway(&mut q, u, 0.08, 0.03 * breathe);
        q.turn("neck", [0.04 * breathe, 0.2 * (TAU * u).sin(), 0.0])
            .turn("head", [0.03 * breathe, 0.15 * (TAU * u - 0.5).sin(), 0.0]);
        q.both("arm", [0.1 * breathe, 0.0, 0.0]);
        q.stretch("spine_01", [1.0 + 0.02 * breathe, 1.0 + 0.02 * breathe, 1.0])
            .lift([0.0, 0.01 * breathe, 0.0]);
        q
    })];
    let walk = if hip > 2.0 { 1.1 } else { 1.0 };
    clips.push(Posed::new("Walk_Loop", walk, hip * 1.5, move |t| {
        let u = t / walk;
        let bob = (TAU * u * 2.0).cos();
        let mut q = Pose::default();
        step(&mut q, u, 0.35);
        sway(&mut q, u, 0.15, 0.0);
        q.turn("pelvis", [0.0, 0.08 * (TAU * u).sin(), 0.0])
            .turn("neck", [0.05 * bob, -0.06 * (TAU * u).sin(), 0.0])
            .turn("head", [-0.05 * bob, 0.0, 0.0])
            .lift([0.0, -0.03 * hip * bob.abs(), 0.0]);
        q
    }));
    // Low and long, the neck stretched out, the tail straight behind.
    clips.push(Posed::new("Run_Fwd_Loop", 0.55, hip * 5.0, move |t| {
        let u = t / 0.55;
        let bob = (TAU * u * 2.0).cos();
        let mut q = Pose::default();
        step(&mut q, u, 0.75);
        sway(&mut q, u, 0.05, 0.1);
        q.turn("pelvis", [0.12, 0.0, 0.0])
            .turn("neck", [0.1 - 0.05 * bob, 0.0, 0.0])
            .turn("head", [-0.1, 0.0, 0.0]);
        q.both("arm", [-0.4, 0.0, 0.0]);
        q.lift([0.0, -0.05 * hip + 0.06 * hip * (TAU * u).sin().abs(), 0.0]);
        q
    }));
    // The head drawn back, the jaws wide, then a snap forward.
    clips.push(Posed::new("Bite", 0.9, 0.0, move |t| {
        let u = t / 0.9;
        let draw = hump(u, 0.0, 0.25, 0.3, 0.4);
        let strike = hump(u, 0.3, 0.45, 0.55, 0.9);
        let open = hump(u, 0.15, 0.3, 0.4, 0.5);
        let mut q = Pose::default();
        q.turn("pelvis", [0.15 * strike, 0.0, 0.0])
            .turn("neck", [-0.3 * draw + 0.35 * strike, 0.0, 0.0])
            .turn("head", [-0.2 * draw + 0.15 * strike, 0.0, 0.0])
            .turn("jaw", [if beak { 0.4 } else { 0.8 } * open, 0.0, 0.0]);
        sway(&mut q, u, 0.05, 0.1 * strike);
        q.lift([0.0, -0.04 * hip * strike, 0.3 * hip * strike]);
        q
    }));
    // Head up, jaws wide, roaring, the tail lashing.
    clips.push(Posed::new("Roar", 2.2, 0.0, move |t| {
        let u = t / 2.2;
        let up = hump(u, 0.0, 0.2, 0.75, 1.0);
        let shake = 0.05 * (TAU * u * 12.0).sin() * up;
        let mut q = Pose::default();
        q.turn("pelvis", [-0.15 * up, 0.0, 0.0])
            .turn("neck", [-0.4 * up, shake, 0.0])
            .turn("head", [-0.3 * up + shake, 0.0, 0.0])
            .turn("jaw", [if beak { 0.5 } else { 0.85 } * up, 0.0, 0.0]);
        sway(&mut q, u * 2.0, 0.25 * up, 0.15 * up);
        q.both("arm", [-0.5 * up, 0.0, 0.3 * up]);
        q.lift([0.0, 0.03 * hip * up, 0.0]);
        q
    }));
    clips.push(Posed::new("Hit", 0.5, 0.0, move |t| {
        let q0 = hump(t / 0.5, 0.0, 0.15, 0.3, 1.0);
        let mut q = Pose::default();
        q.turn("pelvis", [-0.15 * q0, 0.1 * q0, 0.0])
            .turn("neck", [-0.3 * q0, 0.2 * q0, 0.0])
            .turn("head", [-0.2 * q0, 0.0, 0.0])
            .turn("jaw", [0.3 * q0, 0.0, 0.0]);
        sway(&mut q, 0.25, 0.2 * q0, 0.0);
        q.lift([0.0, 0.0, -0.15 * hip * q0]);
        q
    }));
    // Legs give way and it rolls onto its side.
    clips.push(Posed::new("Death", 2.0, 0.0, move |t| {
        let u = t / 2.0;
        let fall = ease(u / 0.6);
        let buckle = hump(u, 0.0, 0.2, 0.4, 0.6);
        let mut q = Pose::default();
        q.turn("pelvis", [0.0, 0.0, 1.45 * fall])
            .turn("neck", [0.2 * fall, 0.0, 0.3 * fall])
            .turn("head", [0.2 * fall, 0.0, 0.0])
            .turn("jaw", [0.4 * fall, 0.0, 0.0]);
        sway(&mut q, 0.1, 0.2 * fall, 0.0);
        q.both("thigh", [-0.6 * fall - 0.6 * buckle, 0.0, 0.0]);
        q.both("shin", [0.8 * buckle + 0.4 * fall, 0.0, 0.0]);
        q.lift([0.0, -(rest - fat * 0.9) * fall, 0.0]);
        q
    }));
    if shape.truthy("kick") {
        // Up on one leg, the other drawn up and struck forward.
        clips.push(Posed::new("Kick", 1.1, 0.0, |t| {
            let u = t / 1.1;
            let draw = hump(u, 0.05, 0.3, 0.35, 0.45);
            let strike = hump(u, 0.35, 0.45, 0.55, 0.9);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.2 * draw - 0.1 * strike, 0.0, 0.0])
                .turn("thigh_r", [-0.9 * draw - 1.1 * strike, 0.0, 0.0])
                .turn("shin_r", [1.2 * draw, 0.0, 0.0])
                .turn("ankle_r", [-0.8 * draw + 0.3 * strike, 0.0, 0.0])
                .turn("neck", [0.3 * draw, 0.0, 0.0]);
            sway(&mut q, u, 0.1, 0.0);
            q.lift([0.0, 0.0, 0.3 * strike]);
            q
        }));
    } else if shape.truthy("sickle") {
        // A leap onto what's ahead, both feet forward, the sickle claws first.
        clips.push(Posed::new("Leap", 1.3, 0.0, move |t| {
            let u = t / 1.3;
            let crouch = hump(u, 0.0, 0.15, 0.2, 0.3);
            let air = hump(u, 0.2, 0.4, 0.55, 0.75);
            let land = hump(u, 0.6, 0.7, 0.8, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [0.2 * crouch - 0.3 * air, 0.0, 0.0]);
            q.both("thigh", [-0.8 * crouch - 1.1 * air, 0.0, 0.0]);
            q.both("shin", [1.4 * crouch + 0.6 * air + 0.8 * land, 0.0, 0.0]);
            q.both("ankle", [-0.7 * crouch, 0.0, 0.0]);
            q.both("arm", [-0.9 * air, 0.0, 0.3 * air]);
            q.turn("jaw", [0.6 * air, 0.0, 0.0]);
            sway(&mut q, u, 0.05, 0.3 * air);
            q.lift([
                0.0,
                -0.25 * hip * (crouch + land) + hip * air,
                1.6 * hip * ease((u - 0.2) / 0.5),
            ]);
            q
        }));
    } else {
        // A great bite: the head swung low, jaws wide, clamped, then shaken side to side.
        clips.push(Posed::new("Chomp", 1.8, 0.0, move |t| {
            let u = t / 1.8;
            let low = hump(u, 0.05, 0.25, 0.8, 1.0);
            let open = hump(u, 0.05, 0.2, 0.25, 0.32);
            let shake = (TAU * u * 4.0).sin() * hump(u, 0.35, 0.45, 0.7, 0.85);
            let mut q = Pose::default();
            q.turn("pelvis", [0.1 * low, 0.0, 0.0])
                .turn("neck", [0.2 * low, 0.35 * shake, 0.0])
                .turn("head", [0.05 * low, 0.15 * shake, 0.2 * shake])
                .turn("jaw", [0.9 * open + 0.1 * low, 0.0, 0.0]);
            sway(&mut q, u, 0.12, 0.15 * low);
            q.lift([0.0, -0.05 * hip * low, 0.2 * hip * low]);
            q
        }));
    }
    clips
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    shape(look, bodies)
        .map(|sp| strider_poses(&sp))
        .unwrap_or_default()
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = shape(look, bodies) else {
        return Vec::new();
    };
    let big = if sp.truthy("kick") {
        "Kick"
    } else if sp.truthy("sickle") {
        "Leap"
    } else {
        "Chomp"
    };
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", None),
        ("attack", Some("Bite")),
        ("bigAttack", Some(big)),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Roar")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_striders_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["strider"]);
}
