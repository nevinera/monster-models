use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::beast_export::export;
use super::body::body_mesh;
use super::export::{Choice, choices};
use super::gltf::{Model, read, write};
use super::look::Look;
use crate::testing::sample_bodies;

/// The parts a reader puts together for `picked` options and `sliders`, by the plain part each
/// stands for: positions only.
fn assemble(m: &Model, picked: &[(&str, &str)], sliders: &[(&str, f64)]) -> BTreeMap<String, Vec<f32>> {
    let mut on: BTreeMap<String, usize> = m
        .parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.shown)
        .map(|(i, p)| (p.name.clone(), i))
        .collect();
    let options = m.extras["options"].as_array().unwrap();
    for (key, value) in picked {
        let Some(o) = options.iter().find(|o| o["key"] == *key && o["value"] == *value) else {
            continue;
        };
        for h in o["hides"].as_array().unwrap() {
            on.remove(h.as_str().unwrap());
        }
        for name in o["parts"].as_array().unwrap() {
            let name = name.as_str().unwrap();
            let i = m.parts.iter().position(|p| p.name == name).unwrap();
            on.insert(name.split('|').next().unwrap().to_string(), i);
        }
    }
    let weight = |target: &str| {
        let (slider, end) = target.rsplit_once('_').unwrap();
        let v = sliders
            .iter()
            .find(|(s, _)| *s == slider)
            .map_or(0.5, |(_, v)| *v);
        match end {
            "lo" => ((0.5 - v) / 0.5).max(0.0),
            _ => ((v - 0.5) / 0.5).max(0.0),
        }
    };
    on.into_iter()
        .map(|(name, i)| {
            let p = &m.parts[i];
            let mut at = p.positions.clone();
            for (t, target) in m.targets.iter().enumerate() {
                let w = weight(target) as f32;
                if w != 0.0 {
                    for (a, d) in at.iter_mut().zip(&p.targets[t]) {
                        *a += w * d;
                    }
                }
            }
            (name, at)
        })
        .collect()
}

fn built(raw: &Value) -> BTreeMap<String, Vec<f32>> {
    let mut look = Look::from_value(raw);
    look.steady = true;
    let m = body_mesh(&look, &sample_bodies());
    let mut out: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    for c in 0..m.parts.len() {
        out.entry(m.part_names[m.parts[c] as usize].clone())
            .or_default()
            .extend_from_slice(&m.positions[c * 3..c * 3 + 3]);
    }
    out
}

#[test]
fn an_exported_body_put_back_together_is_the_body_built() {
    let picked = [
        ("hair", "long"),
        ("ears", "pointed"),
        ("armor:chest", "plate"),
        ("face", "scar"),
    ];
    let some: Vec<Choice> = choices()
        .into_iter()
        .filter(|c| picked.contains(&(c.key.as_str(), c.value.as_str())) || c.key == "tail")
        .collect();
    let model = export("humanoid", &sample_bodies(), &some, None);
    let back = read(&write(&model)).unwrap();
    assert_eq!(back.parts.len(), model.parts.len());
    let sliders = [("build", 0.2), ("legs", 0.9), ("jaw", 0.0)];
    let got = assemble(&back, &picked, &sliders);
    let want = built(
        &json!({"body": "humanoid", "hair": "long", "ears": "pointed", "face": ["scar"],
        "armor": {"chest": {"type": "plate", "colors": ["#808080", "#404040"]}},
        "build": 0.2, "legs": 0.9, "jaw": 0.0}),
    );
    assert_eq!(got.keys().collect::<Vec<_>>(), want.keys().collect::<Vec<_>>());
    for (name, at) in &want {
        let worst = at
            .iter()
            .zip(&got[name])
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(worst < 0.05, "{name} is off by {worst} ft");
    }
    // Every option the export knows of is in it, with what it puts on and takes off.
    let options = back.extras["options"].as_array().unwrap();
    let tails = options.iter().filter(|o| o["key"] == "tail").count();
    assert_eq!(tails, super::look::TAIL.len() - 1);
    let long = options.iter().find(|o| o["value"] == "long").unwrap();
    // Long hair paints the back of the head besides growing hair.
    assert_eq!(long["parts"], json!(["hair|hair=long", "head|hair=long"]));
    assert_eq!(long["hides"], json!(["head"]));
    let pointed = options.iter().find(|o| o["value"] == "pointed").unwrap();
    assert_eq!(pointed["hides"], json!(["ears"]));
}

#[test]
fn an_exported_bodys_clips_pose_it_as_its_rig_does() {
    use glam::{DMat4, DQuat, DVec3};
    let baked = super::clips::Baked::parse(r#"{"fps": 30, "bones": [], "clips": {}}"#).unwrap();
    let bodies = sample_bodies();
    let model = read(&write(&export("humanoid", &bodies, &[], Some(&baked)))).unwrap();
    assert_eq!(model.clips.len(), super::posed::POSED.len());
    let mut look = Look::from_value(&json!({"body": "humanoid", "hair": "bald"}));
    look.steady = true;
    let mesh = body_mesh(&look, &bodies);
    let rig = super::clips::Rig::new(&mesh.bones, &look);
    let run = rig.clip(&baked, "Run_Fwd_Loop").unwrap();
    let sampled = model.clips.iter().find(|c| c.name == "Run_Fwd_Loop").unwrap();
    assert!(model.extras["clips"]["Run_Fwd_Loop"]["speed"].as_f64().unwrap() > 0.0);
    let at = |i: usize| DVec3::from(model.bones[i].at);
    let parent = |i: usize| {
        let p = model.bones[i].parent.as_deref()?;
        model.bones.iter().position(|b| b.name == p)
    };
    for k in [0, 7, 15] {
        let t = f64::from(sampled.times[k]);
        let want = rig.pose(Some(&run), t);
        let mut world: Vec<DMat4> = Vec::new();
        for i in 0..model.bones.len() {
            let rest = parent(i).map_or(at(i), |p| at(i) - at(p));
            let tr = sampled.translations[i]
                .get(k)
                .map_or(rest, |v| DVec3::from(v.map(f64::from)));
            let ro = sampled.rotations[i]
                .get(k)
                .map_or(DQuat::IDENTITY, |q| DQuat::from_array(q.map(f64::from)));
            let sc = sampled.scales[i]
                .get(k)
                .map_or(DVec3::ONE, |v| DVec3::from(v.map(f64::from)));
            let local = DMat4::from_scale_rotation_translation(sc, ro, tr);
            world.push(parent(i).map_or(local, |p| world[p] * local));
        }
        for (i, w) in want.iter().enumerate() {
            let got = world[i] * DMat4::from_translation(-at(i));
            let worst = got
                .to_cols_array()
                .iter()
                .zip(w)
                .map(|(a, b)| (a - f64::from(*b)).abs())
                .fold(0.0, f64::max);
            assert!(
                worst < 1e-3,
                "{} at frame {k} is off by {worst}",
                model.bones[i].name
            );
        }
    }
}

#[test]
fn every_model_is_written_into_its_folder() {
    let mut bodies = super::bodies::Bodies::new();
    bodies.insert("goblin", sample_bodies().get("goblin").unwrap().clone());
    let creatures = super::frames::tests::creature_bodies();
    bodies.insert("wolf", creatures.get("wolf").unwrap().clone());
    let root = tempfile::tempdir().unwrap();
    let package = root.path().join("stock-models");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("package.json"),
        r#"{"slug": "stock-models", "kind": "assets", "name": "Stock models", "version": "0.1", "format": 3, "dependencies": []}"#,
    )
    .unwrap();
    let assets = package.join("assets");
    let written = super::beast_export::write_all(&bodies, None, &[], &assets).unwrap();
    let name = |p: &std::path::PathBuf| p.strip_prefix(&assets).unwrap().display().to_string();
    let names: Vec<String> = written.iter().map(name).collect();
    // The goblin is a look of the person; the wolf is a creature of its own.
    assert_eq!(names[..2], ["models/humanoid.glb", "models/wolf.glb"]);
    assert!(names.contains(&"weapons/sword-savage.glb".to_string()));
    assert!(names.contains(&"weapons/shield-fine.glb".to_string()));
    // Each beside the asset file naming it, as a package's assets are.
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(assets.join("weapons/shield-fine.json")).unwrap())
            .unwrap();
    assert_eq!(meta, json!({"name": "fine shield", "file": "shield-fine.glb"}));
    assert_eq!(names.len(), 2 + 17 * 3);
    let wolf = read(&std::fs::read(&written[1]).unwrap()).unwrap();
    assert_eq!(wolf.extras["body"], "wolf");
    assert!(wolf.clips.len() > 3);
}

#[test]
fn a_models_paints_carry_the_marks_a_body_draws_and_the_area_it_goes_plain_in() {
    let bodies = crate::testing::creature_bodies();
    let paints = |body: &str| {
        export(body, &bodies, &[], None).extras["paints"]
            .as_array()
            .unwrap()
            .clone()
    };
    let barred = paints("barracuda")
        .into_iter()
        .find(|p| p["marks"].is_array())
        .expect("its bars");
    assert_eq!(barred["area"], "back");
    assert_eq!(barred["marks"][0]["area"], "back");
    assert!(
        paints("snake").iter().any(|p| p["plain"] == "scales"),
        "markings that go plain"
    );
    assert!(
        paints("wolf")
            .iter()
            .all(|p| p["marks"].is_null() && p["plain"].is_null())
    );
}

#[test]
fn a_beasts_model_names_its_roles_and_its_clips_pose_it_as_its_frame_does() {
    let bodies = crate::testing::creature_bodies();
    for name in ["wolf", "owl", "snake", "bat"] {
        let model = export(name, &bodies, &[], None);
        let look = super::look::Look::from_value(&json!({"body": name}));
        let roles = super::clips::model_roles(&model).unwrap();
        let want: Vec<(String, String)> = super::frames::roles(&look, &bodies)
            .into_iter()
            .filter_map(|(r, c)| Some((r.to_string(), c?.to_string())))
            .collect();
        assert_eq!(roles, want, "{name}");
        let body = super::assemble::put_together(&model, &look, &bodies);
        let rig = super::frames::rig_of(&body);
        for (_, clip) in &roles {
            let from_model = rig.model_clip(&model, clip).unwrap();
            let built = super::frames::clip(&look, &bodies, &rig, clip).unwrap();
            assert!(
                (from_model.duration - built.duration).abs() < 0.05,
                "{name} {clip}"
            );
            assert_eq!(from_model.speed, built.speed, "{name} {clip}");
            // At each of the model's frames, a 30th of a second apart: between them, a fast flap
            // sampled twice differs a little.
            for &t in &from_model.times {
                let t = f64::from(t).min(built.duration - 1e-6);
                let (a, b) = (rig.pose(Some(&from_model), t), rig.pose(Some(&built), t));
                let worst = a
                    .iter()
                    .zip(&b)
                    .flat_map(|(x, y)| x.iter().zip(y).map(|(p, q)| (p - q).abs()))
                    .fold(0.0f32, f32::max);
                assert!(worst < 1e-3, "{name} {clip} at {t}: {worst}");
            }
        }
    }
}

#[test]
fn a_beasts_model_says_how_tall_it_stands_on_its_own_as_its_frame_does() {
    let bodies = crate::testing::creature_bodies();
    for name in ["wolf", "owl", "snake", "bat", "slime"] {
        let model = export(name, &bodies, &[], None);
        for raw in [
            json!({"body": name}),
            json!({"body": name, "build": 0.9, "limbs": 0.2}),
        ] {
            let look = super::look::Look::from_value(&raw);
            let from_model = super::assemble::native_height(&model, &look).unwrap();
            let built = super::frames::native_height(&look, &bodies).unwrap();
            assert!(
                (from_model - built).abs() < 1e-3 * built,
                "{name} {raw}: {from_model} {built}"
            );
        }
    }
}

#[test]
fn a_model_carries_its_bodys_look_as_a_preset_and_its_source_file_does_in_meters() {
    let bodies = crate::testing::creature_bodies();
    let wolf = bodies.get("wolf").unwrap();
    let model = export("wolf", &bodies, &[], None);
    let preset = super::bodies::preset(&model, "wolf").unwrap();
    assert_eq!(preset["look"], json!(wolf.look));
    assert_eq!(preset["colorations"], json!(wolf.colorations));
    // A body with no look of its own is its preset's; one with a setting of its own keeps it.
    let bare = super::bodies::BodyDef {
        skeleton: "canine".into(),
        ..Default::default()
    };
    assert_eq!(bare.over(preset).look, wolf.look);
    assert_eq!(bare.over(preset).colorations, wolf.colorations);
    let mut tweaked = bare.clone();
    tweaked.look.insert("build".into(), json!(0.9));
    assert_eq!(tweaked.over(preset).look["build"], json!(0.9));
    // Through its source files and back, as it was.
    let s = super::creature_source::source("wolf", &bodies);
    let made = super::import::import(&s.glb, &s.meta).unwrap();
    assert_eq!(made.extras["presets"], model.extras["presets"]);
    let tall = json!({"x": {"look": {"height": [5.0, 6.0], "bodyType": "female"}}});
    let filed = super::source::presets_in_files(&tall);
    assert_eq!(filed["x"]["look"]["height"], json!([1.524, 1.8288]));
    assert_eq!(filed["x"]["look"]["bodyType"], "curved");
    assert_eq!(super::source::presets_from_files(&filed), tall);
}
