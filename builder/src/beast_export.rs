//! A creature body written out as a glTF model, as `export` writes any body: built by its
//! skeleton's frame (`frames`), with the clips its frame poses and the clip it plays for each
//! role, or a person's for a body on a person's skeleton.

use serde_json::{Map, Value, json};

use super::bodies::Bodies;
use super::body::{BodyMesh, body_mesh};
use super::clips::{Baked, Clip, Rig};
use super::export::{Choice, How, SLIDERS, export_with};
use super::frames;
use super::gltf::Model;
use super::look::{self, Look};

/// The mesh of a raw look, built steady.
fn build(raw: &Value, bodies: &Bodies) -> BodyMesh {
    let mut look = Look::from_value(raw);
    look.steady = true;
    match frames::frame_of_look(&look, bodies) {
        Some(_) => frames::mesh(&look, bodies).expect("a frame builds"),
        None => body_mesh(&look, bodies),
    }
}

/// The clips of a raw look's mesh: a creature frame's own, or every baked and hand-posed clip
/// made for a person's rig.
fn clips_of(raw: &Value, mesh: &BodyMesh, bodies: &Bodies, baked: Option<&Baked>) -> (Rig, Vec<Clip>) {
    let look = Look::from_value(raw);
    if frames::frame_of_look(&look, bodies).is_some() {
        let rig = frames::rig_of(mesh);
        let clips = frames::clip_names(&look, bodies)
            .iter()
            .filter_map(|n| frames::clip(&look, bodies, &rig, n))
            .collect();
        return (rig, clips);
    }
    let rig = Rig::new(&mesh.bones, &look);
    let mut names: Vec<String> = super::posed::POSED.iter().map(|n| n.to_string()).collect();
    names.extend(baked.into_iter().flat_map(|b| b.clips.keys().cloned()));
    names.sort();
    names.dedup();
    let clips = match baked {
        Some(b) => names.iter().filter_map(|n| rig.clip(b, n)).collect(),
        None => Vec::new(),
    };
    (rig, clips)
}

/// Body `body` as a model, with variants for `choices` and the clips `baked` holds or its frame
/// poses.
pub fn export(body: &str, bodies: &Bodies, choices: &[Choice], baked: Option<&Baked>) -> Model {
    let plain_raw = json!({"body": body, "hair": "bald"});
    let made = |raw: &Value, _: bool| build(raw, bodies);
    let clips = |mesh: &BodyMesh| clips_of(&plain_raw, mesh, bodies, baked);
    let mut model = export_with(
        body,
        &plain_raw,
        &made,
        choices,
        &clips,
        How {
            sliders: &SLIDERS,
            shader_marks: frames::rebuilt(body, bodies),
            by_paint: false,
            dressed_dead: false,
            covering: None,
            cuts: None,
            carries: None,
            together: &[],
        },
    );
    // Its look is a preset of its model's.
    if let Some(p) = super::source::preset(body, bodies) {
        model.extras["presets"] = json!({body: p});
    }
    // A creature on a frame names the clip it plays for each role.
    let look = Look::from_value(&plain_raw);
    if frames::frame_of_look(&look, bodies).is_some() {
        let roles: Map<String, Value> = frames::roles(&look, bodies)
            .into_iter()
            .filter_map(|(role, clip)| Some((role.to_string(), json!(clip?))))
            .collect();
        model.extras["roles"] = Value::Object(roles);
    }
    model
}

/// Writes every model into folder `out`, a package's `assets` folder, giving back the model
/// files written. Each is a `.glb` with a `.json` beside it naming it, as package assets are:
/// - `models/humanoid`, the person every body on the humanoid skeleton is a look of, with
///   variants for `choices`;
/// - `models/<body>` for each other body, a creature on a frame of its own;
/// - `weapons/<kind>-<style>` for each weapon and off-hand item in each style.
pub fn write_all(
    bodies: &Bodies,
    baked: Option<&Baked>,
    choices: &[Choice],
    out: &std::path::Path,
) -> anyhow::Result<Vec<std::path::PathBuf>> {
    use anyhow::Context;
    for kind in ["models", "weapons"] {
        std::fs::create_dir_all(out.join(kind))?;
    }
    let mut written = Vec::new();
    let mut put = |kind: &str, id: &str, name: &str, model: &Model| -> anyhow::Result<()> {
        let path = out.join(kind).join(format!("{id}.glb"));
        std::fs::write(&path, super::gltf::write(model))
            .with_context(|| format!("writing {}", path.display()))?;
        let meta = serde_json::to_string_pretty(&json!({"name": name, "file": format!("{id}.glb")}))?;
        std::fs::write(out.join(kind).join(format!("{id}.json")), meta + "\n")?;
        written.push(path);
        Ok(())
    };
    put(
        "models",
        "humanoid",
        "Person",
        &export("humanoid", bodies, choices, baked),
    )?;
    for (name, body) in bodies.iter() {
        if body.skeleton != "humanoid" {
            put("models", name, name, &export(name, bodies, &[], baked))?;
        }
    }
    let mut kinds: Vec<&str> = look::WEAPONS.iter().chain(&look::OFFHANDS).copied().collect();
    kinds.sort();
    kinds.dedup();
    for kind in kinds {
        for style in look::WEAPON_STYLES {
            if let Some(model) = super::export::export_weapon(kind, style) {
                let id = format!("{kind}-{style}");
                put("weapons", &id, &format!("{style} {kind}"), &model)?;
            }
        }
    }
    Ok(written)
}
