//! Creatures as model source files, in the format `source` describes: each built as the game
//! builds it, by its skeleton's frame, or a person's builder for one on a person's skeleton.

use serde_json::{Map, Value, json};

use super::beast_export::export;
use super::bodies::Bodies;
use super::clips::Baked;
use super::gltf::Model;
use super::paint::FramePainting;
use super::source::{Coloration, LICENSE, METERS, colorations, gltf, grow, presets_in_files};

/// A body's source files: its `.glb` and the `.json` beside it.
pub struct Source {
    pub glb: Vec<u8>,
    pub meta: Value,
}

/// How many times bigger body `body` stands in the game than `model` of it: its own size against
/// the size its frame is drawn at. Creatures smaller than a person are drawn bigger still in the
/// game, so they read from afar; that's left out.
pub fn true_size(body: &str, bodies: &Bodies, model: &Model) -> f64 {
    let own = bodies.get(body).and_then(|b| b.scale).unwrap_or(1.0);
    match model.extras["scale"].as_f64().filter(|s| *s > 0.0) {
        Some(drawn) => own / drawn,
        None => 1.0,
    }
}

/// Body `body`'s source files, built as the game builds it, at its true size.
pub fn source(body: &str, bodies: &Bodies) -> Source {
    let mut model = export(body, bodies, &[], None);
    let k = true_size(body, bodies, &model);
    grow(&mut model, k);
    let extras = &model.extras;
    let frame: Option<FramePainting> = extras["painter"].as_object().map(|p| {
        (
            serde_json::from_value(p["groups"].clone()).unwrap_or_default(),
            p["unit"].as_f64().unwrap_or(1.0),
        )
    });
    let colorations = colorations(body, bodies, frame.as_ref());
    Source {
        glb: gltf(&model, body, &colorations),
        meta: meta(body, bodies, &model, &colorations),
    }
}

/// The `.json` beside a body's `.glb`.
fn meta(body: &str, bodies: &Bodies, model: &Model, colorations: &[Coloration]) -> Value {
    let e = &model.extras;
    let family = bodies.get(body).map_or("", |b| b.skeleton.as_str());
    let in_meters = |v: &Value| -> Value {
        let moves: Map<String, Value> = v
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, list)| {
                let list: Vec<[f64; 3]> = serde_json::from_value(list.clone()).unwrap_or_default();
                let list: Vec<[f64; 3]> = list.iter().map(|m| m.map(|v| v * f64::from(METERS))).collect();
                (k.clone(), json!(list))
            })
            .collect();
        Value::Object(moves)
    };
    json!({
        "name": body,
        "family": family,
        "file": format!("{body}.glb"),
        "license": LICENSE,
        "credits": [{"what": "shape, paint and clips", "by": "WanderDelve's creature builder"}],
        "height": e["height"].as_f64().map(|h| h * f64::from(METERS)),
        "colorations": colorations.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "roles": e["roles"],
        "presets": presets_in_files(&e["presets"]),
        "game": {
            "sliders": e["sliders"],
            "scale": e["scale"],
            "scaleMoves": e["scaleMoves"],
            "glow": e["glow"],
            "shaderMarks": e["shaderMarks"],
            "painter": e["painter"],
            "options": e["options"],
            "joints": in_meters(&e["joints"]),
            "clips": e["clips"],
        },
    })
}

/// Writes every creature's source files into folder `out`, and the manifest listing them, giving
/// back how many there are. People are left out: they aren't monsters. Creatures on a person's
/// skeleton carry the person clips `baked` holds.
pub fn write_all(bodies: &Bodies, baked: Option<&Baked>, out: &std::path::Path) -> anyhow::Result<usize> {
    let names: Vec<&str> = bodies.iter().map(|(n, _)| n).collect();
    write(bodies, baked, &names, out)
}

/// The source files of `body`, a creature on a person's skeleton: built as the game builds it, in
/// its first coloration, at its body's own size, with no sliders or options, carrying the person
/// clips `baked` holds. The game builds these itself rather than reading the model.
pub fn humanoid_source(body: &str, bodies: &Bodies, baked: Option<&Baked>) -> Source {
    // The same look every time: the body's ranges at their middles, its lists' first choices.
    let mut random = || 0.5;
    let look = super::recipe::resolve_recipe(&json!({"body": body}), bodies, &mut random);
    let look = super::toon::colored(&look, bodies);
    let mesh = super::toon::person_mesh(&look);
    let model = super::export::export_built(body, &look, mesh, baked);
    let mut colorations = colorations(body, bodies, None);
    colorations.truncate(1);
    Source {
        glb: gltf(&model, body, &colorations),
        meta: meta(body, bodies, &model, &colorations),
    }
}

/// Whether body `name` is a person's, not a monster's.
fn is_person(name: &str, body: &super::bodies::BodyDef) -> bool {
    body.skeleton == "humanoid" && (name == "humanoid" || name.starts_with("person"))
}

/// Writes the source files of creatures `names` into folder `out`, and the manifest listing them,
/// giving back how many there are. People are left out.
pub fn write(
    bodies: &Bodies,
    baked: Option<&Baked>,
    names: &[&str],
    out: &std::path::Path,
) -> anyhow::Result<usize> {
    use anyhow::Context;
    let mut listed = Vec::new();
    for &name in names {
        // People's bodies are the `people` folder's, not monsters.
        let Some(body) = bodies.get(name).filter(|b| !is_person(name, b)) else {
            continue;
        };
        let folder = out.join("models").join(&body.skeleton);
        std::fs::create_dir_all(&folder)?;
        let s = if body.skeleton == "humanoid" {
            humanoid_source(name, bodies, baked)
        } else {
            source(name, bodies)
        };
        let path = folder.join(format!("{name}.glb"));
        std::fs::write(&path, &s.glb).with_context(|| format!("writing {}", path.display()))?;
        std::fs::write(
            folder.join(format!("{name}.json")),
            serde_json::to_string_pretty(&s.meta)? + "\n",
        )?;
        listed.push(json!({
            "name": name,
            "family": body.skeleton,
            "model": format!("models/{}/{name}.glb", body.skeleton),
            "meta": format!("models/{}/{name}.json", body.skeleton),
            "colorations": s.meta["colorations"],
        }));
    }
    let manifest = json!({"license": LICENSE, "units": "meters", "models": listed});
    std::fs::write(
        out.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    Ok(listed.len())
}
