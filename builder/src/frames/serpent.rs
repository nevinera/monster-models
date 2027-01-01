//! Serpents, a port of the old client's `character/serpent.js`: a long body on the ground behind
//! the pelvis, a neck rising ahead of it to the head, the jaw on its own bone and a `mouth` bone at
//! the tip of the snout. A cobra spreads a hood from its neck. A centipede runs on a pair of short
//! legs at every joint, fangs before its head; a great worm's head is a round mouth ringed with
//! teeth, rearing up out of the sand; an eel has a fin along its back and swims; a coatl has
//! feathered wings and a crest, and flies. A grub, a caterpillar, is fat and round along its
//! whole length and stands a little off the ground on stubby feet, a small round head low at
//! its front; it crawls by humps running forward along its back.
//!
//! A look gives its height (to the top of the raised head), build (thicker or thinner), head (its
//! head's size) and its coloration. Shapes are in the species' own feet, scaled to the look's
//! height. Each faces +z, lying on y = 0, its left toward +x.

use std::f64::consts::PI;

use super::super::bodies::Bodies;
use super::super::body::BodyMesh;
use super::super::look::Look;
use super::super::math::{add, js_round, mul};
use super::super::paint::Painter;
use super::{Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, joint, mirrored, shape_of};

/// The areas its faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[(
    "everything",
    &["scales", "belly", "markings", "eyes", "dark", "teeth"],
)];

const BODY: [&str; 10] = [
    "body_01", "body_02", "body_03", "body_04", "body_05", "body_06", "body_07", "body_08", "body_09",
    "body_10",
];

/// A look's species: its body's shape, or a snake's.
fn serpent_of(look: &Look, bodies: &Bodies) -> Option<Shape> {
    shape_of(bodies, &look.body, &["serpent"], "snake")
}

/// The skeleton for a species, in its own feet.
fn joints(sp: &Shape) -> Vec<Joint> {
    let (r, segment, rise) = (
        sp.n("r", f64::NAN),
        sp.n("segment", f64::NAN),
        sp.n("rise", f64::NAN),
    );
    let size = sp.n("head", f64::NAN);
    if sp.truthy("grub") {
        return grub_joints(r, segment, rise, size);
    }
    let head = [0.0, r + rise, 2.7];
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, r, 0.0]),
        joint("neck_01", Some("pelvis"), [0.0, r + 0.1 * rise, 1.2]),
        joint("neck_02", Some("neck_01"), [0.0, r + 0.42 * rise, 2.0]),
        joint("neck_03", Some("neck_02"), [0.0, r + 0.78 * rise, 2.45]),
        joint("head", Some("neck_03"), head),
        joint("jaw", Some("head"), add(head, mul([0.0, -0.12, 0.05], size))),
        joint("mouth", Some("head"), add(head, mul([0.0, -0.1, 0.95], size))),
    ];
    for (i, name) in BODY.iter().enumerate() {
        let parent = if i > 0 { BODY[i - 1] } else { "pelvis" };
        out.push(joint(
            *name,
            Some(parent),
            [0.0, r * (1.0 - 0.06 * i as f64), -segment * (i as f64 + 1.0)],
        ));
    }
    out.push(joint("tail_end", Some("body_10"), [0.0, 0.06, -segment * 11.2]));
    // A pair of legs at the pelvis and every body joint.
    if sp.truthy("legs") {
        for (i, parent) in std::iter::once("pelvis")
            .chain(BODY[..9].iter().copied())
            .enumerate()
        {
            out.push(joint(
                format!("leg_{i}_l"),
                Some(parent),
                [r * 0.7, r * 0.6, -segment * i as f64],
            ));
        }
    }
    // Wings from the top of the neck's base: shoulder, then wrist.
    if sp.truthy("wings") {
        out.push(joint(
            "wing_01_l",
            Some("neck_01"),
            [r * 0.8, r + 0.18 * rise, 1.3],
        ));
        out.push(joint(
            "wing_02_l",
            Some("wing_01_l"),
            [r * 0.8 + 3.0, r + 0.18 * rise + 1.4, 0.8],
        ));
    }
    out
}

/// A grub's skeleton: every joint a segment apart and all at the same height, its feet under
/// it, the neck rising a little to the head.
fn grub_joints(r: f64, segment: f64, rise: f64, size: f64) -> Vec<Joint> {
    let y = r * (1.0 + GRUB_FEET);
    let head = [0.0, y + rise, 3.7 * segment];
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, y, 0.0]),
        joint("neck_01", Some("pelvis"), [0.0, y + 0.15 * rise, segment]),
        joint("neck_02", Some("neck_01"), [0.0, y + 0.45 * rise, 2.0 * segment]),
        joint("neck_03", Some("neck_02"), [0.0, y + 0.8 * rise, 3.0 * segment]),
        joint("head", Some("neck_03"), head),
        joint("jaw", Some("head"), add(head, mul([0.0, -0.2, 0.3], size))),
        joint("mouth", Some("head"), add(head, mul([0.0, -0.2, 0.6], size))),
    ];
    for (i, name) in BODY.iter().enumerate() {
        let parent = if i > 0 { BODY[i - 1] } else { "pelvis" };
        out.push(joint(*name, Some(parent), [0.0, y, -segment * (i as f64 + 1.0)]));
    }
    out.push(joint(
        "tail_end",
        Some("body_10"),
        [0.0, y - 0.1 * r, -segment * 10.6],
    ));
    out
}

/// How far a grub's body stands off the ground on its feet, against its girth.
const GRUB_FEET: f64 = 0.3;

fn tall_of(sp: &Shape) -> f64 {
    let feet = if sp.truthy("grub") { GRUB_FEET } else { 0.0 };
    sp.n("r", f64::NAN) * (1.0 + feet) + sp.n("rise", f64::NAN) + 0.3 * sp.n("head", f64::NAN)
}

/// The mesh of a look, and the scale its clips move the pelvis by.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = serpent_of(look, bodies)?;
    let r = sp.n("r", f64::NAN);
    let s = look.height / tall_of(&sp);
    let canonical = mirrored(&joints(&sp), 1.0);
    let build = 0.8 + 0.4 * look.build;
    let big = sp.n("head", f64::NAN) * (0.8 + 0.4 * look.head);
    let shape = crate::frames::beast::serpent::SerpentShape {
        r: r as f32,
        build: build as f32,
        big: big as f32,
        markings: sp.text("markings").unwrap_or("").to_string(),
        hood: sp.truthy("hood"),
        legs: sp.truthy("legs"),
        fangs: sp.truthy("fangs"),
        fin: sp.truthy("fin"),
        wings: sp.truthy("wings"),
        crest: sp.truthy("crest"),
        maw: sp.truthy("maw"),
        grub: sp.truthy("grub"),
        s,
    };
    let painter = Painter::for_frame(look, bodies, AREA_GROUPS, look.height / s);
    Some(crate::frames::beast::serpent::mesh(&shape, &painter, &canonical))
}

/// The body's bones bent side to side in a wave running back down it, at phase `u`, each `lag`
/// behind the one before; the neck turns back against the pelvis so the head keeps looking ahead.
fn wave(u: f64, amount: f64, lag: f64, lift: f64) -> Pose {
    let mut q = Pose::default();
    q.turn("pelvis", [0.0, amount * 0.6 * (TAU * u).sin(), 0.0])
        .turn("neck_01", [lift, -amount * 0.5 * (TAU * u).sin(), 0.0]);
    for (i, name) in BODY.iter().enumerate() {
        q.turn(
            name,
            [0.0, amount * (TAU * u - lag * (i as f64 + 1.0)).sin(), 0.0],
        );
    }
    q
}

/// The neck bent by `x` (down) and `y` (aside).
fn neck_bend(q: &mut Pose, x: f64, y: f64) {
    q.turn("neck_01", [x * 0.45, y * 0.3, 0.0])
        .turn("neck_02", [x * 0.35, y * 0.35, 0.0])
        .turn("neck_03", [x * 0.2, y * 0.35, 0.0]);
}

/// Wings beating, at phase `u`, by `amount`; folded back at 0.
fn flap(q: &mut Pose, u: f64, amount: f64) {
    let beat = (TAU * u * 2.0).sin();
    q.turn("wing_01_l", [0.0, 0.0, amount * beat])
        .turn("wing_01_r", [0.0, 0.0, -amount * beat])
        .turn("wing_02_l", [0.0, 0.0, 0.4 * amount * beat])
        .turn("wing_02_r", [0.0, 0.0, -0.4 * amount * beat]);
}

/// How long each clip lasts, its pose at each moment, and its speed along the ground in the
/// species' own feet a second.
fn serpent_poses(sp: &Shape) -> Vec<Posed> {
    let k = sp.n("segment", f64::NAN) / 1.6;
    let rise = sp.n("rise", f64::NAN) / 2.6;
    let mut clips = vec![
        Posed::new("Idle_Loop", 4.0, 0.0, |t| {
            let u = t / 4.0;
            let mut q = wave(u, 0.05, 0.6, 0.0);
            neck_bend(&mut q, 0.04 * (TAU * u * 2.0).sin(), 0.25 * (TAU * u).sin());
            q.turn("head", [0.0, -0.15 * (TAU * u).sin(), 0.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.8, 5.0 * k, move |t| {
            let u = t / 1.8;
            let mut q = wave(u, 0.32, 0.9, 0.0);
            let n1 = q.get("neck_01").unwrap()[1];
            q.turn("neck_01", [0.15, n1, 0.0])
                .turn("neck_02", [0.05, 0.0, 0.0])
                .lift([0.25 * k * (TAU * u).sin(), 0.0, 0.0]);
            q
        }),
        // Low and fast, the head down and out ahead.
        Posed::new("Run_Fwd_Loop", 0.9, 13.0 * k, move |t| {
            let u = t / 0.9;
            let mut q = wave(u, 0.42, 0.9, 0.0);
            let n1 = q.get("neck_01").unwrap()[1];
            neck_bend(&mut q, 0.6, 0.0);
            q.turn("neck_01", [0.27, n1, 0.0])
                .turn("head", [-0.3, 0.0, 0.0])
                .lift([0.35 * k * (TAU * u).sin(), -0.05 * k, 0.0]);
            q
        }),
        // Drawn back into an S, then thrown forward and down, the jaw wide, then shut and back.
        Posed::new("Strike", 1.0, 0.0, move |t| {
            let u = t / 1.0;
            let coil = hump(u, 0.0, 0.3, 0.32, 0.42);
            let strike = hump(u, 0.32, 0.45, 0.55, 0.95);
            let open = hump(u, 0.2, 0.35, 0.5, 0.58);
            let mut q = wave(0.25, 0.12 * coil, 0.9, 0.0);
            q.turn("neck_01", [-0.25 * coil + 0.55 * strike, 0.0, 0.0])
                .turn("neck_02", [0.5 * coil + 0.3 * strike, 0.0, 0.0])
                .turn("neck_03", [-0.5 * coil + 0.1 * strike, 0.0, 0.0])
                .turn("head", [0.2 * coil - 0.25 * strike, 0.0, 0.0])
                .turn("jaw", [1.1 * open, 0.0, 0.0])
                .lift([0.0, 0.0, (-0.4 * coil + 1.5 * strike) * k]);
            q
        }),
        // The body thrown round in a coil ahead of it, rising as it wraps, squeezing, then letting go.
        Posed::new("Constrict", 3.0, 0.0, move |t| {
            let u = t / 3.0;
            let wrap = hump(u, 0.0, 0.3, 0.8, 1.0);
            let squeeze = wrap * (0.5 + 0.5 * (TAU * u * 3.0).sin());
            let mut q = Pose::default();
            q.turn("pelvis", [0.0, 0.9 * wrap, 0.0]);
            neck_bend(&mut q, 0.3 * wrap, -1.2 * wrap);
            q.turn("head", [-0.2 * squeeze, 0.0, 0.0])
                .turn("jaw", [0.5 * squeeze, 0.0, 0.0]);
            for (i, name) in BODY.iter().enumerate() {
                q.turn(
                    name,
                    [
                        -0.12 * wrap,
                        (0.62 - 0.03 * squeeze) * wrap * if i < 2 { 0.6 } else { 1.0 },
                        0.05 * wrap,
                    ],
                );
            }
            q.lift([0.0, 0.2 * wrap * k, 1.5 * wrap * k]);
            q
        }),
        // Up high, the head drawn back, the jaw wide and the head swaying, then down again.
        Posed::new("Hiss", 2.4, 0.0, move |t| {
            let u = t / 2.4;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let open = hump(u, 0.15, 0.25, 0.7, 0.8);
            let sway = 0.2 * (TAU * u * 2.0).sin() * up;
            let mut q = wave(u, 0.06, 0.9, 0.0);
            q.turn("neck_01", [-0.35 * up * rise, sway, 0.0])
                .turn("neck_02", [-0.2 * up, sway, 0.0])
                .turn("neck_03", [0.25 * up, 0.0, 0.0])
                .turn("head", [0.2 * up, -sway, 0.0])
                .turn("jaw", [0.9 * open, 0.0, 0.0])
                .lift([0.0, 0.0, -0.3 * up * k]);
            q
        }),
        Posed::new("Hit", 0.55, 0.0, move |t| {
            let q0 = hump(t / 0.55, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            neck_bend(&mut q, -0.4 * q0, 0.5 * q0);
            q.turn("head", [-0.3 * q0, 0.0, 0.0])
                .turn("jaw", [0.4 * q0, 0.0, 0.0])
                .turn("body_02", [0.0, 0.2 * q0, 0.0])
                .turn("body_04", [0.0, -0.2 * q0, 0.0])
                .lift([0.0, 0.0, -0.3 * q0 * k]);
            q
        }),
        // The neck falls to the ground, then the body writhes and rolls over, belly up.
        Posed::new("Death", 2.4, 0.0, move |t| {
            let u = t / 2.4;
            let fall = ease(u / 0.35);
            let roll = ease((u - 0.3) / 0.5);
            let writhe = hump(u, 0.2, 0.35, 0.6, 0.9);
            let mut q = wave(u * 2.0, 0.35 * writhe, 0.9, 0.0);
            q.turn("pelvis", [0.0, 0.3 * writhe * (TAU * u * 2.0).sin(), 2.6 * roll]);
            neck_bend(&mut q, 1.1 * fall, 0.4 * roll);
            q.turn("head", [0.3 * fall, 0.0, 0.0])
                .turn("jaw", [0.5 * roll, 0.0, 0.0])
                .lift([0.0, -0.1 * roll * k, 0.0]);
            q
        }),
    ];
    if sp.truthy("wings") {
        let lift = sp.n("rise", f64::NAN);
        // Up off the ground, the body rippling behind, the neck forward, wings beating.
        clips.push(Posed::new("Fly_Loop", 1.2, 16.0 * k, move |t| {
            let u = t / 1.2;
            let mut q = wave(u, 0.25, 0.9, 0.0);
            neck_bend(&mut q, 0.5, 0.0);
            q.turn("head", [-0.3, 0.0, 0.0]);
            flap(&mut q, u, 0.8);
            q.lift([0.0, lift * 0.9 + 0.4 * (TAU * u).sin(), 0.0]);
            q
        }));
    }
    if sp.truthy("maw") {
        let (r, rise) = (sp.n("r", f64::NAN), sp.n("rise", f64::NAN));
        // Up out of the ground: from under it, the body rising and the mouth gaping.
        clips.push(Posed::new("Emerge", 2.4, 0.0, move |t| {
            let u = t / 2.4;
            let up = ease(u / 0.55);
            let open = hump(u, 0.4, 0.55, 0.85, 1.0);
            let mut q = wave(u, 0.08, 0.9, 0.0);
            q.turn("neck_01", [-0.2 * open, 0.0, 0.0])
                .turn("jaw", [0.6 * open, 0.0, 0.0])
                .lift([0.0, -(r + rise) * (1.0 - up), 0.0]);
            q
        }));
        // Rearing high, then down headfirst into the ground ahead, and back up out of it.
        clips.push(Posed::new("Burrow", 2.6, 0.0, move |t| {
            let u = t / 2.6;
            let rear = hump(u, 0.0, 0.2, 0.25, 0.4);
            let dive = hump(u, 0.3, 0.5, 0.6, 0.95);
            let mut q = Pose::default();
            neck_bend(&mut q, -0.3 * rear + 1.4 * dive, 0.0);
            q.turn("jaw", [0.6 * hump(u, 0.1, 0.25, 0.4, 0.5), 0.0, 0.0])
                .lift([0.0, 0.1 * rear * rise - 0.6 * dive * rise, 0.3 * dive * rise]);
            q
        }));
    }
    if sp.truthy("fin") {
        // A shudder through the whole body, a shock to what's near.
        clips.push(Posed::new("Shock", 1.4, 0.0, |t| {
            let u = t / 1.4;
            let on = hump(u, 0.1, 0.2, 0.8, 0.9);
            let mut q = wave(u * 12.0, 0.08 * on, 0.4, 0.0);
            q.turn("jaw", [0.5 * on, 0.0, 0.0]);
            neck_bend(&mut q, -0.2 * on, 0.0);
            q.lift([0.0, 0.05 * on * (TAU * u * 15.0).sin(), 0.0]);
            q
        }));
    }
    clips
}

/// What a serpent's legs and wings do through every clip: legs stepping in a wave down the body
/// as it moves, ticking over when it's still, and wings folded along the body unless it flies.
fn with_limbs(sp: &Shape, posed: Posed) -> Posed {
    let (legs, wings) = (sp.truthy("legs"), sp.truthy("wings"));
    if !legs && !wings {
        return posed;
    }
    let moving = match posed.name.as_str() {
        "Walk_Loop" => 2.0,
        "Run_Fwd_Loop" => 4.0,
        _ => 0.5,
    };
    let flying = posed.name == "Fly_Loop";
    let duration = posed.duration;
    let pose = posed.pose;
    Posed {
        pose: Box::new(move |t| {
            let mut q = pose(t);
            let u = t / duration;
            if legs {
                for i in 0..10 {
                    let a = js_round(moving) * TAU * u - 0.8 * i as f64;
                    q.turn(
                        &format!("leg_{i}_l"),
                        [0.0, 0.35 * a.sin(), 0.2 * a.cos().max(0.0)],
                    );
                    q.turn(
                        &format!("leg_{i}_r"),
                        [0.0, 0.35 * (a + PI).sin(), -0.2 * (a + PI).cos().max(0.0)],
                    );
                }
            }
            if wings && !flying {
                q.turn("wing_01_l", [0.0, 0.9, -0.9])
                    .turn("wing_01_r", [0.0, -0.9, 0.9])
                    .turn("wing_02_l", [0.0, 0.6, -0.4])
                    .turn("wing_02_r", [0.0, -0.6, 0.4]);
            }
            q
        }),
        ..posed
    }
}

/// A grub's body in humps running forward along it, at phase `u`, `humps` to a loop, each
/// `high` (in the species' feet) and `long` joints long: each joint lifted as its hump passes,
/// and each bone turned to carry the body over it, the head kept level.
fn inch(u: f64, humps: f64, high: f64, long: f64, segment: f64) -> Pose {
    let lag = PI / long;
    // Joint j's height: j from the pelvis back, negative up the neck to the head.
    let h = |j: f64| high * (TAU * humps * u + lag * (j + 4.0)).sin().max(0.0).powi(2);
    // How far the stretch from joint a to joint b turns from level: up behind the pelvis lifts
    // what's behind it, and down ahead of it lowers what's ahead.
    let slope = |a: f64, b: f64| (h(b) - h(a)).atan2(segment) * if b > a { 1.0 } else { -1.0 };
    let mut q = Pose::default();
    // The pelvis sits between the stretch behind it and the one ahead.
    let pelvis = 0.5 * (slope(0.0, 1.0) + slope(0.0, -1.0));
    q.turn("pelvis", [pelvis, 0.0, 0.0]);
    let mut was = pelvis;
    for (i, name) in BODY.iter().enumerate() {
        let j = i as f64 + 1.0;
        let now = slope(j, j + 1.0);
        q.turn(name, [now - was, 0.0, 0.0]);
        was = now;
    }
    let mut was = pelvis;
    for (i, name) in ["neck_01", "neck_02", "neck_03"].iter().enumerate() {
        let j = -(i as f64 + 1.0);
        let now = slope(j, j - 1.0);
        q.turn(name, [now - was, 0.0, 0.0]);
        was = now;
    }
    q.turn("head", [-was, 0.0, 0.0]);
    q.lift([0.0, h(0.0), 0.0]);
    q
}

/// A grub's clips: crawling in humps, rearing up with its mandibles wide, a bite, a flinch, and
/// curling up on its side as it dies.
fn grub_poses(sp: &Shape) -> Vec<Posed> {
    let segment = sp.n("segment", f64::NAN);
    let r = sp.n("r", f64::NAN);
    vec![
        Posed::new("Idle_Loop", 4.0, 0.0, move |t| {
            let u = t / 4.0;
            let mut q = inch(u, 1.0, 0.04 * r, 4.0, segment);
            neck_bend(&mut q, 0.0, 0.3 * (TAU * u).sin());
            q.turn("head", [0.1 * (TAU * u * 2.0).sin(), -0.2 * (TAU * u).sin(), 0.0])
                .turn("jaw", [0.15 * (TAU * u * 2.0).sin().max(0.0), 0.0, 0.0]);
            q
        }),
        Posed::new("Walk_Loop", 1.6, 1.4 * segment / 1.6 * 2.0, move |t| {
            inch(t / 1.6, 1.0, 0.45 * r, 3.5, segment)
        }),
        Posed::new("Run_Fwd_Loop", 0.8, 1.6 * segment / 0.8 * 2.0, move |t| {
            inch(t / 0.8, 1.0, 0.6 * r, 3.0, segment)
        }),
        // The front drawn up and back, then thrown down at what's ahead, mandibles snapping.
        Posed::new("Bite", 0.9, 0.0, move |t| {
            let u = t / 0.9;
            let draw = hump(u, 0.0, 0.3, 0.32, 0.42);
            let bite = hump(u, 0.32, 0.45, 0.6, 1.0);
            let open = hump(u, 0.1, 0.3, 0.42, 0.5);
            let mut q = Pose::default();
            q.turn("pelvis", [-0.25 * draw + 0.1 * bite, 0.0, 0.0])
                .turn("body_01", [0.25 * draw - 0.1 * bite, 0.0, 0.0]);
            neck_bend(&mut q, -0.6 * draw + 0.8 * bite, 0.0);
            q.turn("head", [0.3 * draw - 0.2 * bite, 0.0, 0.0])
                .turn("jaw", [0.8 * open, 0.0, 0.0])
                .lift([0.0, 0.0, (-0.3 * draw + 0.8 * bite) * segment]);
            q
        }),
        // Its front third reared up off the ground, swaying, the true legs up and mandibles wide.
        Posed::new("Rear", 2.2, 0.0, move |t| {
            let u = t / 2.2;
            let up = hump(u, 0.0, 0.25, 0.75, 1.0);
            let sway = 0.25 * (TAU * u * 2.0).sin() * up;
            let mut q = Pose::default();
            q.turn("pelvis", [-0.55 * up, sway * 0.4, 0.0])
                .turn("body_01", [0.55 * up, -sway * 0.4, 0.0]);
            neck_bend(&mut q, -0.5 * up, sway);
            q.turn("head", [0.75 * up, -sway, 0.0])
                .turn("jaw", [0.7 * hump(u, 0.15, 0.3, 0.7, 0.8), 0.0, 0.0]);
            q
        }),
        Posed::new("Hit", 0.55, 0.0, move |t| {
            let q0 = hump(t / 0.55, 0.0, 0.2, 0.35, 1.0);
            let mut q = Pose::default();
            neck_bend(&mut q, -0.35 * q0, 0.4 * q0);
            q.turn("head", [-0.2 * q0, 0.0, 0.0])
                .turn("body_02", [0.0, 0.15 * q0, 0.0])
                .turn("body_04", [0.0, -0.15 * q0, 0.0])
                .lift([0.0, 0.0, -0.3 * q0 * segment]);
            q
        }),
        // Over onto its side, curling round into a ring.
        Posed::new("Death", 2.4, 0.0, move |t| {
            let u = t / 2.4;
            let roll = ease(u / 0.45);
            let curl = ease((u - 0.2) / 0.6);
            let writhe = hump(u, 0.05, 0.2, 0.35, 0.5) * (TAU * u * 4.0).sin();
            let mut q = Pose::default();
            q.turn("pelvis", [0.0, 0.2 * writhe, 1.35 * roll]);
            for name in BODY {
                q.turn(name, [0.0, 0.38 * curl + 0.1 * writhe, 0.0]);
            }
            for name in ["neck_01", "neck_02", "neck_03"] {
                q.turn(name, [0.0, -0.38 * curl, 0.0]);
            }
            q.turn("head", [0.3 * curl, -0.3 * curl, 0.0])
                .lift([0.0, -GRUB_FEET * r * roll, 0.0]);
            q
        }),
    ]
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let Some(sp) = serpent_of(look, bodies) else {
        return Vec::new();
    };
    if sp.truthy("grub") {
        return grub_poses(&sp);
    }
    serpent_poses(&sp)
        .into_iter()
        .map(|p| with_limbs(&sp, p))
        .collect()
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = serpent_of(look, bodies) else {
        return Vec::new();
    };
    if sp.truthy("grub") {
        return vec![
            ("idle", Some("Idle_Loop")),
            ("walk", Some("Walk_Loop")),
            ("run", Some("Run_Fwd_Loop")),
            ("fly", None),
            ("attack", Some("Bite")),
            ("bigAttack", None),
            ("cast", None),
            ("shoot", None),
            ("breath", None),
            ("battleCry", Some("Rear")),
            ("hit", Some("Hit")),
            ("death", Some("Death")),
        ];
    }
    let (big, cry) = if sp.truthy("maw") {
        ("Burrow", "Emerge")
    } else if sp.truthy("fin") {
        ("Shock", "Hiss")
    } else {
        ("Constrict", "Hiss")
    };
    vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("fly", sp.truthy("wings").then_some("Fly_Loop")),
        ("attack", Some("Strike")),
        ("bigAttack", Some(big)),
        ("cast", None),
        ("shoot", None),
        ("breath", None),
        ("battleCry", Some(cry)),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
    ]
}

#[cfg(test)]
#[test]
fn every_serpents_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["serpent"]);
}
