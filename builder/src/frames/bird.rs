//! Birds, a port of the old client's `character/bird.js`: a feathered body on two legs, wings
//! folded along its sides on the ground and spread to fly. The body tips up from the hips by the
//! species' `tilt`, a neck rising to a round head with a beak; a `jaw` bone opens the lower half, a
//! `mouth` bone sits at the beak's tip. Each wing is a shoulder, elbow and wrist, built spread wide;
//! clips fold it back along the body and squeeze it shorter there.
//!
//! A look gives its height (standing, to the top of its head), build (stouter or slighter), head
//! (its head's size) and its coloration. Shapes are in the species' own units, scaled so the head's
//! top is at the look's height. Each faces +z, its left toward +x.
//!
//! Species settings: tilt (radians the body rises from level), hip (how high the hips are), body
//! (its length), fat (its thickness), neck (its length), span (each wing's length from the
//! shoulder), chord (the wing's depth front to back), fingers (feathers splayed at the wing's tip),
//! beak (hook, straight, short), and features: bald and ruff, whiteHead, disk and tufts, comb and
//! plume, flipper (wings that don't fold), flightless.

use std::f64::consts::PI;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::{V3, add, mul};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["plumage", "belly", "beak", "eyes", "dark", "comb"],
)];

/// The head's radius, for a head of size 1.
const HEAD: f64 = 0.3;

fn shape(look: &Look, bodies: &Bodies) -> Option<Shape> {
    shape_of(bodies, &look.body, &["bird"], "crow")
}

/// The body's direction from the hips, rising by tilt.
fn along(sp: &Shape) -> V3 {
    let tilt = sp.n("tilt", f64::NAN);
    [0.0, tilt.sin(), tilt.cos()]
}

/// The pelvis's height: above the hips, and high enough that an upright body clears the ground.
fn rest_height(sp: &Shape) -> f64 {
    let (hip, body, fat, tilt) = (
        sp.n("hip", f64::NAN),
        sp.n("body", f64::NAN),
        sp.n("fat", f64::NAN),
        sp.n("tilt", f64::NAN),
    );
    (hip + 0.2).max(body * 0.5 * tilt.sin() + fat * 0.15)
}

fn beak_length(sp: &Shape) -> f64 {
    match sp.text("beak") {
        Some("hook") => 0.32,
        Some("straight") => 0.38,
        Some("short") => 0.18,
        _ => f64::NAN,
    }
}

/// The skeleton, in the species' own units.
fn joints(sp: &Shape) -> Vec<Joint> {
    let d = along(sp);
    let (body, neck, w, span, hip) = (
        sp.n("body", f64::NAN),
        sp.n("neck", f64::NAN),
        sp.n("fat", f64::NAN),
        sp.n("span", f64::NAN),
        sp.n("hip", f64::NAN),
    );
    let p = [0.0, rest_height(sp), 0.0];
    let c = add(p, mul(d, body * 0.55));
    let n = add(p, mul(d, body * 0.85));
    let h = add(n, [0.0, neck + 0.1, 0.12 + 0.25 * neck]);
    let s = add(c, [w * 0.95, 0.1, 0.0]);
    vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), p),
        joint("spine_01", Some("pelvis"), c),
        joint("neck", Some("spine_01"), n),
        joint("head", Some("neck"), h),
        joint("jaw", Some("head"), add(h, [0.0, -0.05, HEAD * 0.8])),
        joint(
            "mouth",
            Some("head"),
            add(h, [0.0, -0.05, HEAD + beak_length(sp)]),
        ),
        joint("tail", Some("pelvis"), add(p, mul(d, -body * 0.4))),
        joint("wing_01_l", Some("spine_01"), s),
        joint("wing_02_l", Some("wing_01_l"), add(s, [span * 0.3, 0.0, -0.05])),
        joint("wing_03_l", Some("wing_02_l"), add(s, [span * 0.6, 0.0, 0.0])),
        joint("thigh_l", Some("pelvis"), [0.25 * w / 0.45, hip, 0.05]),
        joint("shin_l", Some("thigh_l"), [0.27 * w / 0.45, hip * 0.5, -0.12]),
        joint("foot_l", Some("shin_l"), [0.27 * w / 0.45, 0.06, 0.02]),
    ]
}

/// The top of its head, in its own units.
fn top_of(sp: &Shape) -> f64 {
    joints(sp)
        .iter()
        .find(|(n, _, _)| n == "head")
        .map_or(f64::NAN, |(_, _, at)| at[1])
        + HEAD
}

/// The mesh of a look, scaled so the top of its head is at the look's height.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = shape(look, bodies)?;
    let s = look.height / top_of(&sp);
    let canonical = mirrored(&joints(&sp), 1.0);
    let mut flags: Vec<&'static str> = Vec::new();
    for f in [
        "bald",
        "ruff",
        "whiteHead",
        "disk",
        "tufts",
        "comb",
        "plume",
        "flipper",
        "flightless",
        "feathered",
    ] {
        if sp.truthy(f) {
            flags.push(f);
        }
    }
    let n = |k: &str| sp.n(k, 0.0) as f32;
    let shape = crate::frames::beast::bird::BirdShape {
        tilt: n("tilt"),
        body: n("body"),
        fat: n("fat") * (0.85 + 0.3 * look.build as f32),
        neck: n("neck"),
        span: n("span"),
        chord: n("chord"),
        fingers: n("fingers") as usize,
        beak: sp.text("beak").unwrap_or("short").to_string(),
        beak_length: beak_length(&sp) as f32,
        head: 0.8 + 0.4 * look.head as f32,
        flags,
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, look.height / s);
    Some(crate::frames::beast::bird::mesh(&shape, &painter, &canonical, s))
}

/// The wings folded back along the body by `k` (0 spread, 1 folded): turned down, then back, the
/// feathers hanging below the leading edge. Flippers hang at its sides.
fn fold(sp: &Shape, k: f64) -> Pose {
    let mut q = Pose::default();
    if sp.truthy("flipper") {
        q.both("wing_01", [0.0, 0.0, -1.35 * k]);
        return q;
    }
    let (tilt, body, span) = (
        sp.n("tilt", f64::NAN),
        sp.n("body", f64::NAN),
        sp.n("span", f64::NAN),
    );
    let squeeze = 1.0 - (1.0 - 1f64.min((body * 0.9) / span)) * k;
    let narrow = 1.0 - 0.35 * k;
    q.both("wing_01", [-(PI / 2.0 + tilt) * 0.95 * k, 0.0, 1.5 * k]);
    q.stretch("wing_01_l", [squeeze, 1.0, narrow])
        .stretch("wing_01_r", [squeeze, 1.0, narrow]);
    q
}

/// The wings beating at phase `u`, `amount` radians each way, the outer wing lagging.
fn flap(q: &mut Pose, u: f64, amount: f64, lift: f64) {
    let a = (TAU * u).sin();
    q.both("wing_01", [0.0, 0.0, amount * a + lift]);
    q.both(
        "wing_02",
        [
            0.0,
            0.15 * amount * (TAU * u).cos(),
            0.4 * amount * (TAU * u - 0.6).sin(),
        ],
    );
    q.both("wing_03", [0.0, 0.0, 0.35 * amount * (TAU * u - 1.2).sin()]);
}

/// The legs stepping at phase `u`, `stride` radians each way; the shank bends back on the lifted leg.
fn step(q: &mut Pose, u: f64, stride: f64) {
    for (side, off) in [("l", 0.0), ("r", 0.5)] {
        let a = TAU * (u + off);
        let lift = a.sin().max(0.0);
        q.turn(&format!("thigh_{side}"), [-stride * a.cos(), 0.0, 0.0]);
        q.turn(&format!("shin_{side}"), [0.9 * stride * lift, 0.0, 0.0]);
        q.turn(
            &format!("foot_{side}"),
            [stride * a.cos() - 0.9 * stride * lift, 0.0, 0.0],
        );
    }
}

/// `base`'s turns and stretches with `over`'s set over them, its pelvis moved by both.
fn merge(base: &Pose, over: Pose) -> Pose {
    let mut q = base.clone();
    q.with(&over.bones);
    for (name, v) in &over.scale {
        q.stretch(name, *v);
    }
    let mut pelvis = [0.0; 3];
    for moved in [base.pelvis, over.pelvis].into_iter().flatten() {
        pelvis = add(pelvis, moved);
    }
    q.pelvis = Some(pelvis);
    q
}

fn bird_poses(sp: &Shape) -> Vec<Posed> {
    let folded = fold(sp, 1.0);
    let rest = rest_height(sp);
    let tilt = sp.n("tilt", f64::NAN);
    let fat = sp.n("fat", f64::NAN);
    let level = tilt * 0.85;
    let flipper = sp.truthy("flipper");
    let waddle = if flipper { 1.0 } else { 0.0 };
    let disk = sp.truthy("disk");
    let mut clips = Vec::new();
    let f = folded.clone();
    clips.push(Posed::new("Idle_Loop", 3.0, 0.0, move |t| {
        let u = t / 3.0;
        let look = if disk {
            1.3 * hump(u, 0.15, 0.3, 0.55, 0.7) - 1.1 * hump(u, 0.6, 0.72, 0.85, 0.95)
        } else {
            0.5 * (TAU * u).sin()
        };
        let mut q = Pose::default();
        q.turn("head", [0.05 * (TAU * u * 2.0).sin(), look, 0.0])
            .turn("neck", [0.04 * (TAU * u).sin(), 0.0, 0.0])
            .turn("tail", [0.08 * (TAU * u * 3.0).sin(), 0.0, 0.0])
            .lift([0.0, 0.015 * (TAU * u * 2.0).sin(), 0.0]);
        merge(&f, q)
    }));
    // Stepping, the head bobbing forward with each step; flippers rock side to side.
    let walk = if flipper { 0.8 } else { 0.9 };
    let f = folded.clone();
    clips.push(Posed::new(
        "Walk_Loop",
        walk,
        if flipper { 0.8 } else { 1.6 },
        move |t| {
            let u = t / walk;
            let bob = (TAU * u * 2.0).sin();
            let mut q = Pose::default();
            step(&mut q, u, if flipper { 0.25 } else { 0.4 });
            q.turn("pelvis", [0.0, 0.0, 0.15 * waddle * (TAU * u).sin()])
                .turn("neck", [0.15 * bob * (1.0 - waddle), 0.0, 0.0])
                .turn("head", [-0.1 * bob * (1.0 - waddle), 0.0, 0.0])
                .lift([0.0, 0.03 * bob.abs(), 0.0]);
            merge(&f, q)
        },
    ));
    // Running low, head out, the wings half open for balance.
    let s = sp.clone();
    clips.push(Posed::new(
        "Run_Fwd_Loop",
        0.5,
        if flipper { 2.5 } else { 5.0 },
        move |t| {
            let u = t / 0.5;
            let half = if flipper { fold(&s, 0.7) } else { fold(&s, 0.55) };
            let mut q = Pose::default();
            step(&mut q, u, 0.7);
            if !flipper {
                flap(&mut q, u * 2.0, 0.15, 0.0);
            }
            q.turn(
                "pelvis",
                [
                    0.3 * level + 0.2 * waddle * (TAU * u).sin() * 0.0,
                    0.0,
                    0.2 * waddle * (TAU * u).sin(),
                ],
            )
            .turn("neck", [0.2, 0.0, 0.0])
            .turn("head", [-0.3 * level, 0.0, 0.0])
            .lift([0.0, 0.08 * (TAU * u).sin().abs(), 0.0]);
            merge(&half, q)
        },
    ));
    // The head drawn back, then struck down and forward, the beak open, and back.
    let f = folded.clone();
    clips.push(Posed::new("Peck", 0.8, 0.0, move |t| {
        let u = t / 0.8;
        let draw = hump(u, 0.0, 0.25, 0.3, 0.4);
        let strike = hump(u, 0.3, 0.45, 0.55, 0.9);
        let open = hump(u, 0.25, 0.35, 0.45, 0.55);
        let mut q = Pose::default();
        q.turn("pelvis", [0.35 * strike - 0.1 * draw, 0.0, 0.0])
            .turn("neck", [-0.3 * draw + 0.6 * strike, 0.0, 0.0])
            .turn("head", [0.3 * strike, 0.0, 0.0])
            .turn("jaw", [0.5 * open, 0.0, 0.0])
            .lift([0.0, 0.0, 0.25 * strike]);
        merge(&f, q)
    }));
    // Wings flung wide and up, head high, the beak open.
    let s = sp.clone();
    clips.push(Posed::new("Cry", 1.8, 0.0, move |t| {
        let u = t / 1.8;
        let up = hump(u, 0.0, 0.25, 0.75, 1.0);
        let open = fold(&s, 1.0 - up);
        let call = up * (0.6 + 0.4 * (TAU * u * 4.0).sin());
        let mut q = Pose::default();
        q.both(
            "wing_01",
            [
                -(PI / 2.0 + tilt) * 0.95 * (1.0 - up),
                0.0,
                1.5 * (1.0 - up) + 0.5 * up,
            ],
        );
        q.turn("pelvis", [-0.15 * up, 0.0, 0.0])
            .turn("neck", [-0.3 * up, 0.0, 0.0])
            .turn("head", [-0.4 * up, 0.0, 0.0])
            .turn("jaw", [0.6 * call, 0.0, 0.0])
            .turn("tail", [-0.3 * up, 0.0, 0.0]);
        merge(&open, q)
    }));
    let s = sp.clone();
    clips.push(Posed::new("Hit", 0.5, 0.0, move |t| {
        let q0 = hump(t / 0.5, 0.0, 0.15, 0.3, 1.0);
        let mut q = Pose::default();
        q.turn("pelvis", [-0.3 * q0, 0.0, 0.0])
            .turn("neck", [-0.4 * q0, 0.0, 0.0])
            .turn("head", [-0.3 * q0, 0.0, 0.0])
            .lift([0.0, 0.0, -0.25 * q0]);
        merge(&fold(&s, 1.0 - 0.5 * q0), q)
    }));
    // Down onto its side, the wing half open, the legs drawn up.
    let s = sp.clone();
    clips.push(Posed::new("Death", 1.6, 0.0, move |t| {
        let u = t / 1.6;
        let fall = ease(u / 0.55);
        let flail = hump(u, 0.0, 0.1, 0.25, 0.45);
        let mut q = Pose::default();
        if !flipper {
            flap(&mut q, u * 4.0, 0.5 * flail, 0.0);
        }
        q.turn("pelvis", [-0.3 * fall, 0.0, 1.45 * fall])
            .turn("neck", [0.3 * fall, 0.0, 0.0])
            .turn("head", [0.4 * fall, 0.0, 0.0]);
        q.both("thigh", [-0.7 * fall, 0.0, 0.0]);
        q.both("shin", [1.2 * fall, 0.0, 0.0]);
        q.lift([0.0, -(rest - fat * 0.9) * fall, 0.0]);
        merge(&fold(&s, 1.0 - 0.4 * fall), q)
    }));
    if flipper {
        // Down onto its belly, sliding forward, flippers back, and up again.
        let s = sp.clone();
        clips.push(Posed::new("Slide", 2.0, 0.0, move |t| {
            let u = t / 2.0;
            let down = hump(u, 0.0, 0.2, 0.75, 1.0);
            let mut q = Pose::default();
            q.turn("pelvis", [1.4 * down, 0.0, 0.0])
                .turn("head", [-down, 0.0, 0.0]);
            q.both("wing_01", [0.0, 0.6 * down, -0.4 * (1.0 - down)]);
            q.both("thigh", [1.2 * down, 0.0, 0.0]);
            q.lift([0.0, -(rest - fat * 0.85) * down, 2.5 * ease((u - 0.1) / 0.7)]);
            merge(&fold(&s, 1.0 - 0.6 * down), q)
        }));
        return clips;
    }
    // Up off the ground on beating wings, feet thrust forward, down onto what's ahead.
    let s = sp.clone();
    let flightless = sp.truthy("flightless");
    clips.push(Posed::new("Pounce", 1.4, 0.0, move |t| {
        let u = t / 1.4;
        let air = hump(u, 0.1, 0.35, 0.6, 0.85);
        let reach = hump(u, 0.35, 0.5, 0.65, 0.8);
        let spread = fold(&s, 1.0 - air);
        let mut q = Pose::default();
        flap(&mut q, u * 4.0, 0.8 * air, 0.0);
        q.turn("pelvis", [-0.3 * reach, 0.0, 0.0]);
        q.both("thigh", [-reach, 0.0, 0.0]);
        q.both("shin", [-0.4 * reach, 0.0, 0.0]);
        q.turn("head", [0.2 * reach, 0.0, 0.0]).lift([
            0.0,
            if flightless { 0.6 } else { 1.4 } * air,
            1.2 * ease((u - 0.2) / 0.55),
        ]);
        merge(&spread, q)
    }));
    if !flightless {
        // Up high on beating wings, body level, legs tucked back.
        let flying = move |u: f64, amount: f64| {
            let mut q = Pose::default();
            flap(&mut q, u, amount, 0.0);
            q.turn("pelvis", [level, 0.0, 0.0])
                .turn("neck", [-0.4 * level, 0.0, 0.0])
                .turn("head", [-0.5 * level, 0.0, 0.0]);
            q.both("thigh", [1.3, 0.0, 0.0]);
            q.both("shin", [0.8, 0.0, 0.0]);
            q.turn("tail", [-0.2, 0.0, 0.0])
                .lift([0.0, 3.0 + 0.2 * (TAU * u).sin(), 0.0]);
            q
        };
        clips.push(Posed::new("Fly_Loop", 0.7, 14.0, move |t| flying(t / 0.7, 0.75)));
        clips.push(Posed::new("Hover_Loop", 0.5, 0.0, move |t| flying(t / 0.5, 0.9)));
    }
    clips
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    shape(look, bodies).map(|sp| bird_poses(&sp)).unwrap_or_default()
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = shape(look, bodies) else {
        return Vec::new();
    };
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        (
            "fly",
            if sp.truthy("flightless") {
                None
            } else {
                Some("Fly_Loop")
            },
        ),
        ("attack", Some("Peck")),
        (
            "bigAttack",
            Some(if sp.truthy("flipper") { "Slide" } else { "Pounce" }),
        ),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some("Cry")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_birds_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["bird"]);
}
