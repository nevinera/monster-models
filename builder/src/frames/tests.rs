//! Frames held to the old client's: testdata/character-frames.json, made by running the old
//! client's frames under node (`$CLUSTER_ROOT/tmp/stock-packages/frames.mjs`), holds for each
//! case a recipe and the look it resolves to, the body's own height, the mesh summed and sampled,
//! its roles' clips, its clips, and its bones' skinning matrices through them. The rebuilt
//! animals are held to what a body must be instead, as the old client's bodies are no longer
//! theirs.

use serde_json::Value;

use super::super::look::Look;
use super::super::recipe::resolve_recipe_value;
use super::{clip, clip_names, mesh, native_height, rig_of, roles};
use crate::testing::{as_now, close, fixture, lcg, near, num, sum};

pub(crate) use crate::testing::creature_bodies;

/// The creature bodies with the new bodies' variants the shipped data doesn't have yet: a jelly
/// and an ooze, slimes of the other styles, and a hydra on a dragon's bones.
pub(crate) fn with_variants(mut bodies: crate::bodies::Bodies) -> crate::bodies::Bodies {
    let slime = bodies.get("slime").unwrap().clone();
    for style in ["jelly", "ooze"] {
        let mut b = slime.clone();
        b.shape.insert("style".into(), style.into());
        bodies.insert(style, b);
    }
    let mut hydra = bodies.get("dragon").unwrap().clone();
    hydra.shape.remove("span");
    for (k, v) in [("heads", 5.0), ("neck", 1.25), ("neckGirth", 0.6)] {
        hydra.shape.insert(k.into(), v.into());
    }
    hydra.shape.insert("breath".into(), false.into());
    bodies.insert("dragon-hydra", hydra);
    for (name, body) in shaugs()
        .into_iter()
        .chain(ites())
        .chain(revenants())
        .chain(giants())
    {
        bodies.insert(name, body);
    }
    bodies
}

/// A body on `skeleton` of shape `shape`, its areas each painted in two colorations.
fn made(skeleton: &str, shape: Value) -> crate::bodies::BodyDef {
    crate::bodies::BodyDef::from_value(&serde_json::json!({
        "skeleton": skeleton,
        "shape": shape,
        "look": {"height": [5, 5], "build": [0.5, 0.5]},
        "patterns": {"standard": {
            "colors": {"eyeWhites": "#ede6d1", "dark": "#120a10", "teeth": "#ebe6cc"},
            "areas": {"hide": "hide", "mouth": "mouth", "eyes": "eyes", "eyeWhites": "eyeWhites",
                "dark": "dark", "teeth": "teeth"},
        }},
        "colorations": [
            {"name": "abyss", "pattern": "standard",
                "colors": {"hide": "#6a4a78", "mouth": "#a0304a", "eyes": "#ff8a20"}},
            {"name": "bile", "pattern": "standard",
                "colors": {"hide": "#5a6a3a", "mouth": "#7a2a4a", "eyes": "#c0ff40"}},
        ],
    }))
}

/// A shaug of every kind.
pub(crate) fn shaugs() -> Vec<(String, crate::bodies::BodyDef)> {
    super::shaug::KINDS
        .iter()
        .map(|kind| {
            (
                format!("shaug-{kind}"),
                made("shaug", serde_json::json!({"kind": kind})),
            )
        })
        .collect()
}

/// An elemental of every kind in its own element, and some in others: tinted elements, glowing
/// or not, so flowing flames and lava are built too.
pub(crate) fn ites() -> Vec<(String, crate::bodies::BodyDef)> {
    let mut out: Vec<_> = super::ite::KINDS
        .iter()
        .map(|kind| {
            (
                format!("ite-{kind}"),
                made("ite", serde_json::json!({"kind": kind})),
            )
        })
        .collect();
    for (kind, element, glow) in [
        ("hound", "flame", true),
        ("ooze", "liquid", true),
        ("serpent", "liquid", false),
        ("candle", "flame", false),
        ("cloud", "vapor", false),
    ] {
        let shape = serde_json::json!({"kind": kind, "element": element, "glow": glow});
        out.push((format!("ite-{kind}-{element}"), made("ite", shape)));
    }
    out
}

/// A giant of every kind.
pub(crate) fn giants() -> Vec<(String, crate::bodies::BodyDef)> {
    super::giant::KINDS
        .iter()
        .map(|kind| {
            (
                format!("giant-{kind}"),
                made("giant", serde_json::json!({"kind": kind})),
            )
        })
        .collect()
}

/// A revenant of every kind.
pub(crate) fn revenants() -> Vec<(String, crate::bodies::BodyDef)> {
    super::revenant::KINDS
        .iter()
        .map(|kind| {
            (
                format!("revenant-{kind}"),
                made("revenant", serde_json::json!({"kind": kind})),
            )
        })
        .collect()
}

/// Holds the frames of the fixture's cases on `skeletons` to the old client's, panicking with
/// every difference.
pub(crate) fn check(skeletons: &[&str]) {
    let bodies = creature_bodies();
    let frames = fixture("character-frames.json");
    let mut failures = Vec::new();
    let mut checked = 0;
    for case in frames["cases"].as_array().unwrap() {
        if !skeletons.contains(&case["skeleton"].as_str().unwrap()) {
            continue;
        }
        let body = case["look"]["body"].as_str().unwrap_or("");
        if super::rebuilt(body, &bodies) {
            continue;
        }
        checked += 1;
        let name = case["name"].as_str().unwrap();
        let mut fail = |what: String| failures.push(format!("{name}: {what}"));
        let resolved = Value::Object(resolve_recipe_value(
            &case["recipe"],
            &bodies,
            &mut lcg(case["seed"].as_u64().unwrap()),
        ));
        if !close(&resolved, &as_now(&case["look"])) {
            fail(format!("look {resolved}, want {}", case["look"]));
        }
        let look = Look::from_value(&case["look"]);
        let native = native_height(&look, &bodies).unwrap_or(f64::NAN);
        if !near(native, num(&case["native"]), 1e-9) {
            fail(format!("native height {native}, want {}", case["native"]));
        }
        let Some(mesh) = mesh(&look, &bodies) else {
            fail("no mesh".into());
            continue;
        };
        let want = &case["mesh"];
        let n = mesh.positions.len() / 3;
        if n as u64 != want["vertices"].as_u64().unwrap() {
            fail(format!("{n} vertices, want {}", want["vertices"]));
            continue;
        }
        if !near(mesh.scale, num(&want["scale"]), 1e-9) || mesh.glow != want["glow"].as_bool().unwrap() {
            fail(format!(
                "scale {} glow {}, want {} {}",
                mesh.scale, mesh.glow, want["scale"], want["glow"]
            ));
        }
        let bones = want["bones"].as_array().unwrap();
        if mesh.bones.len() != bones.len() {
            fail(format!("{} bones, want {}", mesh.bones.len(), bones.len()));
        }
        for (got, b) in mesh.bones.iter().zip(bones) {
            let at_ok = (0..3).all(|k| (got.at[k] - num(&b["at"][k])).abs() <= 2e-6);
            if got.name != b["name"].as_str().unwrap()
                || got.parent.as_deref() != b["parent"].as_str()
                || !at_ok
            {
                fail(format!("bone {got:?}, want {b}"));
            }
        }
        let sums = &want["sums"];
        for (what, got) in [
            ("positions", sum(mesh.positions.iter().map(|&v| f64::from(v)), 3)),
            ("colors", sum(mesh.colors.iter().map(|&v| f64::from(v)), 3)),
            ("skinIndex", sum(mesh.skin_index.iter().map(|&v| f64::from(v)), 4)),
            (
                "skinWeight",
                sum(mesh.skin_weight.iter().map(|&v| f64::from(v)), 4),
            ),
            ("mail", sum(mesh.mail.iter().map(|&v| f64::from(v)), 1)),
        ] {
            if !near(got, num(&sums[what]), 1e-6) {
                fail(format!("{what} sum {got}, want {}", sums[what]));
            }
        }
        for sample in want["samples"].as_array().unwrap() {
            let i = sample["i"].as_u64().unwrap() as usize;
            let floats = |key: &str, got: &[f32], width: usize| {
                (0..width).all(|k| near(f64::from(got[i * width + k]), num(&sample[key][k]), 1e-6))
            };
            let index_ok = (0..4)
                .all(|k| u64::from(mesh.skin_index[i * 4 + k]) == sample["skinIndex"][k].as_u64().unwrap());
            if !floats("position", &mesh.positions, 3)
                || !floats("color", &mesh.colors, 3)
                || !floats("skinWeight", &mesh.skin_weight, 4)
                || !index_ok
            {
                fail(format!(
                    "corner {i}: {:?} {:?} {:?} {:?}, want {sample}",
                    &mesh.positions[i * 3..i * 3 + 3],
                    &mesh.colors[i * 3..i * 3 + 3],
                    &mesh.skin_index[i * 4..i * 4 + 4],
                    &mesh.skin_weight[i * 4..i * 4 + 4]
                ));
                break;
            }
        }
        let got_roles = roles(&look, &bodies);
        let want_roles = case["roles"].as_object().unwrap();
        let roles_ok = got_roles.len() == want_roles.len()
            && got_roles.iter().all(|(role, clip)| {
                want_roles
                    .get(*role)
                    .is_some_and(|w| w.as_str() == *clip && (clip.is_some() || w.is_null()))
            });
        if !roles_ok {
            fail(format!("roles {got_roles:?}, want {}", case["roles"]));
        }
        let names = clip_names(&look, &bodies);
        let want_names: Vec<&str> = case["clips"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["name"].as_str().unwrap())
            .collect();
        if names != want_names {
            fail(format!("clips {names:?}, want {want_names:?}"));
            continue;
        }
        let rig = rig_of(&mesh);
        for want in case["clips"].as_array().unwrap() {
            let clip_name = want["name"].as_str().unwrap();
            let got = clip(&look, &bodies, &rig, clip_name).unwrap();
            let breath = want["breath"].as_array().map(|b| [num(&b[0]), num(&b[1])]);
            let breath_ok = match (got.breath, breath) {
                (Some(a), Some(b)) => near(a[0], b[0], 1e-9) && near(a[1], b[1], 1e-9),
                (a, b) => a.is_none() && b.is_none(),
            };
            if !near(got.duration, num(&want["duration"]), 1e-9)
                || !near(got.speed, num(&want["speed"]), 1e-9)
                || !breath_ok
            {
                fail(format!(
                    "{clip_name}: duration {} speed {} breath {:?}, want {want}",
                    got.duration, got.speed, got.breath
                ));
            }
        }
        let bone_names: Vec<&str> = mesh.bones.iter().map(|b| b.name.as_str()).collect();
        for pose in case["poses"].as_array().unwrap() {
            let clip_name = pose["clip"].as_str().unwrap();
            // The old client's wisp died to nothing. Ours leaves an ember to loot.
            if (name, clip_name) == ("wisp", "Death") {
                continue;
            }
            let t = num(&pose["t"]);
            let made = clip(&look, &bodies, &rig, clip_name).unwrap();
            let got = rig.pose(Some(&made), t);
            // Each matrix but its last row, which is always 0, 0, 0, 1.
            let entries = |m: &[f32; 16]| -> Vec<f64> {
                m.iter()
                    .enumerate()
                    .filter(|(k, _)| k % 4 != 3)
                    .map(|(_, &v)| f64::from(v))
                    .collect()
            };
            if let Some(matrices) = pose["matrices"].as_array() {
                for (b, (matrix, want)) in got.iter().zip(matrices).enumerate() {
                    let want: Vec<f64> = want.as_array().unwrap().iter().map(num).collect();
                    if entries(matrix)
                        .iter()
                        .zip(&want)
                        .any(|(g, w)| (g - w).abs() > 2e-4)
                    {
                        fail(format!(
                            "{clip_name} at {t}: bone {}: {:?}, want {want:?}",
                            bone_names[b],
                            entries(matrix)
                        ));
                        break;
                    }
                }
            }
            if let Some(sums) = pose["sums"].as_array() {
                for (b, (matrix, want)) in got.iter().zip(sums).enumerate() {
                    let total: f64 = entries(matrix)
                        .iter()
                        .enumerate()
                        .map(|(k, v)| (k + 1) as f64 * v)
                        .sum();
                    if (total - num(want)).abs() > 2e-3 {
                        fail(format!(
                            "{clip_name} at {t}: bone {}: sum {total}, want {want}",
                            bone_names[b]
                        ));
                        break;
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no cases on {skeletons:?}");
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Holds every rebuilt body on `skeletons` to what a body must be, in each of its colorations:
/// it builds, its corners are where they can be drawn and skinned to bones it has, every face is
/// painted from an area its coloration names, nothing of it is under the ground, and every
/// role's clip poses it.
pub(crate) fn check_rebuilt(skeletons: &[&str]) {
    let bodies = with_variants(creature_bodies());
    let mut failures = Vec::new();
    let mut checked = 0;
    for (name, body) in bodies.iter() {
        if !skeletons.contains(&body.skeleton.as_str()) || !super::rebuilt(name, &bodies) {
            continue;
        }
        let colorations: Vec<&str> = body
            .colorations
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        for coloration in colorations {
            checked += 1;
            let look = Look::from_value(&serde_json::json!({"body": name, "coloration": coloration}));
            let mut fail = |what: String| failures.push(format!("{name} {coloration}: {what}"));
            let Some(mesh) = mesh(&look, &bodies) else {
                fail("no mesh".into());
                continue;
            };
            let n = mesh.positions.len() / 3;
            if n == 0 || n % 3 != 0 || mesh.positions.iter().any(|v| !v.is_finite()) {
                fail(format!("{n} corners, or some not finite"));
                continue;
            }
            for c in 0..n {
                let weight: f32 = mesh.skin_weight[c * 4..c * 4 + 4].iter().sum();
                let bones_ok = mesh.skin_index[c * 4..c * 4 + 4]
                    .iter()
                    .all(|&b| (b as usize) < mesh.bones.len());
                if (weight - 1.0).abs() > 1e-3 || !bones_ok {
                    fail(format!(
                        "corner {c} skinned {:?} {:?}",
                        &mesh.skin_index[c * 4..c * 4 + 4],
                        &mesh.skin_weight[c * 4..c * 4 + 4]
                    ));
                    break;
                }
            }
            // The painter's grey is what an area no coloration names comes out as.
            if let Some(c) = mesh
                .colors
                .chunks(3)
                .position(|c| c.iter().all(|v| (v - 0.5).abs() < 1e-6))
            {
                fail(format!(
                    "corner {c} is the grey of an area its coloration doesn't name"
                ));
            }
            // A belly may sink a little into the ground, but no more than a twentieth of its
            // longest side: a snake or a crocodile lies low, so its height is no measure.
            let mut sides = [[f32::MAX, f32::MIN]; 3];
            for p in mesh.positions.chunks(3) {
                for k in 0..3 {
                    sides[k] = [sides[k][0].min(p[k]), sides[k][1].max(p[k])];
                }
            }
            let longest = sides.map(|[a, b]| b - a).into_iter().fold(0.0, f32::max);
            if sides[1][0] < -0.05 * longest {
                fail(format!(
                    "{:.2} of its length under the ground",
                    -sides[1][0] / longest
                ));
            }
            let rig = rig_of(&mesh);
            for (role, clip_name) in roles(&look, &bodies) {
                let Some(clip_name) = clip_name else { continue };
                let Some(c) = clip(&look, &bodies, &rig, clip_name) else {
                    fail(format!("no {clip_name} for {role}"));
                    continue;
                };
                for t in [0.0, 0.5 * c.duration, c.duration - 1e-3] {
                    if rig.pose(Some(&c), t).iter().flatten().any(|v| !v.is_finite()) {
                        fail(format!("{clip_name} at {t} isn't finite"));
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no rebuilt bodies on {skeletons:?}");
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_creature_leaves_a_body_when_it_dies() {
    let bodies = creature_bodies();
    let frames = fixture("character-frames.json");
    let mut small = Vec::new();
    for case in frames["cases"].as_array().unwrap() {
        let look = Look::from_value(&case["look"]);
        let mesh = mesh(&look, &bodies).unwrap();
        let rig = rig_of(&mesh);
        let death = roles(&look, &bodies)
            .into_iter()
            .find_map(|(role, clip)| clip.filter(|_| role == "death"));
        let death = clip(&look, &bodies, &rig, death.unwrap()).unwrap();
        // As it ends, where a clip looped would start over.
        let bones = rig.pose(Some(&death), death.duration - 1e-3);
        // Its longest side, standing as it's made and lying dead.
        let (mut stood, mut dead) = ([[f32::MAX, f32::MIN]; 3], [[f32::MAX, f32::MIN]; 3]);
        for (c, at) in mesh.positions.chunks(3).enumerate() {
            for k in 0..3 {
                let moved: f32 = (c * 4..c * 4 + 4)
                    .map(|w| {
                        let m = &bones[mesh.skin_index[w] as usize];
                        mesh.skin_weight[w] * (m[k] * at[0] + m[4 + k] * at[1] + m[8 + k] * at[2] + m[12 + k])
                    })
                    .sum();
                for (side, v) in [(&mut stood[k], at[k]), (&mut dead[k], moved)] {
                    *side = [side[0].min(v), side[1].max(v)];
                }
            }
        }
        let longest = |sides: [[f32; 2]; 3]| sides.map(|[a, b]| b - a).into_iter().fold(0.0, f32::max);
        let left = longest(dead) / longest(stood);
        if left < 0.4 {
            small.push(format!("{} {left:.2}", case["name"]));
        }
    }
    assert!(small.is_empty(), "hardly anything's left of {small:?}");
}

/// How far each of `bones` turns over clip `name` of `body`, at its most.
pub(crate) fn turning(body: &str, name: &str, bones: &[String]) -> Vec<f64> {
    let bodies = with_variants(creature_bodies());
    let look = Look {
        body: body.into(),
        height: 6.0,
        ..Look::default()
    };
    let clips = super::posed(&look, &bodies);
    let clip = clips
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no {name} for {body}"));
    let poses: Vec<_> = (0..=40)
        .map(|i| (clip.pose)(clip.duration * f64::from(i) / 40.0))
        .collect();
    bones
        .iter()
        .map(|b| {
            let turns: Vec<_> = poses.iter().map(|q| q.get(b).unwrap_or([0.0; 3])).collect();
            (0..3)
                .map(|k| {
                    let (lo, hi) = turns
                        .iter()
                        .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v[k]), hi.max(v[k])));
                    hi - lo
                })
                .fold(0.0, f64::max)
        })
        .collect()
}

#[test]
fn a_hydras_other_necks_move_out_of_step_with_the_first() {
    for clip in ["Idle_Loop", "Walk_Loop", "Bite", "Roar"] {
        let necks: Vec<String> = (2..=5)
            .flat_map(|n| {
                [
                    format!("neck{n}_01"),
                    format!("neck{n}_02"),
                    format!("neck{n}_03"),
                ]
            })
            .collect();
        for (bone, moved) in necks.iter().zip(turning("dragon-hydra", clip, &necks)) {
            assert!(moved > 0.05, "{bone} turns only {moved:.3} in {clip}");
        }
    }
    let bodies = with_variants(creature_bodies());
    let look = Look {
        body: "dragon-hydra".into(),
        height: 6.0,
        ..Look::default()
    };
    let clips = super::posed(&look, &bodies);
    let idle = clips.iter().find(|c| c.name == "Idle_Loop").unwrap();
    // Each neck sways its own way, and comes round where the loop does.
    let (start, end) = ((idle.pose)(0.0), (idle.pose)(idle.duration));
    let at = |q: &super::Pose, b: &str| q.get(b).unwrap();
    assert!((at(&start, "neck2_01")[1] - at(&start, "neck3_01")[1]).abs() > 0.02);
    for n in 2..=5 {
        let b = format!("neck{n}_02");
        let (a, z) = (at(&start, &b), at(&end, &b));
        assert!(
            (0..3).all(|k| (a[k] - z[k]).abs() < 1e-6),
            "{b}: {a:?} then {z:?}"
        );
    }
}

#[test]
fn a_chimeras_other_heads_wings_and_tail_move() {
    let mut parts: Vec<String> = [
        "neck2_01",
        "neck3_01",
        "neck3_02",
        "neck3_03",
        "wing_01_l",
        "wing_02_r",
    ]
    .map(String::from)
    .to_vec();
    parts.extend((1..=5).map(|i| format!("sting_0{i}")));
    for clip in ["Idle_Loop", "Swipe", "Roar"] {
        for (bone, moved) in parts.iter().zip(turning("chimera", clip, &parts)) {
            let least = if clip == "Idle_Loop" && bone.starts_with("wing") {
                0.02
            } else {
                0.05
            };
            assert!(moved > least, "{bone} turns only {moved:.3} in {clip}");
        }
    }
    // Its wings spread to fight, from folded.
    let spread = turning("chimera", "Swipe", &["wing_02_l".to_string()])[0];
    assert!(spread > 1.5, "its wings open only {spread:.2}");
    let stings = turning("chimera", "Swipe", &["sting_01".to_string()])[0];
    assert!(stings > 0.6, "its tail strikes only {stings:.2}");
}

#[test]
fn a_slime_glides_on_the_ground_its_front_reaching_and_its_back_following() {
    let bodies = with_variants(creature_bodies());
    for body in ["slime", "jelly", "ooze"] {
        let look = Look {
            body: body.into(),
            height: 2.0,
            ..Look::default()
        };
        let mesh = mesh(&look, &bodies).unwrap();
        let names: Vec<&str> = mesh.bones.iter().map(|b| b.name.as_str()).collect();
        // Its foot is carried by its two halves, front and back.
        for half in ["front", "back"] {
            let i = names.iter().position(|n| *n == half).unwrap() as u16;
            assert!(mesh.skin_index.contains(&i), "nothing of {body} is on {half}");
        }
        let clips = super::posed(&look, &bodies);
        for name in ["Walk_Loop", "Run_Fwd_Loop"] {
            let clip = clips.iter().find(|c| c.name == name).unwrap();
            let (mut reach, mut draw) = ((0.0f64, 0), (0.0f64, 0));
            for i in 0..40 {
                let q = (clip.pose)(clip.duration * f64::from(i) / 40.0);
                assert!(
                    q.pelvis.unwrap_or([0.0; 3])[1].abs() < 1e-9,
                    "{body} leaves the ground in {name}"
                );
                let z = |b: &str| q.stretch_of(b).map_or(1.0, |s| s[2]);
                if z("front") > reach.0 {
                    reach = (z("front"), i);
                }
                if 1.0 - z("back") > draw.0 {
                    draw = (1.0 - z("back"), i);
                }
            }
            assert!(
                reach.0 > 1.3 && draw.0 > 0.2,
                "{body} {name}: reach {reach:?}, draw {draw:?}"
            );
            // The back draws in most a beat after the front reaches out most.
            let lag = (draw.1 + 40 - reach.1) % 40;
            assert!(
                (4..=16).contains(&lag),
                "{body} {name}: the back follows {lag}/40 behind"
            );
        }
    }
}
