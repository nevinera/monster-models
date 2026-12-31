//! Four-legged bodies, a port of the old client's `character/quadruped.js`, in families that
//! move differently: canine (up on its toes: wolves, rats), feline (low and heavy-shouldered,
//! slinking, the head carried low: the big cats), ursine (flat-footed and heavy: bears), hoofed
//! (stags, boars, horses), lizard (legs out to the sides, the spine swinging as it walks) and
//! pachyderm (straight pillar legs, a rolling walk that never leaves the ground, ears that flap:
//! elephants). Each species is a family and a shape: how long and tall, how thick, its head, ears,
//! tail, feet and extras. The skeleton and a low-poly skin over it come from the shape, as a
//! person's body is built, and the clips from the family, made here rather than baked.
//!
//! A look gives its height (to the top of the skull), build (thicker or thinner), limbs (its legs'
//! thickness), head (its head's size) and its coloration.
//!
//! Shapes are in the species' own feet, scaled to the look's height. Each faces +z, its feet on
//! y = 0, its left toward +x.
//!
//! A shape's settings: H, the back's height; L, hip to shoulder; w, how far out the legs are;
//! neck, the head's joint from the shoulders, [up, forward]; head, its size; muzzle, how long the
//! face is; pitch, how far the face tips down; girth, [across, deep]; neckGirth and limb,
//! thickness; hump, a rise over the shoulders; jaw, how much deeper the lower jaw is than usual;
//! trunk and ivory, an elephant's; rump, the hips' height to the shoulders'; ruff, a mane round
//! the neck; breath, a mouth bone and a breath; horns, a goat's or a cow's; beard, a goat's;
//! noseHorn; wide, how much wider the muzzle is; shaggy, a coat of long hair over the body; shell,
//! a turtle's; beak and feathered, a beaked head; knuckles, walking on its fists; cap, a mushroom's
//! cap over its back; heads, how many necks and heads it has, fanned out from its shoulders;
//! chimera, a goat's head and a dragon's beside its own, a dragon's wings and a scorpion's tail;
//! hop, it hops to walk and run.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

use serde_json::Value;

use super::super::bodies::Bodies;
use super::super::body::{BodyMesh, Bone, flesh_wear_of};
use super::super::look::Look;
use super::super::math::{V3, add, js_round, lerp, mul, sub};
use super::super::mesh::{Bones, MeshOut, Paint, PathOpts, Ring, TubeOpts, bone};
use super::super::paint::Painter;
use super::{
    Joint, Pose, Posed, Roles, Shape, TAU, ease, hump, index_of, joint, mirrored, scaled, shape_of, tag,
    turned_y,
};

/// The skeletons this frame builds.
const FAMILIES: &[&str] = &["canine", "feline", "ursine", "hoofed", "lizard", "pachyderm"];

/// The areas a four-legged body's faces are tagged with, in named groups.
const AREA_GROUPS: &[(&str, &[&str])] = &[
    ("body", &["coat", "back", "belly"]),
    ("head", &["face", "crown", "muzzle", "jaw", "nose", "ears"]),
    ("limbs", &["legs", "shins", "paws", "hooves"]),
    ("tails", &["tail", "tailTip", "tuft"]),
    ("bone", &["horns", "antlers", "tusks"]),
    ("upper", &["back", "crown", "ears", "mane", "spines", "tails"]),
    ("lower", &["belly", "muzzle", "jaw", "limbs"]),
    (
        "everything",
        &[
            "body", "head", "limbs", "tails", "bone", "mane", "beard", "spines", "eyes", "pupils", "shell",
            "plastron", "cap", "gills", "trunk", "beak",
        ],
    ),
];

/// The top of the skull above the head's joint, for a head of size 1.
const SKULL_TOP: f64 = 0.32;

/// A species' shape, its settings read once.
#[derive(Debug, Clone)]
struct Species {
    family: String,
    h: f64,
    full_h: f64,
    l: f64,
    w: f64,
    neck: [f64; 2],
    head: f64,
    muzzle: f64,
    pitch: f64,
    girth: [f64; 2],
    neck_girth: f64,
    limb: f64,
    hump: Option<f64>,
    jaw: Option<f64>,
    rump: Option<f64>,
    reach: Option<f64>,
    wide: Option<f64>,
    heads: Option<f64>,
    ears: String,
    tail: String,
    feet: String,
    horns: String,
    ivory: Option<Value>,
    shell: Option<Value>,
    flags: Shape,
}

impl Species {
    fn of(sp: Shape) -> Self {
        let pair = |key: &str| {
            let v = sp.nums(key);
            [
                v.first().copied().unwrap_or(f64::NAN),
                v.get(1).copied().unwrap_or(f64::NAN),
            ]
        };
        let text = |key: &str| sp.text(key).unwrap_or("").to_string();
        Self {
            family: sp.family.clone(),
            h: sp.n("H", f64::NAN),
            full_h: sp.n("H", f64::NAN),
            l: sp.n("L", f64::NAN),
            w: sp.n("w", f64::NAN),
            neck: pair("neck"),
            head: sp.n("head", f64::NAN),
            muzzle: sp.n("muzzle", f64::NAN),
            pitch: sp.n("pitch", f64::NAN),
            girth: pair("girth"),
            neck_girth: sp.n("neckGirth", f64::NAN),
            limb: sp.n("limb", f64::NAN),
            hump: sp.num("hump"),
            jaw: sp.num("jaw"),
            rump: sp.num("rump"),
            reach: sp.num("reach"),
            wide: sp.num("wide"),
            heads: sp.num("heads"),
            ears: text("ears"),
            tail: text("tail"),
            feet: text("feet"),
            horns: text("horns"),
            ivory: sp.get("ivory").cloned(),
            shell: sp.get("shell").cloned(),
            flags: sp,
        }
    }

    /// Whether a setting is truthy.
    fn has(&self, key: &str) -> bool {
        self.flags.truthy(key)
    }

    fn is(&self, family: &str) -> bool {
        self.family == family
    }

    /// The back's height over 2.05, which much is measured by.
    fn k(&self) -> f64 {
        self.h / 2.05
    }

    /// The hump, when it has one.
    fn hump_on(&self) -> Option<f64> {
        self.hump.filter(|&v| v != 0.0 && !v.is_nan())
    }

    /// The jaw's depth, when it's deeper than usual.
    fn jaw_on(&self) -> Option<f64> {
        self.jaw.filter(|&v| v != 0.0 && !v.is_nan())
    }
}

/// A look's species, or a wolf's where its body isn't four-legged.
fn species_of(look: &Look, bodies: &Bodies) -> Option<Species> {
    let mut sp = shape_of(bodies, &look.body, FAMILIES, "wolf").map(Species::of)?;
    // The new bodies' animals stand on shorter legs, but a lizard's sprawl and keep their length.
    if toon_built(&sp) && !sp.is("lizard") {
        sp.full_h = sp.h;
        sp.h *= crate::frames::beast::leg_factor(look);
        // Small hoofed animals carry their heads lower, on shorter necks.
        if matches!(look.body.as_str(), "deer" | "goat" | "sheep") {
            sp.neck[0] *= 0.75;
        }
        // A rabbit sits low, its legs tucked; a sheep's are short under its fleece.
        if matches!(look.body.as_str(), "rabbit") {
            sp.h *= 0.8;
        }
        if matches!(look.body.as_str(), "sheep") {
            sp.h *= 0.9;
        }
        // A rodent runs low, its legs mostly hidden under the body.
        if matches!(look.body.as_str(), "rat" | "squirrel") {
            sp.h *= 0.85;
            sp.l *= 0.78;
        }
    }
    // A shelled animal's neck is short, curving out from under the shell.
    if toon_built(&sp) && sp.has("shell") {
        sp.neck = [sp.neck[0] * 0.6, sp.neck[1] * 0.7];
    }
    Some(sp)
}

/// Whether a species is built of the new bodies' parts: all of them, the many-headed and the
/// chimera with their extra heads grafted on.
fn toon_built(_sp: &Species) -> bool {
    true
}

/// A point on the head, [up, forward] from its joint for a head of size 1, the face tipped down
/// by `tip`: [up, forward] as a [0, y, z] offset.
fn pitched(dz: f64, dy: f64, tip: f64) -> V3 {
    let (c, s) = (tip.cos(), tip.sin());
    [0.0, dy * c - dz * s, dz * c + dy * s]
}

/// The steps from tail bone to tail bone, [up, back], for each kind of tail.
fn tail_steps(kind: &str) -> &'static [[f64; 2]] {
    match kind {
        "bushy" => &[[0.1, -0.35], [-0.3, -0.45], [-0.4, -0.3]],
        "long" => &[[-0.1, -0.45], [-0.55, -0.35], [-0.45, -0.45], [0.05, -0.4]],
        "thin" => &[[-0.05, -0.4], [-0.3, -0.45], [-0.35, -0.5], [-0.25, -0.5]],
        "stub" => &[[0.05, -0.3]],
        "tuft" => &[[-0.1, -0.2], [-0.25, -0.05]],
        "horse" => &[[0.0, -0.35], [-0.6, -0.15], [-0.9, -0.05]],
        "lizard" => &[
            [-0.1, -0.5],
            [-0.12, -0.6],
            [-0.1, -0.6],
            [-0.08, -0.6],
            [-0.05, -0.55],
        ],
        "squirrel" => &[[0.3, -0.25], [0.45, -0.05], [0.35, 0.2], [0.1, 0.3]],
        "cat" => &[
            [-0.3, -0.35],
            [-0.45, -0.25],
            [-0.3, -0.25],
            [0.02, -0.3],
            [0.18, -0.22],
        ],
        // A kind the old client didn't know left it with no tail at all; it has the smallest here.
        _ => &[[0.0, -0.05]],
    }
}

/// How thick each kind of tail is along its points.
fn tail_thickness(kind: &str) -> &'static [f64] {
    match kind {
        "bushy" => &[0.1, 0.15, 0.16, 0.02],
        "long" => &[0.08, 0.07, 0.06, 0.05, 0.02],
        "thin" => &[0.07, 0.05, 0.035, 0.02, 0.006],
        "stub" => &[0.1, 0.02],
        "tuft" => &[0.04, 0.03, 0.015],
        "horse" => &[0.12, 0.17, 0.15, 0.03],
        "lizard" => &[0.3, 0.24, 0.17, 0.11, 0.06, 0.01],
        "squirrel" => &[0.08, 0.2, 0.26, 0.24, 0.08],
        "cat" => &[0.1, 0.085, 0.075, 0.07, 0.065, 0.045],
        _ => &[0.01, 0.005],
    }
}

/// The skeleton for a species, in its own feet.
fn joints(sp: &Species) -> Vec<Joint> {
    let (h, l, w, neck) = (sp.h, sp.l, sp.w, sp.neck);
    let (hz, cz) = (-l / 2.0, l / 2.0);
    let k = h / 2.05;
    // The hips' height, below the shoulders' for a sloping back.
    let hb = h * sp.rump.unwrap_or(1.0);
    let spine3 = [0.0, h + 0.05 * k, cz];
    let head = add(spine3, [0.0, neck[0], neck[1]]);
    let mut out = vec![
        joint("root", None, [0.0, 0.0, 0.0]),
        joint("pelvis", Some("root"), [0.0, hb, hz]),
        joint(
            "spine_01",
            Some("pelvis"),
            [0.0, hb + (h - hb) * 0.34 + 0.07 * k, hz + 0.34 * l],
        ),
        joint(
            "spine_02",
            Some("spine_01"),
            [0.0, hb + (h - hb) * 0.68 + 0.1 * k, hz + 0.68 * l],
        ),
        joint("spine_03", Some("spine_02"), spine3),
        joint(
            "neck_01",
            Some("spine_03"),
            add(spine3, [0.0, 0.38 * neck[0], 0.51 * neck[1]]),
        ),
        joint("head", Some("neck_01"), head),
        joint(
            "jaw",
            Some("head"),
            add(head, mul(pitched(0.12, -0.12, sp.pitch), sp.head)),
        ),
    ];
    if sp.has("breath") {
        out.push(joint(
            "mouth",
            Some("head"),
            add(
                head,
                mul(pitched(0.08 + 0.67 * sp.muzzle, -0.15, sp.pitch), sp.head),
            ),
        ));
    }
    // Tail bones, back from the rump.
    let tails = tail_steps(&sp.tail);
    let scale = if sp.tail == "lizard" { l / 2.0 } else { k };
    let mut at = [0.0, hb + 0.05 * k, hz - 0.3 * k];
    for (i, [dy, dz]) in tails.iter().enumerate() {
        let parent = if i > 0 {
            format!("tail_0{i}")
        } else {
            "pelvis".into()
        };
        out.push((format!("tail_0{}", i + 1), Some(parent), at));
        at = add(at, mul([0.0, *dy, *dz], scale));
    }
    out.push(("tail_end".into(), Some(format!("tail_0{}", tails.len())), at));
    // Ears big enough to flap have bones of their own.
    if sp.ears == "fan" {
        out.push(joint(
            "ear_l",
            Some("head"),
            add(head, mul([0.26, 0.2, -0.04], sp.head)),
        ));
    }
    // A trunk, from the end of the face down nearly to the ground.
    if sp.has("trunk") {
        let mut tip = add(
            head,
            mul(pitched(0.08 + 0.5 * sp.muzzle, -0.12, sp.pitch), sp.head),
        );
        // Down in four lengths to a foot above the ground, a little forward at the end.
        let drop = tip[1] - 0.12 * sp.h;
        out.push(joint("trunk_01", Some("head"), tip));
        for (i, [dy, dz]) in [[0.3, 0.05], [0.3, 0.02], [0.25, 0.02], [0.15, 0.06]]
            .iter()
            .enumerate()
        {
            tip = add(tip, [0.0, -dy * drop, dz * drop]);
            let name = if i < 3 {
                format!("trunk_0{}", i + 2)
            } else {
                "trunk_end".into()
            };
            out.push((name, Some(format!("trunk_0{}", i + 1)), tip));
        }
    }
    // Legs: upright under the body, or out to the sides.
    let mut legs = |list: [(&str, &str, V3); 7]| {
        for (name, parent, at) in list {
            out.push(joint(name, Some(parent), at));
        }
    };
    if sp.is("lizard") {
        let r = 0.75 * (sp.l / 2.3) * (sp.limb / 1.25) * sp.reach.unwrap_or(1.0);
        // A turtle's legs come out from under its shell, the elbows and knees low.
        let shell = sp.has("shell");
        let mut knee = if shell { 0.5 * h } else { h - 0.12 * k };
        // SPIKE: the new bodies' lizards have short stout legs, the elbows and knees out only a
        // little and level with the belly.
        let toon = toon_built(sp);
        let r = if toon { r * 0.45 } else { r };
        if toon && !shell {
            knee = 0.45 * h;
        }
        // SPIKE: a frog sits, its front legs straight under its chest and its long hind legs
        // folded beside it, the knees forward and the feet flat back under the hips.
        if toon && sp.has("hop") {
            legs([
                ("upperarm_l", "spine_03", [w * 0.6, 0.6 * h, cz - 0.15 * l]),
                ("lowerarm_l", "upperarm_l", [w * 0.8, 0.3 * h, cz - 0.08 * l]),
                ("hand_l", "lowerarm_l", [w * 0.85, 0.05 * h, cz + 0.02 * l]),
                ("thigh_l", "pelvis", [w * 0.8, 0.5 * h, hz + 0.12 * l]),
                ("calf_l", "thigh_l", [w * 1.2, 0.55 * h, hz + 0.5 * l]),
                ("foot_l", "calf_l", [w * 1.05, 0.12 * h, hz + 0.15 * l]),
                ("ball_l", "foot_l", [w * 1.2, 0.03 * h, hz + 0.6 * l]),
            ]);
        } else {
            legs([
                (
                    "upperarm_l",
                    "spine_03",
                    [w, if shell { 0.6 * h } else { h - 0.1 * k }, cz - 0.05],
                ),
                ("lowerarm_l", "upperarm_l", [w + r, knee, cz + 0.02]),
                ("hand_l", "lowerarm_l", [w + 1.6 * r, 0.08 * k, cz + 0.12]),
                (
                    "thigh_l",
                    "pelvis",
                    [w, if shell { 0.6 * h } else { h - 0.08 * k }, hz],
                ),
                (
                    "calf_l",
                    "thigh_l",
                    [w + 1.1 * r, if shell { knee } else { h - 0.1 * k }, hz + 0.08],
                ),
                ("foot_l", "calf_l", [w + 1.7 * r, 0.08 * k, hz - 0.05]),
                ("ball_l", "foot_l", [w + 1.8 * r, 0.04 * k, hz + 0.12]),
            ]);
        }
    } else if sp.is("ursine") {
        legs([
            ("upperarm_l", "spine_03", [w, h - 0.25 * k, cz + 0.05]),
            ("lowerarm_l", "upperarm_l", [w, 0.5 * (h - 0.25 * k), cz - 0.05]),
            ("hand_l", "lowerarm_l", [w, 0.14 * k, cz + 0.02]),
            ("thigh_l", "pelvis", [w, hb - 0.1 * k, hz]),
            ("calf_l", "thigh_l", [w, 0.52 * hb, hz + 0.25 * k]),
            ("foot_l", "calf_l", [w, 0.12 * k, hz - 0.08 * k]),
            ("ball_l", "foot_l", [w, 0.06 * k, hz + 0.3 * k]),
        ]);
    } else if sp.is("pachyderm") {
        // Straight columns under the shoulders and hips, the knees barely bent.
        legs([
            ("upperarm_l", "spine_03", [w, h - 0.3 * k, cz]),
            ("lowerarm_l", "upperarm_l", [w, 0.48 * h, cz + 0.06 * k]),
            ("hand_l", "lowerarm_l", [w, 0.08 * k, cz + 0.02 * k]),
            ("thigh_l", "pelvis", [w, h - 0.2 * k, hz]),
            ("calf_l", "thigh_l", [w, 0.5 * h, hz + 0.1 * k]),
            ("foot_l", "calf_l", [w, 0.08 * k, hz]),
            ("ball_l", "foot_l", [w, 0.04 * k, hz + 0.08 * k]),
        ]);
    } else {
        let hoofed = sp.is("hoofed");
        let front = h - if hoofed { 0.25 } else { 0.2 } * k;
        let back = hb - 0.1 * k;
        legs([
            ("upperarm_l", "spine_03", [w, front, cz + 0.1 * k]),
            (
                "lowerarm_l",
                "upperarm_l",
                [w, if hoofed { 0.62 } else { 0.57 } * front, cz + 0.02 * k],
            ),
            (
                "hand_l",
                "lowerarm_l",
                [w * 0.97, if hoofed { 0.3 } else { 0.16 } * front, cz + 0.06 * k],
            ),
            ("thigh_l", "pelvis", [w, back, hz]),
            (
                "calf_l",
                "thigh_l",
                [
                    w,
                    if hoofed { 0.76 } else { 0.615 } * back,
                    hz + if hoofed { 0.32 } else { 0.3 } * k,
                ],
            ),
            (
                "foot_l",
                "calf_l",
                [w, 0.36 * back, hz - if hoofed { 0.12 } else { 0.15 } * k],
            ),
            (
                "ball_l",
                "foot_l",
                [w, if hoofed { 0.1 } else { 0.06 } * hb, hz - 0.08 * k],
            ),
        ]);
    }
    out
}

/// How tall a species stands in its own feet, to the top of its skull.
fn tall_of(sp: &Species) -> f64 {
    sp.h + 0.05 * (sp.h / 2.05) + sp.neck[0] + SKULL_TOP * sp.head
}

/// Bones from names as they're written.
fn weights(list: &[(&str, f64)]) -> Bones {
    list.iter().map(|(n, w)| (n.to_string(), *w)).collect()
}

/// A row of the body: how far along it, up, across, deep, its bones and its hump.
type TrunkRow = (f64, f64, f64, f64, &'static [(&'static str, f64)], f64);

/// A row of the neck: how far along it, across, deep and its bones.
type NeckRow = (f64, f64, f64, &'static [(&'static str, f64)]);

/// A ring facing +z, its front down: angle 0 is the belly, ±π the back.
fn ring(center: V3, rx: f64, rz: f64, bones: Bones, push: Option<Rc<dyn Fn(f64) -> f64>>) -> Ring {
    let mut r = Ring::new(center, [0.0, 0.0, 1.0], rx, rz, bones);
    r.push = push;
    r
}

/// A face's color: the back along the top, the belly beneath, the coat between.
fn fur_color(angle: f64) -> &'static str {
    if angle.abs() > 2.1 {
        "back"
    } else if angle.abs() < 0.8 {
        "belly"
    } else {
        "coat"
    }
}

/// The mesh of a look, and the scale its clips move the pelvis by.
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    let sp = species_of(look, bodies)?;
    let s = look.height / tall_of(&sp);
    let canonical = mirrored(&joints(&sp), 1.0);
    if toon_built(&sp) {
        let flags = [
            "mane",
            "antlers",
            "tusks",
            "snout",
            "ruff",
            "tuft",
            "trunk",
            "ivory",
            "noseHorn",
            "crest",
            "knuckles",
            "laugh",
            "cap",
            "shell",
            "hop",
            "beak",
            "feathered",
            "beard",
            "wool",
            "shaggy",
        ]
        .into_iter()
        .filter(|f| sp.has(f))
        .chain(
            sp.shell
                .as_ref()
                .and_then(|v| v.as_str())
                .filter(|v| *v == "high")
                .map(|_| "shellHigh"),
        )
        .chain(
            sp.ivory
                .as_ref()
                .and_then(|v| v.as_str())
                .filter(|v| *v == "curved")
                .map(|_| "ivoryCurved"),
        )
        .collect();
        let shape = crate::frames::beast::BeastShape {
            family: sp.family.clone(),
            body: look.body.strip_prefix("core:").unwrap_or(&look.body).to_string(),
            k0: (sp.full_h / 2.05) as f32,
            h: sp.h as f32,
            l: sp.l as f32,
            head: sp.head as f32,
            muzzle: sp.muzzle as f32,
            pitch: sp.pitch as f32,
            girth: sp.girth.map(|g| g as f32),
            neck_girth: sp.neck_girth as f32,
            limb: sp.limb as f32,
            hump: sp.hump_on().unwrap_or(0.0) as f32,
            jaw: sp.jaw_on().unwrap_or(1.0) as f32,
            ears: sp.ears.clone(),
            // A chimera's tail is a scorpion's, grafted on.
            tail: if sp.has("chimera") {
                "none".into()
            } else {
                sp.tail.clone()
            },
            feet: sp.feet.clone(),
            horns: sp.horns.clone(),
            flags,
        };
        let painter = Painter::for_frame(look, bodies, AREA_GROUPS, tall_of(&sp));
        // Fire, molten rock, fungus and the like mark every face but the eyes.
        let wear = flesh_wear_of(&look.flesh, look.height / 6.0 / s);
        let whole = crate::frames::beast::mesh(&shape, &painter, &canonical, s, wear);
        if sp.has("heads") {
            return Some(hydra_heads(&sp, whole));
        }
        if sp.has("chimera") {
            let painter = Painter::for_frame(look, bodies, AREA_GROUPS, tall_of(&sp));
            return Some(chimera_parts(look, bodies, whole, &painter));
        }
        return Some(whole);
    }
    let index = index_of(&canonical);
    let at = |name: &str| canonical[index[name]].at;
    let mid = |a: &str, b: &str| lerp(at(a), at(b), 0.5);
    let k = sp.k();
    // How thick things are: by the back's height, or a lizard's by its length.
    let bulk = if sp.is("lizard") { sp.l / 2.3 } else { k };
    let build = 0.85 + 0.3 * look.build;
    let [gx, gy] = sp.girth.map(|g| g * build);
    let limb = sp.limb * (0.9 + 0.3 * look.limbs);
    let big = sp.head * (0.8 + 0.4 * look.head);
    let scaly = sp.is("lizard");
    // Faces are tagged with their areas, and painted by the look's coloration.
    let mut out = MeshOut::painted(
        index.clone(),
        Painter::for_frame(look, bodies, AREA_GROUPS, tall_of(&sp)),
    );
    // Fire, molten rock, fungus and the like mark every face but the eyes.
    let wear = flesh_wear_of(&look.flesh, look.height / 6.0 / s);
    out.wear = wear.clone();
    let capped = TubeOpts::default();

    // The body, rump to the shoulders, deep at the chest, a darker saddle along the back; then
    // the neck, along the line from the shoulders to the head.
    let (hz, l, h) = (-sp.l / 2.0, sp.l, sp.h);
    // The back's height at t along it, from the hips to the shoulders.
    let hb = h * sp.rump.unwrap_or(1.0);
    let back_at = |t: f64| hb + (h - hb) * t.clamp(0.0, 1.0);
    let rise = |bias: f64| -> Option<Rc<dyn Fn(f64) -> f64>> {
        let hump = sp.hump_on()?;
        Some(Rc::new(move |angle: f64| {
            hump * bias * k * (-angle.cos()).max(0.0).powi(2)
        }))
    };
    let trunk_rows: [TrunkRow; 8] = [
        (-0.23, 0.0, 0.12, 0.12, &[("pelvis", 1.0)], 0.0),
        (-0.15, -0.01, 0.3, 0.33, &[("pelvis", 1.0)], 0.0),
        (0.0, -0.05, 0.36, 0.42, &[("pelvis", 1.0)], 0.0),
        (0.23, -0.03, 0.33, 0.4, &[("pelvis", 0.4), ("spine_01", 0.6)], 0.0),
        (0.49, -0.01, 0.31, 0.4, &[("spine_01", 1.0)], 0.0),
        (0.74, -0.07, 0.37, 0.52, &[("spine_02", 1.0)], 0.4),
        (0.97, -0.1, 0.41, 0.58, &[("spine_03", 1.0)], 1.0),
        (1.14, 0.0, 0.37, 0.5, &[("spine_03", 1.0)], 0.7),
    ];
    // A deeper body hangs below the spine rather than rising above it.
    let trunk: Vec<Ring> = trunk_rows
        .iter()
        .map(|&(t, dy, rx, rz, bones, hh)| {
            ring(
                [
                    0.0,
                    back_at(t) + (dy * gy - 0.6 * rz * (gy - 1.0).max(0.0)) * bulk,
                    hz + t * l,
                ],
                rx * gx * bulk,
                rz * gy * bulk,
                weights(bones),
                rise(hh),
            )
        })
        .collect();
    let neck_rows: [NeckRow; 3] = [
        (0.45, 0.3, 0.36, &[("spine_03", 0.4), ("neck_01", 0.6)]),
        (0.7, 0.27, 0.3, &[("neck_01", 1.0)]),
        (0.9, 0.25, 0.27, &[("neck_01", 0.4), ("head", 0.6)]),
    ];
    let neck: Vec<Ring> = neck_rows
        .iter()
        .map(|&(u, rx, rz, bones)| {
            ring(
                add(lerp(at("spine_03"), at("head"), u), [0.0, -0.04 * k, 0.0]),
                rx * sp.neck_girth * build * bulk,
                rz * sp.neck_girth * build * bulk * if scaly { sp.girth[1] * 1.3 } else { 1.0 },
                weights(bones),
                None,
            )
        })
        .collect();
    // A ring between each two, for marks to follow more closely.
    let rows: Vec<Ring> = trunk.iter().chain(&neck).cloned().collect();
    let mut banded = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if i > 0 {
            let before = &rows[i - 1];
            let mut between = before.clone();
            between.center = lerp(before.center, r.center, 0.5);
            between.rx = (before.rx + r.rx) / 2.0;
            between.rz = (before.rz + r.rz) / 2.0;
            banded.push(between);
        }
        banded.push(r.clone());
    }
    out.tube(&banded, 12, &|_, angle| tag(fur_color(angle)), &capped);
    // A mane round the neck and behind the head; a long coat over the body.
    if sp.has("ruff") {
        let ruff: Vec<Ring> = [[0.05, 0.6], [0.35, 1.25], [0.65, 1.4], [0.92, 1.15], [1.05, 0.5]]
            .iter()
            .map(|&[u, r]| {
                ring(
                    add(lerp(at("spine_03"), at("head"), u), [0.0, 0.02 * k, -0.05 * k]),
                    0.36 * r * sp.neck_girth * bulk,
                    0.36 * r * sp.neck_girth * bulk,
                    if u < 0.5 {
                        weights(&[("spine_03", 0.4), ("neck_01", 0.6)])
                    } else {
                        weights(&[("neck_01", 0.4), ("head", 0.6)])
                    },
                    None,
                )
            })
            .collect();
        out.tube(
            &ruff,
            12,
            &|band, _| tag(if band % 2 == 1 { "mane" } else { "mane@0.85" }),
            &capped,
        );
    }
    if sp.has("shaggy") {
        let coat: Vec<Ring> = trunk[1..]
            .iter()
            .map(|r| {
                let mut c = r.clone();
                c.center = add(r.center, [0.0, -0.1 * r.rz, 0.0]);
                c.rx = r.rx * 1.12;
                c.rz = r.rz * 1.2;
                c
            })
            .collect();
        out.tube(
            &coat,
            12,
            &|_, angle| tag(if angle.abs() < 0.6 { "mane@0.8" } else { "mane" }),
            &capped,
        );
    }
    // A turtle's shell, over the body from the rump to the shoulders, in plates.
    if sp.has("shell") {
        let high = if sp.shell.as_ref().and_then(Value::as_str) == Some("high") {
            1.35
        } else {
            1.0
        };
        let row = &trunk[2];
        let (row_rx, row_rz) = (row.rx, row.rz);
        let plates: Vec<Ring> = [
            [-0.32, 0.45],
            [-0.18, 0.85],
            [0.1, 1.0],
            [0.45, 1.02],
            [0.8, 0.95],
            [1.05, 0.8],
            [1.18, 0.4],
        ]
        .iter()
        .map(|&[t, r]| {
            let name = if t < 0.4 {
                "pelvis"
            } else if t < 0.7 {
                "spine_02"
            } else {
                "spine_03"
            };
            ring(
                [0.0, back_at(t) + row_rz * 0.6 * high, hz + t * l],
                row_rx * 1.55 * r,
                row_rz * 1.7 * r * high,
                bone(name),
                Some(Rc::new(move |angle: f64| {
                    -angle.cos().max(0.0) * row_rz * 0.5 * high
                })),
            )
        })
        .collect();
        out.tube(
            &plates,
            14,
            &|band, angle| {
                tag(if angle.abs() < 1.3 {
                    "plastron"
                } else if (band as f64 + js_round(angle * 2.0)) % 2.0 != 0.0 {
                    "shell"
                } else {
                    "shell@0.8"
                })
            },
            &capped,
        );
    }
    // A mushroom's cap over the back, spotted, gills beneath.
    if sp.has("cap") {
        let middle = add(trunk[4].center, [0.0, trunk[4].rz * 0.6, 0.0]);
        let dome: Vec<Ring> = [
            [-0.05, 0.4],
            [-0.02, 1.15],
            [0.15, 1.25],
            [0.4, 1.05],
            [0.6, 0.6],
            [0.68, 0.1],
        ]
        .iter()
        .map(|&[dy, r]| {
            Ring::new(
                add(middle, [0.0, dy * l, 0.0]),
                [0.0, 1.0, 0.0],
                r * 0.5 * l,
                r * 0.48 * l,
                bone("spine_01"),
            )
        })
        .collect();
        out.tube(
            &dome,
            14,
            &|band, _| tag(if band == 0 { "gills" } else { "cap" }),
            &capped,
        );
    }

    // The head, back of the skull to the nose, the lower jaw on its own bone. Places on the head
    // are [across, up, forward] from its joint for a head of size 1, the face stretched by the
    // muzzle.
    let head_bones = bone("head");
    let snout = |dz: f64| {
        if dz > 0.08 {
            0.08 + (dz - 0.08) * sp.muzzle
        } else {
            dz
        }
    };
    let flat = if scaly { 0.65 } else { 1.0 };
    let hp = |x: f64, dy: f64, dz: f64, tip: Option<f64>| {
        add(
            at("head"),
            add(
                [x * big, 0.0, 0.0],
                mul(pitched(snout(dz), dy * flat, tip.unwrap_or(sp.pitch)), big),
            ),
        )
    };
    let face_dir = pitched(1.0, 0.0, sp.pitch);
    let head_ring = |dz: f64, dy: f64, rx: f64, rz: f64, bones: Bones| {
        let wide = if dz <= 0.3 {
            1.0
        } else {
            sp.wide.unwrap_or(if sp.has("snout") {
                1.5
            } else if sp.is("hoofed") || sp.is("ursine") {
                1.3
            } else {
                1.0
            })
        };
        Ring::new(
            hp(0.0, dy, dz, None),
            [0.0, face_dir[1], face_dir[2]],
            rx * big * wide,
            rz * big * flat * wide,
            bones,
        )
    };
    // A cat's face stays wide to the end: full cheeks and a blunt muzzle.
    let feline = sp.is("feline");
    let skull_rows: [[f64; 4]; 7] = if feline {
        [
            [-0.14, 0.05, 0.13, 0.13],
            [-0.06, 0.07, 0.27, 0.26],
            [0.08, 0.05, 0.3, 0.26],
            [0.24, 0.0, 0.28, 0.21],
            [0.44, -0.06, 0.2, 0.14],
            [0.62, -0.1, 0.14, 0.1],
            [0.75, -0.12, 0.08, 0.06],
        ]
    } else {
        [
            [-0.14, 0.05, 0.12, 0.12],
            [-0.06, 0.07, 0.25, 0.25],
            [0.08, 0.05, 0.27, 0.26],
            [0.24, 0.01, 0.21, 0.19],
            [0.44, -0.05, 0.13, 0.1],
            [0.62, -0.1, 0.1, 0.07],
            [0.75, -0.13, 0.07, 0.05],
        ]
    };
    let jaw_on = sp.jaw_on();
    let skull: Vec<Ring> = skull_rows
        .iter()
        .map(|&[dz, dy, rx, rz]| {
            let deep = if jaw_on.is_some() {
                if dz > 0.2 { 0.5 } else { 0.7 }
            } else {
                1.0
            };
            head_ring(
                dz,
                dy,
                rx * if scaly { 1.2 } else { 1.0 },
                rz * deep,
                head_bones.clone(),
            )
        })
        .collect();
    let feathered = sp.has("feathered");
    out.tube(
        &skull,
        10,
        &|band, angle| {
            tag(if feathered {
                if band % 2 == 1 { "face" } else { "face@0.85" }
            } else if band >= 4 && angle.abs() > 2.3 {
                "crown"
            } else if band >= 3 && angle.abs() < 0.9 {
                "muzzle"
            } else {
                "face"
            })
        },
        &TubeOpts {
            end_color: Some(tag("nose")),
            ..TubeOpts::default()
        },
    );
    let head_of = |_: usize| head_bones.clone();
    if sp.has("beak") {
        // A hooked beak over the face, its lower half on the jaw.
        out.path(
            &[
                hp(0.0, 0.02, 0.3, None),
                hp(0.0, 0.0, 0.5, None),
                hp(0.0, -0.08, 0.62, None),
                hp(0.0, -0.22, 0.6, None),
            ],
            &[0.13, 0.1, 0.05, 0.005].map(|r| r * big),
            8,
            &|_, _| tag("beak"),
            &head_of,
            &PathOpts::carried(),
        );
        out.path(
            &[hp(0.0, -0.12, 0.3, None), hp(0.0, -0.16, 0.48, None)],
            &[0.09 * big, 0.01 * big],
            6,
            &|_, _| tag("beak@0.8"),
            &|_| bone("jaw"),
            &PathOpts::capped(),
        );
    }
    if sp.has("noseHorn") {
        // A great horn on the end of the snout and a smaller one behind it.
        out.path(
            &[
                hp(0.0, -0.02, 0.62, None),
                hp(0.0, 0.2, 0.68, None),
                hp(0.0, 0.42, 0.62, None),
            ],
            &[0.1, 0.06, 0.006].map(|r| r * big),
            6,
            &|_, _| tag("horns"),
            &head_of,
            &PathOpts::carried(),
        );
        out.path(
            &[hp(0.0, 0.02, 0.4, None), hp(0.0, 0.18, 0.42, None)],
            &[0.07 * big, 0.006 * big],
            6,
            &|_, _| tag("horns"),
            &head_of,
            &PathOpts::capped(),
        );
    }
    let horns: Option<[[f64; 4]; 4]> = match sp.horns.as_str() {
        "goat" => Some([
            [0.08, 0.2, 0.0, 0.045],
            [0.12, 0.42, -0.12, 0.035],
            [0.16, 0.52, -0.32, 0.025],
            [0.2, 0.45, -0.5, 0.005],
        ]),
        "cow" => Some([
            [0.12, 0.2, -0.02, 0.05],
            [0.3, 0.22, 0.0, 0.04],
            [0.42, 0.32, 0.04, 0.03],
            [0.45, 0.45, 0.04, 0.005],
        ]),
        _ => None,
    };
    if let Some(horns) = horns {
        for side in [-1.0, 1.0] {
            out.path(
                &horns.map(|[x, dy, dz, _]| hp(side * x, dy, dz, Some(0.0))),
                &horns.map(|r| r[3] * big),
                6,
                &|_, _| tag("horns"),
                &head_of,
                &PathOpts::carried(),
            );
        }
    }
    if sp.has("beard") {
        out.path(
            &[
                hp(0.0, -0.2, 0.45, None),
                hp(0.0, -0.34, 0.42, None),
                hp(0.0, -0.44, 0.36, None),
            ],
            &[0.04, 0.035, 0.005].map(|r| r * big),
            5,
            &|_, _| tag("beard"),
            &|_| bone("jaw"),
            &PathOpts::capped(),
        );
    }
    // A deep lower jaw runs the length of the snout, scaled above and pale below.
    let mut jaw_rows = vec![
        [0.14, -0.12, 0.15, 0.07],
        [0.4, -0.18, 0.11, 0.05],
        [0.66, -0.22, 0.06, 0.035],
    ];
    if jaw_on.is_some() {
        jaw_rows.push([0.76, -0.2, 0.05, 0.025]);
    }
    let jaw: Vec<Ring> = jaw_rows
        .iter()
        .map(|&[dz, dy, rx, rz]| {
            head_ring(
                dz,
                dy - jaw_on.map_or(0.0, |j| 0.03 * (j - 1.0)),
                rx * if scaly {
                    1.3
                } else if feline {
                    1.35
                } else {
                    1.0
                } * if jaw_on.is_some() { 1.15 } else { 1.0 },
                rz * sp.jaw.unwrap_or(1.0),
                bone("jaw"),
            )
        })
        .collect();
    out.tube(
        &jaw,
        8,
        &|_, angle| {
            tag(if jaw_on.is_some() && angle.abs() > 0.9 {
                "face"
            } else {
                "jaw"
            })
        },
        &capped,
    );
    if !sp.has("snout") && !scaly && !sp.has("beak") {
        out.gem(hp(0.0, -0.11, 0.78, None), 0.05 * big, &tag("nose"), &head_bones);
    }
    let beak = sp.has("beak");
    for side in [-1.0, 1.0] {
        // Eyes, forward on the skull, or at the sides for a lizard.
        let [ex, ey, ez] = if scaly {
            [0.2, 0.12, 0.12]
        } else if beak {
            [0.15, 0.16, 0.24]
        } else {
            [0.15, 0.1, 0.25]
        };
        let eye = if beak {
            1.8
        } else if feline {
            1.3
        } else {
            1.0
        };
        out.wear = None;
        out.gem(
            hp(side * ex, ey, ez, None),
            0.04 * big * eye,
            &tag("eyes"),
            &head_bones,
        );
        out.gem(
            hp(side * (ex + 0.02), ey + 0.01, ez + 0.02, None),
            0.018 * big * eye,
            &tag("pupils"),
            &head_bones,
        );
        out.wear = wear.clone();
        ear(&mut out, &sp, side, &hp, big);
        if sp.has("tusks") {
            // Up from the lower jaw, curving out.
            out.path(
                &[
                    hp(side * 0.1, -0.16, 0.5, None),
                    hp(side * 0.16, -0.05, 0.58, None),
                    hp(side * 0.2, 0.08, 0.56, None),
                ],
                &[0.035, 0.025, 0.004].map(|r| r * big),
                6,
                &|_, _| tag("tusks"),
                &|_| bone("jaw"),
                &PathOpts::capped(),
            );
        }
        if sp.has("antlers") {
            antlers(&mut out, side, &hp, big);
        }
        if sp.has("ivory") {
            // Forward from the upper jaw, curving up.
            let curved = sp.ivory.as_ref().and_then(Value::as_str) == Some("curved");
            let (points, radii): (Vec<V3>, Vec<f64>) = if curved {
                (
                    vec![
                        hp(side * 0.17, -0.2, 0.4, None),
                        hp(side * 0.3, -0.36, 0.75, None),
                        hp(side * 0.42, -0.32, 1.1, None),
                        hp(side * 0.32, -0.08, 1.3, None),
                        hp(side * 0.14, 0.12, 1.25, None),
                    ],
                    vec![0.06, 0.055, 0.045, 0.03, 0.005],
                )
            } else {
                (
                    vec![
                        hp(side * 0.17, -0.2, 0.4, None),
                        hp(side * 0.24, -0.42, 0.75, None),
                        hp(side * 0.27, -0.42, 1.1, None),
                        hp(side * 0.25, -0.25, 1.35, None),
                    ],
                    vec![0.05, 0.045, 0.035, 0.005],
                )
            };
            let radii: Vec<f64> = radii.iter().map(|r| r * big).collect();
            out.path(
                &points,
                &radii,
                6,
                &|_, _| tag("tusks"),
                &head_of,
                &PathOpts::carried(),
            );
        }
    }

    // A crest of spines along the back; a mane up the neck.
    if sp.has("crest") {
        for t in [0.05, 0.25, 0.45, 0.65, 0.85] {
            let row = &trunk[(trunk.len() - 1).min(2 + js_round(t * 4.0) as usize)];
            let base = add(row.center, [0.0, row.rz * 0.9, 0.0]);
            let bones = row.bones.clone().unwrap_or_default();
            out.path(
                &[base, add(base, [0.0, 0.18 * k, -0.06])],
                &[0.06, 0.005].map(|r| r * k),
                4,
                &|_, _| tag("spines"),
                &|_| bones.clone(),
                &PathOpts::deep(vec![0.02, 0.005]),
            );
        }
    }
    if sp.has("mane") {
        let points: Vec<V3> = [0.15, 0.45, 0.75, 1.0]
            .iter()
            .map(|&u| {
                add(
                    lerp(at("spine_03"), at("head"), u),
                    [0.0, 0.32 * sp.neck_girth * k, -0.08 * k],
                )
            })
            .collect();
        out.path(
            &points,
            &[0.06, 0.07, 0.07, 0.05].map(|r| r * k),
            6,
            &|_, _| tag("mane"),
            &|i| {
                if i < 2 {
                    weights(&[("spine_03", 0.4), ("neck_01", 0.6)])
                } else {
                    weights(&[("neck_01", 0.5), ("head", 0.5)])
                }
            },
            &PathOpts::deep([0.15, 0.18, 0.15, 0.1].map(|r| r * k).to_vec()),
        );
    }

    // Legs: a row of [point, radius, bones, tag] each, the top sunk into the body, the foot by
    // its kind.
    type Row = (V3, f64, Bones, Option<&'static str>);
    let leg = |out: &mut MeshOut, rows: Vec<Row>| {
        let points: Vec<V3> = rows.iter().map(|r| r.0).collect();
        let radii: Vec<f64> = rows.iter().map(|r| r.1 * limb * bulk).collect();
        let n = rows.len();
        out.path(
            &points,
            &radii,
            8,
            &|band, _| {
                tag(rows.get(band + 1).and_then(|r| r.3).unwrap_or(if band + 4 >= n {
                    "shins"
                } else {
                    "legs"
                }))
            },
            &|i| rows[i].2.clone(),
            &PathOpts::carried(),
        );
    };
    for side in ["l", "r"] {
        let n = |name: &str| format!("{name}_{side}");
        let x = if side == "l" { 1.0 } else { -1.0 };
        let top = |joint: &str, dy: f64| {
            if scaly {
                add(at(joint), [-x * sp.w * 0.6, 0.02, 0.0])
            } else {
                add(at(joint), [0.0, dy * k, 0.02])
            }
        };
        let feet = |wrist: &str, toward: f64| -> Vec<Row> {
            let [wx, _, wz] = at(wrist);
            let b = bone(wrist);
            match sp.feet.as_str() {
                "hoof" => vec![
                    ([wx, 0.1 * k, wz + 0.02], 0.065, b.clone(), None),
                    ([wx, 0.06 * k, wz + 0.05], 0.085, b.clone(), Some("hooves")),
                    ([wx, 0.0, wz + 0.07], 0.09, b, Some("hooves")),
                ],
                // Wide round pads.
                "pad" => vec![
                    ([wx, 0.1 * k, wz], 0.09, b.clone(), None),
                    ([wx, 0.0, wz + 0.02], 0.095, b, Some("paws@0.75")),
                ],
                "claw" => vec![
                    ([wx + x * 0.06, 0.04, wz + 0.1], 0.07, b.clone(), None),
                    ([wx + x * 0.1, 0.02, wz + 0.22], 0.035, b, Some("paws@0.7")),
                ],
                // A fist on its knuckles.
                _ if sp.has("knuckles") && toward == 0.0 => {
                    vec![
                        ([wx, 0.12, wz + 0.04], 0.1, b.clone(), None),
                        ([wx, 0.06, wz + 0.1], 0.1, b, Some("paws@0.7")),
                    ]
                }
                _ => {
                    let flat_foot = sp.is("ursine");
                    vec![
                        (
                            [wx, if flat_foot { 0.09 } else { 0.11 }, wz + 0.07 + toward],
                            0.085,
                            b.clone(),
                            None,
                        ),
                        (
                            [wx, 0.05, wz + if flat_foot { 0.3 } else { 0.2 } + toward],
                            if flat_foot { 0.07 } else { 0.06 },
                            b,
                            Some(if flat_foot { "paws@0.6" } else { "paws@0.85" }),
                        ),
                    ]
                }
            }
        };
        let (upperarm, lowerarm, hand) = (n("upperarm"), n("lowerarm"), n("hand"));
        let w2 = |a: &str, b: &str| vec![(a.to_string(), 0.5), (b.to_string(), 0.5)];
        let mut front: Vec<Row> = vec![
            (
                top(&upperarm, 0.3),
                0.2,
                vec![("spine_03".into(), 0.6), (upperarm.clone(), 0.4)],
                None,
            ),
            (at(&upperarm), 0.18, bone(&upperarm), None),
            (mid(&upperarm, &lowerarm), 0.13, bone(&upperarm), None),
            (at(&lowerarm), 0.085, w2(&upperarm, &lowerarm), None),
            (mid(&lowerarm, &hand), 0.07, bone(&lowerarm), None),
            (at(&hand), 0.065, w2(&lowerarm, &hand), None),
        ];
        front.extend(feet(&hand, 0.0));
        leg(&mut out, front);
        let (thigh, calf, foot, ball) = (n("thigh"), n("calf"), n("foot"), n("ball"));
        let mut back: Vec<Row> = vec![
            (
                top(&thigh, 0.22),
                0.26,
                vec![("pelvis".into(), 0.6), (thigh.clone(), 0.4)],
                None,
            ),
            (at(&thigh), 0.23, bone(&thigh), None),
            (mid(&thigh, &calf), 0.17, bone(&thigh), None),
            (at(&calf), 0.1, w2(&thigh, &calf), None),
            (mid(&calf, &foot), 0.075, bone(&calf), None),
            (at(&foot), 0.06, w2(&calf, &foot), None),
        ];
        if !sp.is("ursine") {
            back.push((mid(&foot, &ball), 0.055, bone(&foot), None));
        }
        back.push((at(&ball), 0.07, w2(&foot, &ball), None));
        back.extend(feet(&ball, -0.06));
        leg(&mut out, back);
    }

    // The trunk, tapering along its bones.
    if sp.has("trunk") {
        let names = ["trunk_01", "trunk_02", "trunk_03", "trunk_04"];
        let points: Vec<V3> = names.iter().chain(&["trunk_end"]).map(|n| at(n)).collect();
        out.path(
            &points,
            &[0.13, 0.1, 0.075, 0.055, 0.04].map(|r| r * big),
            10,
            &|_, _| tag("trunk"),
            &|i| bone(names[i.min(3)]),
            &PathOpts::carried(),
        );
    }

    // The tail, along its bones.
    let tail_names: Vec<String> = canonical
        .iter()
        .filter(|b| b.name.starts_with("tail_0"))
        .map(|b| b.name.clone())
        .collect();
    let tail_points: Vec<V3> = tail_names
        .iter()
        .map(String::as_str)
        .chain(["tail_end"])
        .map(at)
        .collect();
    let tail_bones: Vec<Bones> = (0..tail_points.len())
        .map(|i| bone(&tail_names[i.min(tail_names.len() - 1)]))
        .collect();
    let lizard_tail = sp.tail == "lizard";
    let thick: Vec<f64> = tail_thickness(&sp.tail)
        .iter()
        .map(|r| r * if lizard_tail { bulk * gx } else { k })
        .collect();
    let tipped = sp.tail == "bushy" || sp.tail == "cat";
    let tail_len = tail_points.len();
    out.path(
        &tail_points,
        &thick,
        8,
        &|band, _| {
            tag(if band + 2 >= tail_len && tipped {
                "tailTip"
            } else {
                "tail"
            })
        },
        &|i| tail_bones[i].clone(),
        &PathOpts::carried(),
    );
    if sp.tail == "tuft" || sp.has("tuft") {
        out.gem(
            tail_points[tail_len - 1],
            0.07 * k,
            &tag("tuft"),
            &tail_bones[tail_len - 1],
        );
    }

    let whole = scaled(out, &canonical, s, false);
    if sp.has("heads") {
        return Some(hydra_heads(&sp, whole));
    }
    Some(whole)
}

/// Ears: rows of [across, up, forward], each with its width, the head tipping them less than the
/// face.
fn ear(out: &mut MeshOut, sp: &Species, side: f64, hp: &dyn Fn(f64, f64, f64, Option<f64>) -> V3, big: f64) {
    let ears: &[[f64; 4]] = match sp.ears.as_str() {
        "pointed" => &[
            [0.13, 0.22, 0.02, 0.09],
            [0.16, 0.38, -0.01, 0.055],
            [0.18, 0.54, -0.05, 0.008],
        ],
        "short" => &[
            [0.14, 0.2, 0.02, 0.08],
            [0.16, 0.3, 0.0, 0.05],
            [0.17, 0.38, -0.02, 0.008],
        ],
        "kitty" => &[
            [0.15, 0.2, -0.03, 0.1],
            [0.17, 0.3, -0.04, 0.07],
            [0.18, 0.4, -0.05, 0.01],
        ],
        "cat" => &[
            [0.17, 0.2, -0.04, 0.1],
            [0.2, 0.29, -0.05, 0.085],
            [0.21, 0.34, -0.06, 0.02],
        ],
        "round" => &[
            [0.18, 0.2, -0.02, 0.11],
            [0.24, 0.31, -0.04, 0.12],
            [0.27, 0.38, -0.05, 0.03],
        ],
        "small" => &[
            [0.16, 0.18, 0.0, 0.07],
            [0.24, 0.27, -0.03, 0.05],
            [0.3, 0.3, -0.04, 0.008],
        ],
        "leaf" => &[
            [0.13, 0.2, -0.02, 0.07],
            [0.24, 0.34, -0.08, 0.075],
            [0.32, 0.45, -0.14, 0.01],
        ],
        "tall" => &[
            [0.08, 0.2, 0.0, 0.07],
            [0.11, 0.5, -0.08, 0.085],
            [0.13, 0.8, -0.16, 0.06],
            [0.14, 0.95, -0.2, 0.01],
        ],
        "fan" => &[
            [0.27, 0.22, -0.2, 0.2],
            [0.3, 0.1, -0.3, 0.32],
            [0.32, -0.12, -0.32, 0.3],
            [0.32, -0.34, -0.26, 0.05],
        ],
        _ => return,
    };
    let points: Vec<V3> = ears
        .iter()
        .map(|&[x, dy, dz, _]| hp(side * x, dy, dz, Some(sp.pitch * 0.3)))
        .collect();
    let fan = sp.ears == "fan";
    let ear_bones = if fan {
        bone(if side > 0.0 { "ear_l" } else { "ear_r" })
    } else {
        bone("head")
    };
    // A fan ear lies flat against the head, wide front to back, until its bone turns it out.
    let (wide, deep): (Vec<f64>, Vec<f64>) = if fan {
        (
            ears.iter().map(|_| 0.03).collect(),
            ears.iter().map(|r| r[3]).collect(),
        )
    } else {
        (
            ears.iter().map(|r| r[3]).collect(),
            ears.iter().map(|_| 0.03).collect(),
        )
    };
    out.path(
        &points,
        &wide.iter().map(|r| r * big).collect::<Vec<_>>(),
        6,
        &|_, _| tag("ears"),
        &|_| ear_bones.clone(),
        &PathOpts::deep(deep.iter().map(|r| r * big).collect()),
    );
}

/// A main beam up, back and out, with tines forward off it.
fn antlers(out: &mut MeshOut, side: f64, hp: &dyn Fn(f64, f64, f64, Option<f64>) -> V3, big: f64) {
    let beam: Vec<V3> = [
        [0.1, 0.22, -0.02],
        [0.18, 0.5, -0.12],
        [0.32, 0.85, -0.16],
        [0.42, 1.15, -0.06],
        [0.4, 1.4, 0.1],
    ]
    .iter()
    .map(|&[x, dy, dz]| hp(side * x, dy, dz, Some(0.0)))
    .collect();
    out.path(
        &beam,
        &[0.05, 0.045, 0.04, 0.03, 0.012].map(|r| r * big),
        5,
        &|_, _| tag("antlers"),
        &|_| bone("head"),
        &PathOpts::carried(),
    );
    for (from, to) in [
        (1, [0.22, 0.62, 0.15]),
        (2, [0.3, 1.05, 0.12]),
        (3, [0.5, 1.3, 0.05]),
    ] {
        let tip = hp(side * to[0], to[1], to[2], Some(0.0));
        out.path(
            &[beam[from], lerp(beam[from], tip, 0.5), tip],
            &[0.03, 0.022, 0.008].map(|r| r * big),
            5,
            &|_, _| tag("antlers"),
            &|_| bone("head"),
            &PathOpts::capped(),
        );
    }
}

/// A mesh with part of another mesh copied onto it (rig.js's graft): the faces whose corners are
/// carried only by the source's bones in `map` and partly by one in `core`, each corner moved by
/// `mv`, and carried by the bones `map` names in its place. A bone `map` names that the target
/// hasn't is added, at its source bone's place moved, under the bone `map` names for its source's
/// parent. A `baked` source is another body, and its faces keep the colors it painted them.
pub(super) fn graft(
    target: BodyMesh,
    source: &BodyMesh,
    map: &[(&str, String)],
    core: &[&str],
    baked: bool,
    mv: &dyn Fn(V3) -> V3,
) -> BodyMesh {
    let mapped = |name: &str| map.iter().find(|(k, _)| *k == name).map(|(_, v)| v.clone());
    let names: Vec<&str> = source.bones.iter().map(|b| b.name.as_str()).collect();
    let mut index: HashMap<String, usize> = target
        .bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.clone(), i))
        .collect();
    let mut bones = target.bones.clone();
    for b in &source.bones {
        let Some(to) = mapped(&b.name) else { continue };
        if index.contains_key(&to) {
            continue;
        }
        index.insert(to.clone(), bones.len());
        bones.push(Bone {
            name: to,
            parent: b.parent.as_deref().and_then(mapped),
            at: mv(b.at),
        });
    }
    let carried = |v: usize, set: &dyn Fn(&str) -> bool| {
        (0..4).all(|n| {
            source.skin_weight[v * 4 + n] == 0.0 || set(names[source.skin_index[v * 4 + n] as usize])
        })
    };
    let mut kept = Vec::new();
    for v in (0..source.positions.len() / 3).step_by(3) {
        let corners = [v, v + 1, v + 2];
        if corners
            .iter()
            .all(|&c| carried(c, &|name| mapped(name).is_some()))
            && corners
                .iter()
                .any(|&c| !carried(c, &|name| !core.contains(&name)))
        {
            kept.extend(corners);
        }
    }
    let mut out = target;
    // Marks the shader draws go with the faces, where either body has them.
    let marked = !out.patterns.is_empty() || !source.patterns.is_empty();
    if marked && out.patterns.is_empty() {
        out.patterns = vec![[[0; 4]; 2]; out.positions.len() / 3];
    }
    let laid = !out.pattern_at.is_empty();
    let noted = !out.paint_notes.is_empty() || !source.paint_notes.is_empty();
    if noted && out.paint_notes.is_empty() {
        out.paint_notes = vec![Value::Null; out.paint_list.len()];
    }
    for &v in &kept {
        let p = [0, 1, 2].map(|k| f64::from(source.positions[v * 3 + k]));
        if marked {
            out.patterns
                .push(source.patterns.get(v).copied().unwrap_or([[0; 4]; 2]));
        }
        if laid {
            out.pattern_at.extend(mv(p).map(|c| c as f32));
        }
        out.positions.extend(mv(p).map(|c| c as f32));
        out.colors.extend_from_slice(&source.colors[v * 3..v * 3 + 3]);
        for n in 0..4 {
            let i = v * 4 + n;
            let to = if source.skin_weight[i] != 0.0 {
                mapped(names[source.skin_index[i] as usize])
                    .and_then(|m| index.get(&m).copied())
                    .unwrap_or(0) as u16
            } else {
                0
            };
            out.skin_index.push(to);
        }
        out.skin_weight
            .extend_from_slice(&source.skin_weight[v * 4..v * 4 + 4]);
        out.mail.push(source.mail[v]);
        let name = &source.part_names[source.parts[v] as usize];
        let part = match out.part_names.iter().position(|p| p == name) {
            Some(i) => i,
            None => {
                out.part_names.push(name.clone());
                out.part_names.len() - 1
            }
        };
        out.parts.push(part as u16);
        // Parts from another body keep the colors it painted them, as its painter isn't this one's.
        let rgb = Paint::Rgb([0, 1, 2].map(|k| f64::from(source.colors[v * 3 + k])));
        let paint = if baked {
            &rgb
        } else {
            &source.paint_list[source.paints[v] as usize]
        };
        let note = match baked {
            true => Value::Null,
            false => source
                .paint_notes
                .get(source.paints[v] as usize)
                .cloned()
                .unwrap_or(Value::Null),
        };
        let same =
            |i: usize| out.paint_list[i] == *paint && out.paint_notes.get(i).unwrap_or(&Value::Null) == &note;
        let paint = match (0..out.paint_list.len()).find(|&i| same(i)) {
            Some(i) => i,
            None => {
                out.paint_list.push(paint.clone());
                if noted {
                    out.paint_notes.push(note);
                }
                out.paint_list.len() - 1
            }
        };
        out.paints.push(paint as u16);
        let wear = match source.wears[v] {
            0 => 0,
            w => {
                let wear = &source.wear_list[w as usize - 1];
                match out.wear_list.iter().position(|x| x == wear) {
                    Some(i) => i + 1,
                    None => {
                        out.wear_list.push(wear.clone());
                        out.wear_list.len()
                    }
                }
            }
        };
        out.wears.push(wear as u16);
    }
    out.bones = bones;
    out
}

/// The parts a hydra's extra heads are copied from.
const HEAD_PARTS: &[&str] = &["neck_01", "head", "jaw"];

/// The bones an extra head's parts go on: its own neck, head and jaw, from `base`.
fn head_map(i: usize, base: &str) -> Vec<(&'static str, String)> {
    vec![
        ("spine_03", base.to_string()),
        ("neck_01", format!("neck{i}_01")),
        ("head", format!("head{i}")),
        ("jaw", format!("jaw{i}")),
    ]
}

/// The angles a hydra's extra necks fan out at from its shoulders, the first head straight ahead.
pub(super) fn fan(heads: f64) -> Vec<f64> {
    let n = (heads - 1.0).max(0.0) as usize;
    (0..n)
        .map(|i| if i % 2 == 1 { -1.0 } else { 1.0 } * 0.55 * (1.0 + (i / 2) as f64))
        .collect()
}

/// A copy of the neck and head for each extra head, turned out to the side.
fn hydra_heads(sp: &Species, mesh: BodyMesh) -> BodyMesh {
    let base = mesh
        .bones
        .iter()
        .find(|b| b.name == "spine_03")
        .map_or([0.0; 3], |b| b.at);
    let source = mesh.clone();
    fan(sp.heads.unwrap_or(1.0))
        .into_iter()
        .enumerate()
        .fold(mesh, |out, (i, angle)| {
            graft(
                out,
                &source,
                &head_map(i + 2, "spine_03"),
                HEAD_PARTS,
                false,
                &|p| turned_y(p, base, angle),
            )
        })
}

/// A chimera's other two heads, side by side with the lion's on its shoulders: a goat's on its
/// left, painted in the chimera's own coloration as the goat names the same areas, and a
/// dragon's on its right, in a dragon's colors. Each neck leans and turns out a little, so the
/// three faces look ahead past each other. A dragon's wings rise from its shoulders, and a
/// scorpion's tail, `sting_01` to `_05`, curls over its back from the rump.
fn chimera_parts(look: &Look, bodies: &Bodies, mesh: BodyMesh, painter: &Painter) -> BodyMesh {
    let bone_at =
        |m: &BodyMesh, name: &str| m.bones.iter().find(|b| b.name == name).map_or([0.0; 3], |b| b.at);
    let chest = bone_at(&mesh, "spine_03");
    let h = look.height;
    // From `from` on another body to beside the lion's chest, on `side` (1 left, -1 right),
    // leaned out by `lean` and turned out by `turn`.
    let beside = |from: V3, side: f64, lean: f64, turn: f64| {
        move |p: V3| {
            let [x, y, z] = sub(p, from);
            let (lc, ls) = ((side * lean).cos(), (side * lean).sin());
            let (x, y) = (x * lc + y * ls, -x * ls + y * lc);
            let (tc, ts) = ((side * turn).cos(), (side * turn).sin());
            let (x, z) = (x * tc + z * ts, -x * ts + z * tc);
            add([x, y, z], add(chest, [side * 0.16 * h, -0.02 * h, -0.04 * h]))
        }
    };
    let mut out = mesh;
    // The wings first, from a dragon the chimera's size, at its shoulders.
    let winged = Look {
        body: "dragon".into(),
        coloration: None,
        height: h * 0.8,
        ..look.clone()
    };
    if let Some(dragon) = super::dragon::mesh(&winged, bodies) {
        let wing: Vec<String> = ["wing_01", "wing_02", "wing_03"]
            .iter()
            .flat_map(|w| [format!("{w}_l"), format!("{w}_r")])
            .collect();
        let mut map: Vec<(&str, String)> = vec![
            ("spine_03", "spine_03".to_string()),
            ("spine_01", "spine_01".to_string()),
        ];
        map.extend(wing.iter().map(|w| (w.as_str(), w.clone())));
        let core: Vec<&str> = wing.iter().map(String::as_str).collect();
        let from = bone_at(&dragon, "spine_03");
        let to = add(chest, [0.0, -0.06 * h, -0.12 * h]);
        out = graft(out, &dragon, &map, &core, true, &|p| add(sub(p, from), to));
    }
    let goat_look = Look {
        body: "goat".into(),
        height: h * 1.15,
        ..look.clone()
    };
    if let Some(goat) = self::mesh(&goat_look, bodies) {
        let before = out.positions.len() / 3;
        let mv = beside(bone_at(&goat, "spine_03"), 1.0, 0.3, 0.25);
        out = graft(out, &goat, &head_map(2, "spine_03"), HEAD_PARTS, false, &mv);
        let s = out.scale;
        for f in (before..out.positions.len() / 3).step_by(3) {
            let Paint::Area(a, tone) = &out.paint_list[out.paints[f] as usize] else {
                continue;
            };
            let mid = [0, 1, 2].map(|k| {
                (0..3)
                    .map(|c| f64::from(out.positions[(f + c) * 3 + k]))
                    .sum::<f64>()
                    / 3.0
                    / s
            });
            let rgb = painter.paint(a, *tone, mid).map(|v| v as f32);
            for c in f..f + 3 {
                out.colors[c * 3..c * 3 + 3].copy_from_slice(&rgb);
            }
        }
    }
    let dragon_look = Look {
        body: "dragon".into(),
        coloration: None,
        height: h * 0.72,
        ..look.clone()
    };
    if let Some(dragon) = super::dragon::mesh(&dragon_look, bodies) {
        let map = vec![
            ("spine_03", "spine_03".to_string()),
            ("neck_01", "neck3_01".to_string()),
            ("neck_02", "neck3_02".to_string()),
            ("neck_03", "neck3_03".to_string()),
            ("head", "head3".to_string()),
            ("jaw", "jaw3".to_string()),
        ];
        let mv = beside(bone_at(&dragon, "spine_03"), -1.0, 0.3, 0.25);
        out = graft(
            out,
            &dragon,
            &map,
            &["neck_01", "neck_02", "neck_03", "head", "jaw"],
            true,
            &mv,
        );
    }
    // A scorpion's tail from the rump, curling up over the back.
    let scorpion_look = Look {
        body: "scorpion".into(),
        coloration: None,
        height: h * 0.75,
        ..look.clone()
    };
    if let Some(scorpion) = super::crawler::mesh(&scorpion_look, bodies) {
        let names = ["tail_01", "tail_02", "tail_03", "tail_04", "tail_05", "tail_end"];
        let mut map: Vec<(&str, String)> = vec![("abdomen", "pelvis".to_string())];
        map.extend(names.iter().enumerate().map(|(i, n)| {
            (
                *n,
                if i < 5 {
                    format!("sting_0{}", i + 1)
                } else {
                    "sting_end".to_string()
                },
            )
        }));
        let from = bone_at(&scorpion, "tail_01");
        let rump = bone_at(&out, "tail_01");
        out = graft(out, &scorpion, &map, &names, true, &|p| add(sub(p, from), rump));
    }
    out
}

/// A pose made in code.
type PoseFn = Rc<dyn Fn(f64) -> Pose>;

/// Turns as a list, for poses to take over theirs.
type Turns = Vec<(String, V3)>;

/// The legs' turns for a gait at phase `u` (0-1 through its cycle): each leg swings `swing`
/// radians either way at its own phase, folding as it comes forward by `lift`. Positive swings it
/// back.
fn legs(sp: &Species, u: f64, swing: f64, lift: f64, phases: &[(&str, f64)]) -> Turns {
    let mut bones = Vec::new();
    for &(leg, at) in phases {
        let a = TAU * (u + at);
        let angle = swing * a.sin();
        let fold = lift * (-a.cos()).max(0.0);
        let side = if leg.ends_with('l') { "l" } else { "r" };
        if sp.is("lizard") {
            // Out to the side: swung about the vertical, lifted about the length of the body.
            let x = if side == "l" { 1.0 } else { -1.0 };
            let (upper, lower) = if leg.starts_with("front") {
                ("upperarm", "lowerarm")
            } else {
                ("thigh", "calf")
            };
            bones.push((format!("{upper}_{side}"), [0.0, x * angle, x * fold * 0.5]));
            bones.push((format!("{lower}_{side}"), [0.0, 0.0, -x * fold * 0.3]));
        } else if leg.starts_with("front") {
            bones.push((format!("upperarm_{side}"), [angle, 0.0, 0.0]));
            bones.push((format!("lowerarm_{side}"), [fold * 1.1, 0.0, 0.0]));
            bones.push((format!("hand_{side}"), [fold * 0.7, 0.0, 0.0]));
        } else {
            bones.push((format!("thigh_{side}"), [angle - fold * 0.3, 0.0, 0.0]));
            bones.push((format!("calf_{side}"), [fold * 0.8, 0.0, 0.0]));
            bones.push((format!("foot_{side}"), [-fold * 0.9, 0.0, 0.0]));
        }
    }
    bones
}

/// A tail swishing at phase `u`.
fn tail(u: f64, amount: f64) -> Turns {
    vec![
        ("tail_01".into(), [0.0, amount * (TAU * u).sin(), 0.0]),
        ("tail_02".into(), [0.0, amount * (TAU * u - 0.6).sin(), 0.0]),
        ("tail_03".into(), [0.0, amount * (TAU * u - 1.2).sin(), 0.0]),
    ]
}

/// A cat's tail: low, curling up at the tip, swaying slowly.
fn cat_tail(u: f64, amount: f64) -> Turns {
    vec![
        ("tail_01".into(), [-0.15, amount * (TAU * u).sin(), 0.0]),
        ("tail_02".into(), [0.0, amount * (TAU * u - 0.7).sin(), 0.0]),
        ("tail_03".into(), [0.1, amount * (TAU * u - 1.4).sin(), 0.0]),
        ("tail_04".into(), [0.2, 1.4 * amount * (TAU * u - 2.1).sin(), 0.0]),
    ]
}

/// A clip as a family makes it: its name, length, pose, speed in the species' own feet a second,
/// and when a breath starts and stops in it.
struct Made {
    name: &'static str,
    duration: f64,
    pose: PoseFn,
    speed: f64,
    breath: Option<[f64; 2]>,
}

/// Clips by name, each set again keeping its place, as a JavaScript object's keys.
#[derive(Default)]
struct Clips(Vec<Made>);

impl Clips {
    fn set(&mut self, name: &'static str, duration: f64, speed: f64, pose: impl Fn(f64) -> Pose + 'static) {
        self.put(Made {
            name,
            duration,
            pose: Rc::new(pose),
            speed,
            breath: None,
        });
    }

    fn put(&mut self, made: Made) {
        match self.0.iter_mut().find(|m| m.name == made.name) {
            Some(m) => *m = made,
            None => self.0.push(made),
        }
    }
}

/// A pose of turns, moving the pelvis by `pelvis`.
fn pose(bones: Turns, pelvis: Option<V3>) -> Pose {
    let mut q = Pose::default();
    q.with(&bones);
    q.pelvis = pelvis;
    q
}

/// Turns as written: each name and its turn, later ones over earlier.
fn turns(list: &[(&str, V3)]) -> Turns {
    list.iter().map(|(n, v)| (n.to_string(), *v)).collect()
}

/// `name_l` and `name_r` turned the same.
fn both(name: &str, turn: V3) -> Turns {
    vec![(format!("{name}_l"), turn), (format!("{name}_r"), turn)]
}

/// Turn lists joined in order, later over earlier.
fn join(parts: Vec<Turns>) -> Turns {
    let mut q = Pose::default();
    for part in parts {
        q.with(&part);
    }
    q.bones
}

/// A gallop: the back legs nearly together then the front, the back arching and stretching.
fn gallop(sp: &Rc<Species>, duration: f64, swing: f64) -> impl Fn(f64) -> Pose + 'static {
    let sp = sp.clone();
    move |t| {
        let u = t / duration;
        let flex = (TAU * u).sin();
        let k = sp.h / 2.05;
        pose(
            join(vec![
                legs(
                    &sp,
                    u,
                    swing,
                    0.9,
                    &[
                        ("back_l", 0.0),
                        ("back_r", 0.08),
                        ("front_l", 0.5),
                        ("front_r", 0.58),
                    ],
                ),
                turns(&[
                    ("spine_01", [-0.12 * flex, 0.0, 0.0]),
                    ("spine_03", [0.08 * flex, 0.0, 0.0]),
                    ("neck_01", [0.12 + 0.08 * flex, 0.0, 0.0]),
                    ("tail_01", [-0.3, 0.0, 0.0]),
                ]),
            ]),
            Some([0.0, 0.12 * k * (TAU * u - 1.0).sin(), 0.0]),
        )
    }
}

/// A hop at its own pace: crouched, the back legs spring it forward, the front legs reaching, and
/// it lands on its front feet and gathers its back ones under it. `high`: how high, 1 for a run.
fn hop(sp: &Species, duration: f64, high: f64) -> impl Fn(f64) -> Pose + 'static {
    let k = sp.h / 2.05;
    move |t| {
        let u = t / duration;
        let push = hump(u, 0.0, 0.1, 0.2, 0.35);
        let air = hump(u, 0.12, 0.3, 0.42, 0.6);
        let land = hump(u, 0.5, 0.62, 0.72, 0.95);
        pose(
            join(vec![
                both("thigh", [1.0 * push + 0.5 * air - 0.5 * land, 0.0, 0.0]),
                both("calf", [-0.6 * push + 0.6 * land, 0.0, 0.0]),
                both("foot", [0.5 * push - 0.5 * land, 0.0, 0.0]),
                both("upperarm", [-0.7 * air + 0.3 * land, 0.0, 0.0]),
                both("lowerarm", [0.4 * land, 0.0, 0.0]),
                turns(&[
                    ("pelvis", [0.15 * push - 0.1 * air + 0.12 * land, 0.0, 0.0]),
                    ("neck_01", [-0.1 * air, 0.0, 0.0]),
                ]),
            ]),
            Some([0.0, (0.9 * high + 0.4) * k * air - 0.12 * k * (land + push), 0.0]),
        )
    }
}

/// Each family's clips, by name: pose(t) for each, its length, and its speed along the ground in
/// the species' own feet a second (scaled by the back's height).
fn family_clips(sp: &Rc<Species>) -> Clips {
    let k = sp.k();
    let mut clips = Clips::default();
    // Lying still: the legs give, it rolls onto its side, or onto its back for a lizard.
    let rest_y = sp.girth[1] * 0.42 * k;
    let death = {
        let sp = sp.clone();
        move |t: f64| {
            let u = t / 1.4;
            let buckle = ease(u / 0.4);
            let roll = ease((u - 0.25) / 0.55);
            if sp.is("lizard") {
                return pose(
                    join(vec![
                        turns(&[("pelvis", [0.0, 0.0, PI * roll])]),
                        both("upperarm", [0.0, 0.0, 0.6 * buckle]),
                        tail(0.0, 0.0),
                    ]),
                    Some([0.0, -(sp.h - rest_y) * buckle + rest_y * (PI * roll).sin(), 0.0]),
                );
            }
            pose(
                join(vec![
                    turns(&[
                        ("upperarm_l", [0.5 * roll, 0.0, 0.0]),
                        ("upperarm_r", [-0.2 * roll, 0.0, 0.0]),
                    ]),
                    both("lowerarm", [0.6 * buckle, 0.0, 0.0]),
                    both("calf", [0.6 * buckle, 0.0, 0.0]),
                    both("foot", [-0.6 * buckle, 0.0, 0.0]),
                    turns(&[
                        ("pelvis", [0.0, 0.0, 1.45 * roll]),
                        ("neck_01", [0.3 * buckle, 0.0, -0.3 * roll]),
                        ("head", [0.0, 0.0, -0.2 * roll]),
                        ("tail_01", [-0.5 * roll, 0.0, 0.0]),
                    ]),
                ]),
                Some([0.0, -(sp.h - rest_y) * (0.35 * buckle + 0.65 * roll), 0.0]),
            )
        }
    };
    let hit = move |t: f64| {
        let q = hump(t / 0.45, 0.0, 0.2, 0.35, 1.0);
        pose(
            turns(&[
                ("spine_02", [0.0, 0.2 * q, 0.08 * q]),
                ("neck_01", [-0.3 * q, 0.15 * q, 0.0]),
                ("jaw", [0.3 * q, 0.0, 0.0]),
            ]),
            Some([0.0, 0.0, -0.15 * q * k]),
        )
    };
    // A bite: a lunge, the head forward and low, the jaw open, then snapping shut.
    let bite = move |t: f64| {
        let u = t / 0.7;
        let lunge = hump(u, 0.05, 0.35, 0.5, 0.95);
        let open = hump(u, 0.1, 0.3, 0.38, 0.45);
        pose(
            join(vec![
                turns(&[
                    ("neck_01", [0.35 * lunge, 0.0, 0.0]),
                    ("head", [-0.2 * lunge, 0.0, 0.0]),
                    ("jaw", [0.7 * open, 0.0, 0.0]),
                ]),
                both("upperarm", [-0.2 * lunge, 0.0, 0.0]),
                both("thigh", [0.15 * lunge, 0.0, 0.0]),
            ]),
            Some([0.0, -0.1 * lunge * k, 0.35 * lunge * k]),
        )
    };
    // Rearing onto the back legs: `up` 0-1, the body tipped back by `angle` about the hips.
    let rear = |up: f64, angle: f64| -> Turns {
        join(vec![
            turns(&[("pelvis", [-angle * up, 0.0, 0.0])]),
            both("thigh", [angle * up, 0.0, 0.0]),
            turns(&[("neck_01", [0.3 * up, 0.0, 0.0])]),
        ])
    };
    // A roar or howl: the head up by `lift`, the jaw open.
    let call = move |duration: f64, lift: f64| {
        move |t: f64| {
            let u = t / duration;
            let up = hump(u, 0.0, 0.2, 0.8, 1.0);
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [-lift * up, 0.0, 0.0]),
                        ("head", [-lift * up, 0.0, 0.0]),
                        ("jaw", [0.45 * hump(u, 0.15, 0.25, 0.75, 0.85), 0.0, 0.0]),
                        ("spine_03", [-0.08 * up, 0.0, 0.0]),
                    ]),
                    both("thigh", [-0.15 * up, 0.0, 0.0]),
                    both("calf", [0.3 * up, 0.0, 0.0]),
                    both("foot", [-0.3 * up, 0.0, 0.0]),
                ]),
                Some([0.0, -0.12 * up * k, 0.0]),
            )
        }
    };
    let idle = move |t: f64| {
        let u = t / 3.0;
        pose(
            join(vec![
                turns(&[
                    ("spine_02", [0.02 * (TAU * u * 2.0).sin(), 0.0, 0.0]),
                    ("neck_01", [0.05 * (TAU * u).sin(), 0.12 * (TAU * u).sin(), 0.0]),
                ]),
                tail(u, 0.12),
            ]),
            Some([0.0, 0.01 * k * (TAU * u * 2.0).sin(), 0.0]),
        )
    };

    if sp.is("lizard") {
        // Diagonal pairs together, the spine bending to reach each forward leg, the tail swinging
        // back.
        let crawl = |duration: f64, swing: f64| {
            let sp = sp.clone();
            move |t: f64| {
                let u = t / duration;
                let bend = (TAU * u).sin();
                pose(
                    join(vec![
                        legs(
                            &sp,
                            u,
                            swing,
                            0.5,
                            &[
                                ("front_l", 0.0),
                                ("back_r", 0.0),
                                ("front_r", 0.5),
                                ("back_l", 0.5),
                            ],
                        ),
                        turns(&[
                            ("pelvis", [0.0, 0.12 * bend, 0.0]),
                            ("spine_02", [0.0, -0.14 * bend, 0.0]),
                            ("spine_03", [0.0, -0.12 * bend, 0.0]),
                            ("neck_01", [0.0, 0.18 * bend, 0.0]),
                        ]),
                        tail(u + 0.25, 0.22),
                    ]),
                    Some([0.0, 0.02 * k * bend.abs(), 0.0]),
                )
            }
        };
        clips.set("Idle_Loop", 3.0, 0.0, |t| {
            pose(
                join(vec![
                    tail(t / 3.0, 0.08),
                    turns(&[
                        ("neck_01", [0.0, 0.1 * ((TAU * t) / 3.0).sin(), 0.0]),
                        (
                            "head",
                            [-0.06 * hump((t / 3.0) % 1.0, 0.4, 0.45, 0.55, 0.6), 0.0, 0.0],
                        ),
                    ]),
                ]),
                None,
            )
        });
        clips.set("Walk_Loop", 1.2, 3.0 * k, crawl(1.2, 0.45));
        clips.set("Run_Fwd_Loop", 0.55, 12.0 * k, crawl(0.55, 0.6));
        clips.set("Bite", 0.7, 0.0, bite);
        clips.set("Lunge", 1.1, 0.0, move |t| {
            let u = t / 1.1;
            let go = hump(u, 0.05, 0.3, 0.55, 1.0);
            let open = hump(u, 0.1, 0.25, 0.35, 0.45);
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [-0.2 * go, 0.0, 0.0]),
                        ("jaw", [0.9 * open, 0.0, 0.0]),
                    ]),
                    both("upperarm", [0.0, 0.0, 0.3 * go]),
                    tail(u, 0.3 * go),
                ]),
                Some([0.0, 0.15 * go * k, 1.2 * go * k]),
            )
        });
        // Into its shell: head, legs and tail drawn in, the shell down on the ground, then out
        // again.
        let h = sp.h;
        clips.set("Hide", 1.6, 0.0, move |t| {
            let u = t / 1.6;
            let tuck = hump(u, 0.0, 0.2, 0.75, 1.0);
            let small = [1.0 - 0.75 * tuck; 3];
            let mut q = pose(
                turns(&[("neck_01", [0.3 * tuck, 0.0, 0.0])]),
                Some([0.0, -0.5 * h * tuck, 0.0]),
            );
            for name in [
                "neck_01",
                "upperarm_l",
                "upperarm_r",
                "thigh_l",
                "thigh_r",
                "tail_01",
            ] {
                q.stretch(name, small);
            }
            q
        });
        // Hissing, the front up off the ground and the jaw wide: the cast.
        clips.set("Hiss", 2.0, 0.0, move |t| {
            let up = hump(t / 2.0, 0.0, 0.2, 0.8, 1.0);
            pose(
                join(vec![
                    turns(&[
                        ("spine_02", [-0.25 * up, 0.0, 0.0]),
                        ("neck_01", [-0.35 * up, 0.0, 0.0]),
                        ("head", [0.2 * up, 0.0, 0.0]),
                        ("jaw", [0.8 * hump(t / 2.0, 0.15, 0.25, 0.7, 0.8), 0.0, 0.0]),
                    ]),
                    both("upperarm", [0.0, 0.0, 0.0]),
                ]),
                Some([0.0, 0.05 * up * k, 0.0]),
            )
        });
        clips.set("Death", 1.4, 0.0, death);
        clips.set("Hit", 0.45, 0.0, hit);
        return clips;
    }

    clips.set("Idle_Loop", 3.0, 0.0, idle);
    clips.set("Death", 1.4, 0.0, death);
    clips.set("Hit", 0.45, 0.0, hit);
    clips.set("Bite", 0.7, 0.0, bite);
    if sp.is("canine") {
        // Each foot in turn, back left, front left, back right, front right.
        let s2 = sp.clone();
        clips.set("Walk_Loop", 1.1, 4.5 * k, move |t| {
            pose(
                join(vec![
                    legs(
                        &s2,
                        t / 1.1,
                        0.32,
                        0.55,
                        &[
                            ("back_l", 0.0),
                            ("front_l", 0.25),
                            ("back_r", 0.5),
                            ("front_r", 0.75),
                        ],
                    ),
                    turns(&[
                        ("neck_01", [0.04 * ((TAU * t * 2.0) / 1.1).sin(), 0.0, 0.0]),
                        ("tail_01", [0.1, 0.12 * ((TAU * t) / 1.1).sin(), 0.0]),
                    ]),
                ]),
                Some([0.0, -0.025 * k * ((TAU * t * 2.0) / 1.1).cos(), 0.0]),
            )
        });
        clips.set("Run_Fwd_Loop", 0.5, 22.0 * k, gallop(sp, 0.5, 0.65));
        clips.set("Leap", 1.2, 0.0, move |t| {
            let u = t / 1.2;
            let crouch = hump(u, 0.0, 0.25, 0.3, 0.38) + 0.6 * hump(u, 0.7, 0.78, 0.82, 1.0);
            let air = hump(u, 0.3, 0.5, 0.55, 0.72);
            let reach = hump(u, 0.32, 0.48, 0.6, 0.72);
            let tuck = 0.8 * crouch;
            pose(
                join(vec![
                    both("upperarm", [-reach + 0.3 * crouch, 0.0, 0.0]),
                    both("lowerarm", [tuck * 0.6, 0.0, 0.0]),
                    both("thigh", [-tuck * 0.5 + 0.6 * air, 0.0, 0.0]),
                    both("calf", [tuck, 0.0, 0.0]),
                    both("foot", [-tuck, 0.0, 0.0]),
                    turns(&[
                        ("neck_01", [0.2 * reach - 0.1 * crouch, 0.0, 0.0]),
                        ("jaw", [0.8 * hump(u, 0.35, 0.5, 0.62, 0.7), 0.0, 0.0]),
                        ("tail_01", [-0.4 * air, 0.0, 0.0]),
                    ]),
                ]),
                Some([0.0, (-0.35 * crouch + 0.7 * air) * k, 0.8 * air * k]),
            )
        });
        clips.set("Howl", 2.2, 0.0, call(2.2, 0.45));
        clips.set("Roar", 1.8, 0.0, call(1.8, -0.15));
        if sp.has("laugh") {
            // A cackle: head low and bobbing, the jaw snapping open and shut.
            clips.set("Laugh", 2.0, 0.0, move |t| {
                let u = t / 2.0;
                let on = hump(u, 0.0, 0.1, 0.85, 1.0);
                let bob = (TAU * u * 7.0).sin().max(0.0) * on;
                pose(
                    join(vec![
                        turns(&[
                            ("neck_01", [0.15 * on - 0.25 * bob, 0.0, 0.0]),
                            ("head", [-0.2 * bob, 0.0, 0.0]),
                            ("jaw", [0.55 * bob, 0.0, 0.0]),
                            ("spine_02", [0.06 * bob, 0.0, 0.0]),
                        ]),
                        tail(u * 3.0, 0.2 * on),
                    ]),
                    Some([0.0, -0.03 * bob * k, 0.0]),
                )
            });
        }
        if sp.has("breath") {
            // Drawing breath, head up, then fire: the head thrust forward and low, sweeping across.
            clips.put(Made {
                name: "Breathe",
                duration: 2.6,
                speed: 0.0,
                breath: Some([0.3 * 2.6, 0.84 * 2.6]),
                pose: Rc::new(move |t| {
                    let u = t / 2.6;
                    let draw = hump(u, 0.0, 0.18, 0.22, 0.3);
                    let blow = hump(u, 0.24, 0.3, 0.8, 0.92);
                    let sweep = (TAU * ((u - 0.3) / 0.5) * 0.5 - PI / 2.0).sin() * blow;
                    pose(
                        join(vec![
                            turns(&[
                                ("neck_01", [-0.4 * draw + 0.25 * blow, 0.4 * sweep, 0.0]),
                                ("head", [0.2 * draw - 0.1 * blow, 0.15 * sweep, 0.0]),
                                ("jaw", [0.6 * hump(u, 0.25, 0.3, 0.82, 0.9), 0.0, 0.0]),
                            ]),
                            both("upperarm", [-0.15 * blow, 0.0, 0.0]),
                            both("thigh", [0.1 * blow, 0.0, 0.0]),
                        ]),
                        Some([0.0, -0.06 * blow * k, 0.0]),
                    )
                }),
            });
        }
    }
    if sp.is("feline") {
        // Breathing, the tail swaying, looking one way and then the other, the tail tip flicking.
        clips.set("Idle_Loop", 4.0, 0.0, move |t| {
            let u = t / 4.0;
            let look = 0.35 * (hump(u, 0.1, 0.2, 0.35, 0.45) - hump(u, 0.55, 0.65, 0.8, 0.9));
            let flick = 0.5 * hump(u, 0.45, 0.48, 0.5, 0.55);
            let tail = cat_tail(u, 0.12);
            let tip = tail[3].1[1];
            pose(
                join(vec![
                    turns(&[
                        ("spine_02", [0.02 * (TAU * u * 3.0).sin(), 0.0, 0.0]),
                        ("neck_01", [0.05, 0.5 * look, 0.0]),
                        ("head", [0.0, 0.3 * look, -0.1 * look]),
                    ]),
                    tail,
                    turns(&[("tail_04", [0.2 + flick, tip, 0.0])]),
                ]),
                Some([0.0, 0.008 * k * (TAU * u * 3.0).sin(), 0.0]),
            )
        });
        // A slink: each foot in turn, the head low and level, the shoulders rolling over the legs.
        let s2 = sp.clone();
        clips.set("Walk_Loop", 1.4, 3.6 * k, move |t| {
            let u = t / 1.4;
            let roll = (TAU * u).sin();
            pose(
                join(vec![
                    legs(
                        &s2,
                        u,
                        0.3,
                        0.5,
                        &[
                            ("back_l", 0.0),
                            ("front_l", 0.22),
                            ("back_r", 0.5),
                            ("front_r", 0.72),
                        ],
                    ),
                    turns(&[
                        ("spine_03", [0.0, 0.06 * roll, 0.06 * roll]),
                        ("pelvis", [0.0, -0.04 * roll, -0.05 * roll]),
                        ("neck_01", [0.3, -0.05 * roll, 0.0]),
                        ("head", [-0.25, 0.0, 0.0]),
                    ]),
                    cat_tail(u, 0.1),
                ]),
                Some([0.0, -0.02 * k * (TAU * u * 2.0).cos(), 0.0]),
            )
        });
        // Bounding: the back curling and stretching with every stride.
        let run = gallop(sp, 0.55, 0.75);
        clips.set("Run_Fwd_Loop", 0.55, 24.0 * k, move |t| {
            let mut q = run(t);
            let flex = ((TAU * t) / 0.55).sin();
            q.with(&turns(&[
                ("spine_01", [-0.25 * flex, 0.0, 0.0]),
                ("spine_02", [0.1 * flex, 0.0, 0.0]),
                ("spine_03", [0.15 * flex, 0.0, 0.0]),
                ("neck_01", [0.25 - 0.1 * flex, 0.0, 0.0]),
                ("tail_01", [-0.05, 0.0, 0.0]),
                ("tail_03", [0.2 * flex, 0.0, 0.0]),
            ]));
            q.pelvis = Some([0.0, 0.16 * k * ((TAU * t) / 0.55 - 1.0).sin(), 0.0]);
            q
        });
        // Up off the front legs onto the back ones a little, a forepaw raking across, the jaw
        // open.
        clips.set("Swipe", 0.9, 0.0, move |t| {
            let u = t / 0.9;
            let up = hump(u, 0.05, 0.3, 0.6, 0.9);
            let reach = hump(u, 0.2, 0.35, 0.45, 0.6);
            let rake = ease((u - 0.35) / 0.2) * (1.0 - ease((u - 0.6) / 0.3));
            pose(
                join(vec![
                    turns(&[("pelvis", [-0.25 * up, 0.0, 0.0])]),
                    both("thigh", [0.25 * up, 0.0, 0.0]),
                    both("calf", [0.2 * up, 0.0, 0.0]),
                    turns(&[
                        (
                            "upperarm_r",
                            [-1.3 * reach - 0.4 * up, 0.0, 0.4 * reach - 0.7 * rake],
                        ),
                        ("lowerarm_r", [0.5 * up - 0.3 * reach, 0.0, 0.0]),
                        ("hand_r", [-0.4 * reach, 0.0, 0.0]),
                        ("upperarm_l", [0.25 * up, 0.0, 0.0]),
                        ("neck_01", [0.35 * up, -0.2 * rake, 0.0]),
                        ("jaw", [0.6 * hump(u, 0.15, 0.3, 0.6, 0.8), 0.0, 0.0]),
                    ]),
                    cat_tail(u, 0.25),
                ]),
                Some([0.0, 0.08 * up * k, 0.15 * up * k]),
            )
        });
        // Crouched, the haunches working, then a spring forward, both forepaws out, and down
        // again.
        clips.set("Pounce", 1.8, 0.0, move |t| {
            let u = t / 1.8;
            let crouch = hump(u, 0.0, 0.15, 0.5, 0.55) + 0.5 * hump(u, 0.75, 0.82, 0.88, 1.0);
            let wiggle = 0.12 * (TAU * u * 9.0).sin() * hump(u, 0.15, 0.2, 0.45, 0.5);
            let air = hump(u, 0.52, 0.62, 0.68, 0.8);
            let reach = hump(u, 0.53, 0.6, 0.72, 0.8);
            pose(
                join(vec![
                    turns(&[("pelvis", [0.0, wiggle, 0.0])]),
                    both("thigh", [-0.5 * crouch + 0.8 * air, 0.0, 0.0]),
                    both("calf", [0.9 * crouch, 0.0, 0.0]),
                    both("foot", [-0.9 * crouch, 0.0, 0.0]),
                    both("upperarm", [0.3 * crouch - 1.3 * reach, 0.0, 0.0]),
                    both("lowerarm", [0.7 * crouch, 0.0, 0.0]),
                    turns(&[
                        ("neck_01", [0.15 * crouch + 0.2 * reach, 0.0, 0.0]),
                        ("head", [-0.3 * crouch, 0.0, 0.0]),
                        ("jaw", [0.8 * hump(u, 0.56, 0.62, 0.72, 0.8), 0.0, 0.0]),
                        ("tail_01", [-0.25 * crouch + 0.4 * air, 0.0, 0.0]),
                        (
                            "tail_04",
                            [
                                0.6 * hump(u, 0.15, 0.2, 0.45, 0.5) * (TAU * u * 9.0).sin(),
                                0.0,
                                0.0,
                            ],
                        ),
                    ]),
                ]),
                Some([
                    0.0,
                    (-0.4 * crouch + 0.6 * air) * k,
                    1.4 * air * k + 0.2 * k * hump(u, 0.75, 0.8, 1.0, 1.01),
                ]),
            )
        });
        // A snarling roar: forward over the front legs, the head thrust out and low, the jaw wide.
        clips.set("Roar", 2.0, 0.0, move |t| {
            let u = t / 2.0;
            let on = hump(u, 0.0, 0.2, 0.75, 1.0);
            let shake = 0.05 * (TAU * u * 11.0).sin() * hump(u, 0.25, 0.3, 0.7, 0.75);
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [0.25 * on, shake, 0.0]),
                        ("head", [-0.45 * on, 0.0, shake]),
                        ("jaw", [0.9 * hump(u, 0.15, 0.25, 0.72, 0.82), 0.0, 0.0]),
                        ("spine_03", [0.08 * on, 0.0, 0.0]),
                    ]),
                    both("upperarm", [-0.25 * on, 0.0, 0.0]),
                    both("lowerarm", [0.3 * on, 0.0, 0.0]),
                    both("thigh", [0.15 * on, 0.0, 0.0]),
                    cat_tail(u * 2.0, 0.25 * on),
                ]),
                Some([0.0, -0.1 * on * k, 0.1 * on * k]),
            )
        });
    }
    if sp.is("ursine") {
        // An amble: both legs on a side close together, the body rolling side to side.
        let s2 = sp.clone();
        clips.set("Walk_Loop", 1.4, 3.5 * k, move |t| {
            pose(
                join(vec![
                    legs(
                        &s2,
                        t / 1.4,
                        0.3,
                        0.6,
                        &[
                            ("back_l", 0.0),
                            ("front_l", 0.1),
                            ("back_r", 0.5),
                            ("front_r", 0.6),
                        ],
                    ),
                    turns(&[
                        ("pelvis", [0.0, 0.0, 0.05 * ((TAU * t) / 1.4).sin()]),
                        ("neck_01", [0.0, 0.08 * ((TAU * t) / 1.4).sin(), 0.0]),
                    ]),
                ]),
                None,
            )
        });
        clips.set("Run_Fwd_Loop", 0.6, 15.0 * k, gallop(sp, 0.6, 0.5));
        // Rearing up, then coming down with both forepaws.
        clips.set("Rear", 1.6, 0.0, move |t| {
            let u = t / 1.6;
            let up = hump(u, 0.05, 0.4, 0.55, 0.75);
            let swipe = hump(u, 0.35, 0.45, 0.6, 0.8);
            pose(
                join(vec![
                    rear(up, 1.1),
                    both("upperarm", [-1.2 * up + 0.8 * swipe, 0.0, 0.0]),
                    both("lowerarm", [0.6 * up, 0.0, 0.0]),
                    turns(&[("jaw", [0.5 * up, 0.0, 0.0])]),
                ]),
                Some([0.0, -0.2 * up * k, 0.3 * swipe * k]),
            )
        });
        clips.set("Roar", 1.8, 0.0, call(1.8, -0.15));
        if sp.has("chestBeat") {
            // Up on its legs, beating its chest with each fist in turn, roaring.
            clips.set("ChestBeat", 2.4, 0.0, move |t| {
                let u = t / 2.4;
                let up = hump(u, 0.0, 0.2, 0.8, 1.0);
                let beat = (TAU * u * 5.0).sin() * hump(u, 0.2, 0.25, 0.75, 0.8);
                pose(
                    join(vec![
                        rear(up, 0.9),
                        turns(&[
                            ("upperarm_l", [-1.5 * up + 0.3 * beat, 0.0, -0.4 * up]),
                            ("upperarm_r", [-1.5 * up - 0.3 * beat, 0.0, 0.4 * up]),
                            ("lowerarm_l", [1.6 * up, 0.0, 0.0]),
                            ("lowerarm_r", [1.6 * up, 0.0, 0.0]),
                            ("jaw", [0.5 * up, 0.0, 0.0]),
                            ("neck_01", [-0.2 * up, 0.0, 0.0]),
                        ]),
                    ]),
                    Some([0.0, 0.1 * up * k, -0.1 * up * k]),
                )
            });
            // A double-fisted slam: up, then both arms brought down hard.
            clips.set("Slam", 1.3, 0.0, move |t| {
                let u = t / 1.3;
                let up = hump(u, 0.05, 0.35, 0.45, 0.6);
                let down = hump(u, 0.45, 0.55, 0.65, 1.0);
                pose(
                    join(vec![
                        rear(up, 0.7),
                        both("upperarm", [-2.2 * up + 0.4 * down, 0.0, 0.0]),
                        both("lowerarm", [0.4 * up, 0.0, 0.0]),
                        turns(&[("neck_01", [0.2 * down, 0.0, 0.0])]),
                    ]),
                    Some([0.0, -0.1 * down * k, 0.3 * down * k]),
                )
            });
        }
    }
    if sp.is("pachyderm") {
        // Ears out from the head by `flare`, flapping by `flap`.
        let ears = |flare: f64, flap: f64| -> Turns {
            turns(&[
                ("ear_l", [0.0, -flare - flap, 0.0]),
                ("ear_r", [0.0, flare + flap, 0.0]),
            ])
        };
        // Each foot in turn, a hind foot then the fore on the same side, lifted low on a nearly
        // straight leg; the body rolls over each planted side and the head nods.
        let amble = |duration: f64, swing: f64, lift: f64| {
            let sp = sp.clone();
            move |t: f64| {
                let u = t / duration;
                pose(
                    join(vec![
                        legs(
                            &sp,
                            u,
                            swing,
                            lift,
                            &[
                                ("back_l", 0.0),
                                ("front_l", 0.25),
                                ("back_r", 0.5),
                                ("front_r", 0.75),
                            ],
                        ),
                        turns(&[
                            ("pelvis", [0.0, 0.0, 0.05 * (TAU * u).sin()]),
                            ("spine_03", [0.0, 0.0, -0.03 * (TAU * u).sin()]),
                            ("neck_01", [0.04 * (TAU * u * 2.0).sin(), 0.0, 0.0]),
                        ]),
                        ears(0.1, 0.12 * (TAU * u * 2.0).sin()),
                        tail(u, 0.15),
                    ]),
                    Some([0.0, -0.015 * k * (TAU * u * 2.0).cos(), 0.0]),
                )
            }
        };
        clips.set("Idle_Loop", 4.0, 0.0, move |t| {
            let mut q = idle(t);
            q.with(&ears(0.1, 0.25 * ((TAU * t) / 2.0).sin().max(0.0)));
            q
        });
        clips.set("Walk_Loop", 1.8, 4.0 * k, amble(1.8, 0.2, 0.3));
        clips.set("Run_Fwd_Loop", 1.0, 9.0 * k, amble(1.0, 0.32, 0.45));
        // Head down, the tusks swept across.
        clips.set("Gore", 1.2, 0.0, move |t| {
            let u = t / 1.2;
            let down = hump(u, 0.05, 0.3, 0.6, 0.9);
            let sweep = (PI * ((u - 0.25) / 0.45).clamp(0.0, 1.0)).sin();
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [0.35 * down, 0.45 * sweep * down, 0.0]),
                        ("head", [0.2 * down, 0.0, 0.0]),
                    ]),
                    ears(0.9 * down, 0.0),
                    both("upperarm", [-0.08 * down, 0.0, 0.0]),
                ]),
                Some([0.0, -0.05 * down * k, 0.2 * down * k]),
            )
        });
        // Up on the hind legs, then the forefeet slammed down.
        clips.set("Stomp", 1.8, 0.0, move |t| {
            let u = t / 1.8;
            let up = hump(u, 0.05, 0.4, 0.5, 0.62);
            let slam = hump(u, 0.55, 0.62, 0.7, 0.95);
            pose(
                join(vec![
                    rear(up, 0.4),
                    both("upperarm", [-0.7 * up, 0.0, 0.0]),
                    both("lowerarm", [0.9 * up, 0.0, 0.0]),
                    ears(1.1 * up, 0.0),
                    turns(&[("neck_01", [-0.1 * up + 0.1 * slam, 0.0, 0.0])]),
                ]),
                Some([0.0, (0.05 * up - 0.04 * slam) * k, 0.1 * slam * k]),
            )
        });
        // Head down, a heavy burst forward.
        let s2 = sp.clone();
        clips.set("Charge", 1.5, 0.0, move |t| {
            let u = t / 1.5;
            let go = hump(u, 0.1, 0.35, 0.65, 1.0);
            pose(
                join(vec![
                    legs(
                        &s2,
                        (u * 3.0) % 1.0,
                        0.45 * go,
                        0.5 * go,
                        &[
                            ("back_l", 0.0),
                            ("front_l", 0.25),
                            ("back_r", 0.5),
                            ("front_r", 0.75),
                        ],
                    ),
                    turns(&[("neck_01", [0.4 * go, 0.0, 0.0]), ("head", [0.15 * go, 0.0, 0.0])]),
                    ears(0.6 * go, 0.0),
                ]),
                Some([0.0, -0.04 * go * k, 1.4 * go * k]),
            )
        });
        // A trumpet: head up, ears flared wide.
        clips.set("Roar", 2.2, 0.0, move |t| {
            let u = t / 2.2;
            let up = hump(u, 0.05, 0.25, 0.75, 0.95);
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [-0.25 * up, 0.0, 0.0]),
                        ("head", [-0.15 * up, 0.0, 0.0]),
                        ("jaw", [0.3 * up, 0.0, 0.0]),
                    ]),
                    ears(1.3 * up, 0.08 * (TAU * u * 6.0).sin() * up),
                    both("thigh", [-0.05 * up, 0.0, 0.0]),
                ]),
                Some([0.0, 0.02 * up * k, 0.0]),
            )
        });
    }
    if sp.is("hoofed") {
        let horse = sp.tail == "horse";
        // A bellow, head up and jaw open.
        clips.set("Roar", 2.0, 0.0, call(2.0, 0.35));
        let s2 = sp.clone();
        clips.set("Walk_Loop", 1.2, 4.5 * k, move |t| {
            pose(
                join(vec![
                    legs(
                        &s2,
                        t / 1.2,
                        0.3,
                        0.6,
                        &[
                            ("back_l", 0.0),
                            ("front_l", 0.25),
                            ("back_r", 0.5),
                            ("front_r", 0.75),
                        ],
                    ),
                    turns(&[("neck_01", [0.06 * ((TAU * t * 2.0) / 1.2).sin(), 0.0, 0.0])]),
                    tail(t / 1.2, 0.1),
                ]),
                None,
            )
        });
        clips.set("Run_Fwd_Loop", 0.6, 24.0 * k, gallop(sp, 0.6, 0.6));
        // Charging: head down, a burst forward.
        let s2 = sp.clone();
        clips.set("Charge", 1.3, 0.0, move |t| {
            let u = t / 1.3;
            let go = hump(u, 0.1, 0.35, 0.6, 1.0);
            pose(
                join(vec![
                    legs(
                        &s2,
                        (u * 3.0) % 1.0,
                        0.6 * go,
                        0.8 * go,
                        &[
                            ("back_l", 0.0),
                            ("back_r", 0.08),
                            ("front_l", 0.5),
                            ("front_r", 0.58),
                        ],
                    ),
                    turns(&[("neck_01", [0.55 * go, 0.0, 0.0]), ("head", [0.2 * go, 0.0, 0.0])]),
                ]),
                Some([0.0, -0.05 * go * k, 1.6 * go * k]),
            )
        });
        // Goring: head down, then tossed up.
        clips.set("Gore", 0.9, 0.0, move |t| {
            let u = t / 0.9;
            let down = hump(u, 0.05, 0.3, 0.4, 0.55);
            let toss = hump(u, 0.4, 0.55, 0.65, 1.0);
            pose(
                join(vec![
                    turns(&[
                        ("neck_01", [0.6 * down - 0.4 * toss, 0.0, 0.0]),
                        ("head", [0.3 * down, 0.0, 0.0]),
                    ]),
                    both("upperarm", [-0.15 * down, 0.0, 0.0]),
                ]),
                Some([0.0, -0.1 * down * k, 0.3 * (down + toss) * k]),
            )
        });
        if horse {
            // Kicking out behind, head low, rump up.
            clips.set("Kick", 0.9, 0.0, move |t| {
                let kick = hump(t / 0.9, 0.15, 0.35, 0.45, 0.85);
                pose(
                    join(vec![
                        both("thigh", [1.0 * kick, 0.0, 0.0]),
                        both("calf", [-0.6 * kick, 0.0, 0.0]),
                        both("foot", [-0.3 * kick, 0.0, 0.0]),
                        turns(&[
                            ("spine_01", [0.15 * kick, 0.0, 0.0]),
                            ("neck_01", [0.4 * kick, 0.0, 0.0]),
                        ]),
                    ]),
                    Some([0.0, 0.25 * kick * k, 0.0]),
                )
            });
            clips.set("Rear", 1.8, 0.0, move |t| {
                let u = t / 1.8;
                let up = hump(u, 0.05, 0.35, 0.6, 0.9);
                let paw = (TAU * u * 3.0).sin() * up;
                pose(
                    join(vec![
                        rear(up, 0.75),
                        turns(&[
                            ("upperarm_l", [-0.9 * up + 0.3 * paw, 0.0, 0.0]),
                            ("upperarm_r", [-0.9 * up - 0.3 * paw, 0.0, 0.0]),
                        ]),
                        both("lowerarm", [1.3 * up, 0.0, 0.0]),
                        turns(&[("neck_01", [-0.4 * up, 0.0, 0.0])]),
                    ]),
                    Some([0.0, -0.1 * up * k, 0.0]),
                )
            });
        }
    }
    clips
}

/// The extra heads' turns on top of a pose: each moves as the first does, a little behind it,
/// swaying on its own. A chimera's are its goat's and its dragon's, whose neck bends in three.
fn with_heads(sp: &Species, name: &str, duration: f64, pose: PoseFn) -> PoseFn {
    let heads = if sp.has("heads") {
        (sp.heads.unwrap_or(1.0) - 1.0) as usize
    } else {
        2
    };
    let chimera = sp.has("chimera");
    // A looping clip's beat comes round from its end, and its sways come round with it, about
    // every 2.5 s.
    let looped = name.ends_with("_Loop");
    let sways = (duration / 2.5).round().max(1.0);
    Rc::new(move |t| {
        let mut q = pose(t);
        let zero = [0.0; 3];
        for i in 0..heads {
            let back = t - 0.06 * (i + 1) as f64;
            let lag = pose(if looped {
                back.rem_euclid(duration)
            } else {
                back.max(0.0)
            });
            let sway = 0.15 * (TAU * sways * t / duration + 2.4 * i as f64).sin();
            let neck = lag.get("neck_01").unwrap_or(zero);
            q.turn(&format!("neck{}_01", i + 2), [neck[0], neck[1] + sway, neck[2]]);
            q.turn(&format!("head{}", i + 2), lag.get("head").unwrap_or(zero));
            q.turn(&format!("jaw{}", i + 2), lag.get("jaw").unwrap_or(zero));
            if chimera && i == 1 {
                // The dragon's long neck takes the bend in three, swaying more toward the head.
                let bend = [neck[0] / 3.0, (neck[1] + sway) / 3.0, neck[2] / 3.0];
                for k in 1..=3 {
                    let more = 0.08 * f64::from(k) * (TAU * sways * t / duration + 0.9 * f64::from(k)).sin();
                    q.turn(&format!("neck3_0{k}"), [bend[0], bend[1] + more, bend[2]]);
                }
            }
        }
        q
    })
}

/// The bones of a chimera's scorpion tail, root to sting.
const STING: [&str; 5] = ["sting_01", "sting_02", "sting_03", "sting_04", "sting_05"];

/// A chimera's wings and tail on top of clip `name`: its wings folded along its back, spread
/// and beating as it fights or roars, flung open as it's hit and dropping as it dies; its tail
/// swaying over its back, drawn back and driven forward over its heads as it attacks.
fn with_chimera(name: &'static str, duration: f64, pose: PoseFn) -> PoseFn {
    Rc::new(move |t| {
        let mut q = pose(t);
        let u = t / duration;
        // How far the wings are spread, 0 folded to 1 wide, and how high they beat.
        let (spread, beat) = match name {
            "Swipe" | "Pounce" | "Roar" => {
                let open = hump(u, 0.0, 0.2, 0.8, 1.0);
                (open, open * (0.5 + 0.3 * (TAU * 2.0 * u).sin()))
            }
            "Hit" => (0.6 * hump(u, 0.0, 0.15, 0.3, 1.0), 0.0),
            "Death" => (0.7 * ease(u / 0.6), -0.5 * ease(u / 0.8)),
            _ => (0.0, 0.04 * (TAU * u).sin()),
        };
        let fold = 1.0 - spread;
        q.both("wing_01", [0.0, 1.4 * fold, 0.4 * fold + beat]);
        q.both("wing_02", [0.0, -2.2 * fold, 0.4 * fold + 0.7 * beat]);
        q.both("wing_03", [0.0, 2.4 * fold, 0.4 * beat]);
        // The tail: back, then over and down at what's ahead.
        let (draw, stab) = match name {
            "Swipe" | "Pounce" => (hump(u, 0.0, 0.25, 0.3, 0.45), hump(u, 0.3, 0.45, 0.6, 1.0)),
            _ => (0.0, 0.0),
        };
        let limp = if name == "Death" { ease(u / 0.7) } else { 0.0 };
        let back = [-0.3, -0.1, 0.0, 0.2, 0.2];
        let ahead = [0.7, 0.45, 0.1, -0.3, -0.35];
        for (i, bone) in STING.iter().enumerate() {
            let fi = i as f64;
            let sway = 0.1 * (TAU * u - 0.6 * fi).sin() * (1.0 - stab) * (1.0 - limp);
            q.turn(
                bone,
                [
                    back[i] * draw + ahead[i] * stab - 0.35 * limp * (1.0 - 0.2 * fi),
                    sway,
                    0.0,
                ],
            );
        }
        q
    })
}

/// A trunk's turns on top of a pose: it sways, curls up for a trumpet, and tucks back to charge
/// or gore.
fn with_trunk(name: &'static str, duration: f64, pose: PoseFn) -> PoseFn {
    Rc::new(move |t| {
        let mut q = pose(t);
        let u = t / duration;
        let up = if name == "Roar" {
            hump(u, 0.05, 0.25, 0.75, 0.95)
        } else {
            0.0
        };
        let tuck = if name == "Charge" || name == "Gore" {
            hump(u, 0.0, 0.2, 0.7, 1.0)
        } else if name == "Stomp" {
            -0.8 * hump(u, 0.05, 0.4, 0.55, 0.8)
        } else {
            0.0
        };
        let sway = 0.12 * (TAU * u).sin() * (1.0 - up);
        for i in 1..=4 {
            let fi = f64::from(i);
            q.turn(
                &format!("trunk_0{i}"),
                [
                    -0.8 * up * if i == 1 { 0.6 } else { 1.0 } + 0.25 * tuck,
                    sway * (0.5 + 0.2 * fi),
                    0.0,
                ],
            );
        }
        q
    })
}

/// A look's clips.
pub fn clips(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    let Some(sp) = species_of(look, bodies) else {
        return Vec::new();
    };
    let sp = Rc::new(sp);
    // A slow species does everything a third slower.
    let slow = if sp.has("slow") { 1.35 } else { 1.0 };
    family_clips(&sp)
        .0
        .into_iter()
        .map(|made| {
            let Made {
                name,
                mut duration,
                mut pose,
                mut speed,
                breath,
            } = made;
            if sp.has("hop") && (name == "Walk_Loop" || name == "Run_Fwd_Loop") {
                if name == "Walk_Loop" {
                    (duration, pose, speed) = (1.0, Rc::new(hop(&sp, 1.0, 0.6)), 2.2 * sp.l);
                } else {
                    (duration, pose, speed) = (0.6, Rc::new(hop(&sp, 0.6, 1.0)), 7.0 * sp.l);
                }
            }
            let moved = if sp.has("trunk") {
                with_trunk(name, duration, pose)
            } else if sp.has("chimera") {
                with_chimera(name, duration, with_heads(&sp, name, duration, pose))
            } else if sp.has("heads") {
                with_heads(&sp, name, duration, pose)
            } else {
                pose
            };
            let mut posed = Posed::new(name, duration * slow, speed / slow, move |t| moved(t / slow));
            posed.breath = breath.map(|b| b.map(|t| t * slow));
            posed
        })
        .collect()
}

/// Roles set over others, each set again keeping its place.
fn over(base: &mut Roles, list: &[(&'static str, Option<&'static str>)]) {
    for &(role, clip) in list {
        match base.iter_mut().find(|(r, _)| *r == role) {
            Some(entry) => entry.1 = clip,
            None => base.push((role, clip)),
        }
    }
}

/// The clip for each creature role.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    let Some(sp) = species_of(look, bodies) else {
        return Vec::new();
    };
    let mut roles: Roles = vec![
        ("idle", Some("Idle_Loop")),
        ("walk", Some("Walk_Loop")),
        ("run", Some("Run_Fwd_Loop")),
        ("hit", Some("Hit")),
        ("death", Some("Death")),
        ("shoot", None),
        ("cast", None),
        ("battleCry", Some("Roar")),
    ];
    if sp.is("lizard") {
        over(
            &mut roles,
            &[
                ("attack", Some("Bite")),
                ("bigAttack", Some("Lunge")),
                (
                    "cast",
                    if look.body == "basilisk" {
                        Some("Hiss")
                    } else {
                        None
                    },
                ),
                ("battleCry", Some("Hiss")),
                ("hit", Some(if sp.has("shell") { "Hide" } else { "Hit" })),
            ],
        );
    } else if sp.has("chestBeat") {
        over(
            &mut roles,
            &[
                ("attack", Some("Bite")),
                ("bigAttack", Some("Slam")),
                ("battleCry", Some("ChestBeat")),
            ],
        );
    } else if sp.is("ursine") {
        over(
            &mut roles,
            &[
                ("attack", Some("Bite")),
                ("bigAttack", Some("Rear")),
                ("cast", Some("Roar")),
            ],
        );
    } else if sp.is("pachyderm") {
        if sp.has("trunk") {
            over(
                &mut roles,
                &[("attack", Some("Gore")), ("bigAttack", Some("Stomp"))],
            );
        } else {
            over(
                &mut roles,
                &[
                    ("attack", Some(if sp.has("noseHorn") { "Gore" } else { "Bite" })),
                    ("bigAttack", Some("Charge")),
                ],
            );
        }
    } else if sp.is("feline") {
        over(
            &mut roles,
            &[("attack", Some("Swipe")), ("bigAttack", Some("Pounce"))],
        );
    } else if sp.is("hoofed") {
        if sp.tail == "horse" {
            over(
                &mut roles,
                &[("attack", Some("Kick")), ("bigAttack", Some("Rear"))],
            );
        } else {
            over(
                &mut roles,
                &[("attack", Some("Gore")), ("bigAttack", Some("Charge"))],
            );
        }
    } else {
        let howls = look.body == "wolf" || look.body == "deshaug";
        over(
            &mut roles,
            &[
                ("attack", Some("Bite")),
                ("bigAttack", Some("Leap")),
                ("cast", if look.body == "wolf" { Some("Howl") } else { None }),
                ("breath", if sp.has("breath") { Some("Breathe") } else { None }),
                (
                    "battleCry",
                    Some(if sp.has("laugh") {
                        "Laugh"
                    } else if howls {
                        "Howl"
                    } else {
                        "Roar"
                    }),
                ),
            ],
        );
    }
    roles
}

#[cfg(test)]
#[test]
fn every_four_legged_body_is_sound_in_every_coloration() {
    super::tests::check_rebuilt(&["canine", "feline", "ursine", "hoofed", "lizard", "pachyderm"]);
}
