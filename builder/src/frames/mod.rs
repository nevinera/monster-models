//! The skeletons creatures are built on besides the humanoid's, a port of the old client's
//! `character/frames.js` and the frames it names: for each, how to build a mesh for a look (as
//! `body_mesh` does a person's, with the scale its clips move the pelvis by), its clips, made in
//! code from a pose at each moment rather than baked, and the clip for each creature role.
//!
//! What the frames share comes from the old client's `rig.js`. Bones in these bodies rest
//! unturned, so a clip's turns are about the body's own axes: about x, positive tips a bone
//! pointing up forward and one pointing forward down; about y, positive turns +x toward -z; about
//! z, positive turns +x toward +y.

pub mod bat;
pub mod beast;
pub mod bird;
pub mod crawler;
pub mod dragon;
pub mod eyeshaug;
pub mod fish;
pub mod giant;
pub mod ite;
pub mod quadruped;
pub mod revenant;
pub mod serpent;
pub mod shaug;
pub mod slime;
pub mod strider;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::bodies::Bodies;
use super::body::{BodyMesh, Bone};
use super::clips::{Clip, Rig, Track};
use super::look::Look;
use super::math::{V3, js_round, mul};
use super::mesh::{MeshOut, Paint};
use super::quat::euler_xyz;

/// A full turn.
pub const TAU: f64 = std::f64::consts::PI * 2.0;

/// The frames, each building the bodies on some skeletons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Quadruped,
    Dragon,
    Serpent,
    Fish,
    Bat,
    Crawler,
    Slime,
    Bird,
    Strider,
    Eyeshaug,
    Shaug,
    Ite,
    Revenant,
    Giant,
}

/// The frame bodies on a skeleton are built by, or None for a humanoid's, or one not built yet,
/// which stands as a humanoid.
pub fn frame_of(skeleton: &str) -> Option<Frame> {
    Some(match skeleton {
        "canine" | "feline" | "ursine" | "hoofed" | "lizard" | "pachyderm" => Frame::Quadruped,
        "dragon" => Frame::Dragon,
        "serpent" => Frame::Serpent,
        "fish" | "ray" => Frame::Fish,
        "bat" => Frame::Bat,
        "crawler" => Frame::Crawler,
        "slime" => Frame::Slime,
        "bird" => Frame::Bird,
        "strider" => Frame::Strider,
        "eyeshaug" => Frame::Eyeshaug,
        "shaug" => Frame::Shaug,
        "ite" => Frame::Ite,
        "revenant" => Frame::Revenant,
        "giant" => Frame::Giant,
        _ => return None,
    })
}

/// Whether body `name` is built of the new bodies' parts rather than the old client's: every
/// animal family and the slimes, but not the wisp or the creatures on a person's skeleton.
pub fn rebuilt(name: &str, bodies: &Bodies) -> bool {
    const FAMILIES: [&str; 20] = [
        "canine",
        "feline",
        "ursine",
        "hoofed",
        "lizard",
        "pachyderm",
        "bird",
        "crawler",
        "serpent",
        "strider",
        "fish",
        "ray",
        "dragon",
        "bat",
        "eyeshaug",
        "shaug",
        "ite",
        "revenant",
        "giant",
        "slime",
    ];
    let name = name.strip_prefix("core:").unwrap_or(name);
    // A wisp is on a slime's bones, but keeps the old client's glowing orb.
    let wisp = |b: &super::bodies::BodyDef| b.shape.get("wisp").is_some_and(|w| w.as_bool() == Some(true));
    bodies
        .get(name)
        .is_some_and(|b| FAMILIES.contains(&b.skeleton.as_str()) && !wisp(b))
}

/// The frame a look's body is built by, if it isn't a humanoid's.
pub fn frame_of_look(look: &Look, bodies: &Bodies) -> Option<Frame> {
    frame_of(&bodies.get(&look.body)?.skeleton)
}

/// The mesh of a look on a frame, or None where the frame can't build it (its body's shape is
/// missing).
pub fn mesh(look: &Look, bodies: &Bodies) -> Option<BodyMesh> {
    match frame_of_look(look, bodies)? {
        Frame::Quadruped => quadruped::mesh(look, bodies),
        Frame::Dragon => dragon::mesh(look, bodies),
        Frame::Serpent => serpent::mesh(look, bodies),
        Frame::Fish => fish::mesh(look, bodies),
        Frame::Bat => bat::mesh(look, bodies),
        Frame::Crawler => crawler::mesh(look, bodies),
        Frame::Slime => slime::mesh(look, bodies),
        Frame::Bird => bird::mesh(look, bodies),
        Frame::Strider => strider::mesh(look, bodies),
        Frame::Eyeshaug => eyeshaug::mesh(look, bodies),
        Frame::Shaug => shaug::mesh(look, bodies),
        Frame::Ite => ite::mesh(look, bodies),
        Frame::Revenant => revenant::mesh(look, bodies),
        Frame::Giant => giant::mesh(look, bodies),
    }
}

/// A look's clips on its frame, each posed at every moment, before they're sampled.
pub fn posed(look: &Look, bodies: &Bodies) -> Vec<Posed> {
    match frame_of_look(look, bodies) {
        Some(Frame::Quadruped) => quadruped::clips(look, bodies),
        Some(Frame::Dragon) => dragon::clips(look, bodies),
        Some(Frame::Serpent) => serpent::clips(look, bodies),
        Some(Frame::Fish) => fish::clips(look, bodies),
        Some(Frame::Bat) => bat::clips(look, bodies),
        Some(Frame::Crawler) => crawler::clips(look, bodies),
        Some(Frame::Slime) => slime::clips(look, bodies),
        Some(Frame::Bird) => bird::clips(look, bodies),
        Some(Frame::Strider) => strider::clips(look, bodies),
        Some(Frame::Eyeshaug) => eyeshaug::clips(look, bodies),
        Some(Frame::Shaug) => shaug::clips(look, bodies),
        Some(Frame::Ite) => ite::clips(look, bodies),
        Some(Frame::Revenant) => revenant::clips(look, bodies),
        Some(Frame::Giant) => giant::clips(look, bodies),
        None => Vec::new(),
    }
}

/// Clip `name` of a look on its frame, sampled for `rig`, or None where it has no such clip.
pub fn clip(look: &Look, bodies: &Bodies, rig: &Rig, name: &str) -> Option<Clip> {
    posed(look, bodies)
        .into_iter()
        .find(|p| p.name == name)
        .map(|p| sampled(rig, &p))
}

/// The names of a look's clips on its frame, in the order the frame makes them.
pub fn clip_names(look: &Look, bodies: &Bodies) -> Vec<String> {
    posed(look, bodies).into_iter().map(|p| p.name).collect()
}

pub use wanderdelve_models::clips::{Roles, role};

/// The roles' clips of a look on its frame.
pub fn roles(look: &Look, bodies: &Bodies) -> Roles {
    match frame_of_look(look, bodies) {
        Some(Frame::Quadruped) => quadruped::roles(look, bodies),
        Some(Frame::Dragon) => dragon::roles(look, bodies),
        Some(Frame::Serpent) => serpent::roles(look, bodies),
        Some(Frame::Fish) => fish::roles(look, bodies),
        Some(Frame::Bat) => bat::roles(look, bodies),
        Some(Frame::Crawler) => crawler::roles(look, bodies),
        Some(Frame::Slime) => slime::roles(look, bodies),
        Some(Frame::Bird) => bird::roles(look, bodies),
        Some(Frame::Strider) => strider::roles(look, bodies),
        Some(Frame::Eyeshaug) => eyeshaug::roles(look, bodies),
        Some(Frame::Shaug) => shaug::roles(look, bodies),
        Some(Frame::Ite) => ite::roles(look, bodies),
        Some(Frame::Revenant) => revenant::roles(look, bodies),
        Some(Frame::Giant) => giant::roles(look, bodies),
        None => Vec::new(),
    }
}

/// A body's own height in feet, as its frame shapes it before scaling it to a look's height
/// (frames.js's nativeHeight), or None for a humanoid's: worked out from the look's frame built
/// a foot tall. The old client kept the first look's for each body; this works it out afresh.
pub fn native_height(look: &Look, bodies: &Bodies) -> Option<f64> {
    frame_of_look(look, bodies)?;
    let one = Look {
        height: 1.0,
        ..look.clone()
    };
    Some(1.0 / mesh(&one, bodies)?.scale)
}

/// A body's shape (bodies.js's shapesOn): its `shape` with its skeleton as `family`, unless the
/// shape names one of its own.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub family: String,
    pub map: Map<String, Value>,
}

impl Shape {
    /// A setting, as JSON.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.map.get(key).filter(|v| !v.is_null())
    }

    /// A number setting, if it's a number.
    pub fn num(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(Value::as_f64)
    }

    /// A number setting, or `default` where it's missing (as `sp.key ?? default`).
    pub fn n(&self, key: &str, default: f64) -> f64 {
        self.num(key).unwrap_or(default)
    }

    /// A text setting.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Value::as_str)
    }

    /// Whether a setting is truthy, as JavaScript reads it.
    pub fn truthy(&self, key: &str) -> bool {
        self.get(key).is_some_and(super::recipe::is_truthy)
    }

    /// A list of numbers.
    pub fn nums(&self, key: &str) -> Vec<f64> {
        self.get(key)
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect())
            .unwrap_or_default()
    }
}

/// The shape of body `name` if it's built on one of `skeletons`, else of `fallback`'s (as
/// `SPECIES[look.body] ?? SPECIES.wolf`), or None where neither is.
pub fn shape_of(bodies: &Bodies, name: &str, skeletons: &[&str], fallback: &str) -> Option<Shape> {
    let on = |name: &str| {
        let body = bodies.get(name)?;
        if !skeletons.contains(&body.skeleton.as_str()) {
            return None;
        }
        let family = body
            .shape
            .get("family")
            .and_then(Value::as_str)
            .unwrap_or(&body.skeleton)
            .to_string();
        Some(Shape {
            family,
            map: body.shape.clone(),
        })
    };
    on(name).or_else(|| on(fallback))
}

/// Whether body `name` is built on one of `skeletons`.
pub fn shape_is(bodies: &Bodies, name: &str, skeletons: &[&str]) -> bool {
    bodies
        .get(name)
        .is_some_and(|b| skeletons.contains(&b.skeleton.as_str()))
}

/// Eased from 0 to 1 as `t` goes from 0 to 1.
pub fn ease(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// Rises to 1 from `a` to `b`, holds, and falls back to 0 from `c` to `d`, eased, `u` from 0 to 1.
pub fn hump(u: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    ease((u - a) / (b - a)) * (1.0 - ease((u - c) / (d - c)))
}

/// `p` turned by `angle` about the vertical line through `about`.
pub fn turned_y(p: V3, about: V3, angle: f64) -> V3 {
    let (x, z) = (p[0] - about[0], p[2] - about[2]);
    let (c, s) = (angle.cos(), angle.sin());
    [about[0] + x * c + z * s, p[1], about[2] - x * s + z * c]
}

/// A joint: its name, its parent's, and where it is.
pub type Joint = (String, Option<String>, V3);

/// A joint from names as they're written.
pub fn joint(name: impl Into<String>, parent: Option<&str>, at: V3) -> Joint {
    (name.into(), parent.map(str::to_string), at)
}

/// Joints as bones, parents first, scaled by `s`, each ending in `_l` mirrored to `_r`.
pub fn mirrored(joints: &[Joint], s: f64) -> Vec<Bone> {
    let mut out = Vec::new();
    for (name, parent, at) in joints {
        out.push(Bone {
            name: name.clone(),
            parent: parent.clone(),
            at: mul(*at, s),
        });
        if let Some(base) = name.strip_suffix("_l") {
            let parent = parent.as_ref().map(|p| match p.strip_suffix("_l") {
                Some(b) => format!("{b}_r"),
                None => p.clone(),
            });
            out.push(Bone {
                name: format!("{base}_r"),
                parent,
                at: mul([-at[0], at[1], at[2]], s),
            });
        }
    }
    out
}

/// Each bone's place in a skeleton, by name.
pub fn index_of(bones: &[Bone]) -> HashMap<String, usize> {
    bones
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.clone(), i))
        .collect()
}

/// A face's color from a tag, as frames write them: an area, or an area and its tone
/// (`"mane@0.85"`).
pub fn tag(tag: &str) -> Paint {
    match tag.split_once('@') {
        Some((area, tone)) => Paint::Area(area.to_string(), tone.parse().unwrap_or(f64::NAN)),
        None => Paint::area(tag),
    }
}

/// What `out` collected, its corners scaled by `s` as stored, on `canonical`'s bones scaled
/// the same, the mesh's scale `s`.
pub fn scaled(out: MeshOut, canonical: &[Bone], s: f64, glow: bool) -> BodyMesh {
    BodyMesh {
        bones: canonical
            .iter()
            .map(|b| Bone {
                at: mul(b.at, s),
                ..b.clone()
            })
            .collect(),
        positions: out
            .positions
            .iter()
            .map(|&v| (f64::from(v as f32) * s) as f32)
            .collect(),
        colors: out.colors.iter().map(|&v| v as f32).collect(),
        skin_index: out.skin_index,
        skin_weight: out.skin_weight.iter().map(|&v| v as f32).collect(),
        mail: out.marks.iter().map(|&v| v as f32).collect(),
        patterns: Vec::new(),
        pattern_at: Vec::new(),
        scale: s,
        glow,
        glows: Vec::new(),
        flows: Vec::new(),
        tinted: out.tinted,
        parts: out.parts,
        part_names: out.part_names,
        paints: out.paints,
        paint_list: out.paint_list,
        paint_notes: Vec::new(),
        wears: out.wears,
        wear_list: out.wear_list,
        frame_painting: out.frame_painting,
    }
}

/// The highest corner `out` has collected, as stored, for a frame scaled so its top is the
/// look's height.
pub fn top_of(out: &MeshOut) -> f64 {
    let mut top = 0.0f64;
    for p in out.positions.chunks(3) {
        top = top.max(f64::from(p[1] as f32));
    }
    top
}

/// A pose at a moment: each bone's turn (Euler angles about x, then y, then z), how far each is
/// stretched (1 as it rests), and how far the pelvis moves, in the body's own feet. Settings go in
/// the order they're first made; setting one again keeps its place, as a JavaScript object's keys.
#[derive(Debug, Clone, Default)]
pub struct Pose {
    pub bones: Vec<(String, V3)>,
    pub scale: Vec<(String, V3)>,
    pub pelvis: Option<V3>,
}

fn put(list: &mut Vec<(String, V3)>, name: &str, v: V3) {
    match list.iter_mut().find(|(n, _)| n == name) {
        Some(entry) => entry.1 = v,
        None => list.push((name.to_string(), v)),
    }
}

impl Pose {
    /// Turns bone `name`.
    pub fn turn(&mut self, name: &str, v: V3) -> &mut Self {
        put(&mut self.bones, name, v);
        self
    }

    /// Turns `name_l` by `[x, y, z]` and `name_r` by its mirror, `[x, -y, -z]`.
    pub fn both(&mut self, name: &str, [x, y, z]: V3) -> &mut Self {
        self.turn(&format!("{name}_l"), [x, y, z]);
        self.turn(&format!("{name}_r"), [x, -y, -z])
    }

    /// Stretches bone `name`.
    pub fn stretch(&mut self, name: &str, v: V3) -> &mut Self {
        put(&mut self.scale, name, v);
        self
    }

    /// Moves the pelvis.
    pub fn lift(&mut self, v: V3) -> &mut Self {
        self.pelvis = Some(v);
        self
    }

    /// Bone `name`'s turn, if it has one.
    pub fn get(&self, name: &str) -> Option<V3> {
        self.bones.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// Bone `name`'s stretch, if it has one.
    pub fn stretch_of(&self, name: &str) -> Option<V3> {
        self.scale.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// Every turn of `other` set over this pose's (as `{ ...this, ...other }` on bones).
    pub fn with(&mut self, other: &[(String, V3)]) -> &mut Self {
        for (n, v) in other {
            put(&mut self.bones, n, *v);
        }
        self
    }
}

/// A clip as a frame makes it: its name, how long it lasts, its pose at each moment (seconds from
/// 0), its speed along the ground in the body's own feet a second, and when a breath starts and
/// stops in it, for one that breathes.
pub struct Posed {
    pub name: String,
    pub duration: f64,
    pub pose: Box<dyn Fn(f64) -> Pose>,
    pub speed: f64,
    pub breath: Option<[f64; 2]>,
}

impl Posed {
    /// A clip `duration` long, posed by `pose`, moving at `speed`.
    pub fn new(name: &str, duration: f64, speed: f64, pose: impl Fn(f64) -> Pose + 'static) -> Self {
        Self {
            name: name.to_string(),
            duration,
            pose: Box::new(pose),
            speed,
            breath: None,
        }
    }
}

/// Clips are sampled this many times a second.
const FPS: f64 = 30.0;

/// A frame's clip sampled for `rig` (rig.js's sampled): each bone's turn and stretch and the
/// pelvis's place at each frame, the pelvis moving by the rig's scale.
pub fn sampled(rig: &Rig, posed: &Posed) -> Clip {
    let s = rig.scale;
    let duration = posed.duration;
    let frames = (js_round(duration * FPS) as usize + 1).max(2);
    let times: Vec<f32> = (0..frames)
        .map(|f| ((f as f64 / (frames - 1) as f64) * duration) as f32)
        .collect();
    let poses: Vec<Pose> = times.iter().map(|&t| (posed.pose)(f64::from(t))).collect();
    let names = |list: fn(&Pose) -> &Vec<(String, V3)>| {
        let mut out: Vec<(String, usize)> = Vec::new();
        for q in &poses {
            for (name, _) in list(q) {
                if out.iter().any(|(n, _)| n == name) {
                    continue;
                }
                if let Some(i) = rig.index(name) {
                    out.push((name.clone(), i));
                }
            }
        }
        out
    };
    let mut tracks = Vec::new();
    for (bone, i) in names(|q| &q.bones) {
        let values = poses
            .iter()
            .map(|q| euler_xyz(q.get(&bone).unwrap_or([0.0; 3])).map(|v| v as f32))
            .collect();
        tracks.push((i, Track::Turn(values)));
    }
    for (bone, i) in names(|q| &q.scale) {
        let values = poses
            .iter()
            .map(|q| q.stretch_of(&bone).unwrap_or([1.0; 3]).map(|v| v as f32))
            .collect();
        tracks.push((i, Track::Stretch(values)));
    }
    if let Some(pelvis) = rig.index("pelvis") {
        let rest = rig.offset(pelvis);
        let rest = [rest.x, rest.y, rest.z];
        let values = poses
            .iter()
            .map(|q| {
                let moved = q.pelvis.unwrap_or([0.0; 3]);
                [0, 1, 2].map(|k| (rest[k] + moved[k] * s) as f32)
            })
            .collect();
        tracks.push((pelvis, Track::Place(values)));
    }
    Clip {
        name: posed.name.clone(),
        duration,
        speed: posed.speed,
        breath: posed.breath,
        times,
        tracks,
    }
}

/// The rig a frame's mesh is posed on, its clips moving the pelvis by the mesh's scale.
pub fn rig_of(mesh: &BodyMesh) -> Rig {
    Rig::scaled(&mesh.bones, mesh.scale)
}
