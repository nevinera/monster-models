use serde_json::Value;

use super::beast_export::export;
use super::creature_source::{source, true_size, write};
use super::mesh::CREASE_DEGREES;
use super::source::{METERS, grow};
use crate::testing::creature_bodies;

/// A source file read back: the glTF crate's document, its JSON as written (the crate leaves out
/// extensions it doesn't know), and its binary chunk.
fn opened(glb: &[u8]) -> (gltf::Document, Value, Vec<u8>) {
    let file = gltf::Gltf::from_slice(glb).expect("a glTF file the glTF crate reads");
    let length = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let json = serde_json::from_slice(&glb[20..20 + length]).unwrap();
    let blob = file.blob.clone().unwrap();
    (file.document, json, blob)
}

/// An sRGB channel from linear light.
fn srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

#[test]
fn a_creatures_source_is_in_meters_with_the_games_normals_and_whole_weights() {
    let bodies = creature_bodies();
    let s = source("wolf", &bodies);
    let mut model = export("wolf", &bodies, &[], None);
    let k = true_size("wolf", &bodies, &model);
    grow(&mut model, k);
    let (doc, json, blob) = opened(&s.glb);
    let data = |b: gltf::Buffer| (b.index() == 0).then_some(blob.as_slice());
    let tallest = |ys: &mut dyn Iterator<Item = f32>| ys.fold(f32::MIN, f32::max);
    let feet = tallest(
        &mut model
            .parts
            .iter()
            .flat_map(|p| p.positions.chunks(3).map(|c| c[1])),
    );
    let mut meters = f32::MIN;
    let mut corners = 0;
    let mut smoothed = 0;
    for mesh in doc.meshes() {
        // The game's normals: each within the crease of its own face, smoothed where faces meet
        // gently.
        for prim in mesh.primitives() {
            let r = prim.reader(data);
            let at: Vec<[f32; 3]> = r.read_positions().unwrap().collect();
            let normals: Vec<[f32; 3]> = r.read_normals().unwrap().collect();
            // Faces share corners: each is three the indices pick.
            let picked: Vec<usize> = r.read_indices().unwrap().into_u32().map(|i| i as usize).collect();
            for (c, &i) in picked.iter().enumerate() {
                let n = normals[i];
                let f: Vec<[f32; 3]> = picked[c / 3 * 3..c / 3 * 3 + 3].iter().map(|&i| at[i]).collect();
                let d = |a: usize, b: usize| [0, 1, 2].map(|k| f64::from(f[b][k] - f[a][k]));
                let (u, v) = (d(0, 1), d(0, 2));
                let own = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let size = (own[0] * own[0] + own[1] * own[1] + own[2] * own[2]).sqrt();
                if size < 1e-7 {
                    continue;
                }
                let along: f64 = (0..3).map(|k| f64::from(n[k]) * own[k] / size).sum();
                assert!(
                    along > CREASE_DEGREES.to_radians().cos() - 1e-3,
                    "corner {c}: {n:?} is past the crease"
                );
                if along < 0.999 {
                    smoothed += 1;
                }
            }
        }
        for prim in mesh.primitives() {
            let r = prim.reader(data);
            meters = meters.max(tallest(&mut r.read_positions().unwrap().map(|p| p[1])));
            for n in r.read_normals().unwrap() {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!((length - 1.0).abs() < 1e-4, "{n:?}");
            }
            let joints: Vec<[u16; 4]> = r.read_joints(0).unwrap().into_u16().collect();
            for (w, j) in r.read_weights(0).unwrap().into_f32().zip(joints) {
                assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-4, "{w:?}");
                for a in 0..4 {
                    for b in a + 1..4 {
                        assert!(w[b] == 0.0 || j[a] != j[b], "a bone twice: {j:?} {w:?}");
                    }
                }
            }
            corners += prim.indices().unwrap().count();
        }
    }
    assert_eq!(
        corners * 3,
        model.parts.iter().map(|p| p.positions.len()).sum::<usize>()
    );
    assert!((meters - feet * METERS).abs() < 1e-4, "{meters} m from {feet} ft");
    assert!(
        smoothed * 4 > corners,
        "only {smoothed} of {corners} corners smoothed"
    );
    assert_eq!(
        json["skins"][0]["joints"].as_array().unwrap().len(),
        model.bones.len()
    );
    assert_eq!(doc.animations().count(), model.clips.len(), "its own clips");
    assert_eq!(s.meta["license"], "CC0-1.0");
    assert_eq!(s.meta["family"], "canine");
    assert!(
        (s.meta["height"].as_f64().unwrap() - model.extras["height"].as_f64().unwrap() * 0.3048).abs() < 1e-6
    );
}

#[test]
fn each_area_is_a_material_its_tones_in_the_corners_and_each_coloration_a_variant() {
    let bodies = creature_bodies();
    let s = source("tiger", &bodies);
    let model = export("tiger", &bodies, &[], None);
    let (doc, json, blob) = opened(&s.glb);
    let data = |b: gltf::Buffer| (b.index() == 0).then_some(blob.as_slice());
    let variants = json["extensions"]["KHR_materials_variants"]["variants"]
        .as_array()
        .unwrap();
    let names: Vec<&str> = bodies
        .get("tiger")
        .unwrap()
        .colorations
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert_eq!(
        variants
            .iter()
            .map(|v| v["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        names
    );
    assert!(
        variants[0]["extras"]["rules"].is_object(),
        "a variant carries its pattern's rules"
    );
    let mats = json["materials"].as_array().unwrap();
    // Every tone the body is painted at comes back from its corners and its material's top tone.
    let paints = model.extras["paints"].as_array().unwrap();
    let mut wanted: Vec<(String, f64)> = paints
        .iter()
        .filter_map(|p| Some((p["area"].as_str()?.to_string(), p["tone"].as_f64()?)))
        .collect();
    wanted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    wanted.dedup();
    let mut got: Vec<(String, f64)> = Vec::new();
    for prim in doc.meshes().flat_map(|m| m.primitives().collect::<Vec<_>>()) {
        let m = &mats[prim.material().index().unwrap()];
        let Some(area) = m["extras"]["area"].as_str() else {
            continue;
        };
        let top = m["extras"]["tone"].as_f64().unwrap();
        for c in prim.reader(data).read_colors(0).unwrap().into_rgb_f32() {
            assert!(
                (c[0] - c[1]).abs() < 1e-6 && (c[1] - c[2]).abs() < 1e-6,
                "a tone is grey: {c:?}"
            );
            let tone = (f64::from(srgb(c[0])) * top * 1e4).round() / 1e4;
            got.push((area.to_string(), tone));
        }
        // Each variant shows a material of the same area.
        let mappings = &json["meshes"][0]["primitives"][prim.index()]["extensions"]["KHR_materials_variants"]
            ["mappings"];
        let mapped: usize = mappings
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["variants"].as_array().unwrap().len())
            .sum();
        assert_eq!(mapped, variants.len());
        for map in mappings.as_array().unwrap() {
            assert_eq!(
                mats[map["material"].as_u64().unwrap() as usize]["extras"]["area"],
                area
            );
        }
    }
    got.sort_by(|a, b| a.partial_cmp(b).unwrap());
    got.dedup();
    let round = |v: &[(String, f64)]| -> Vec<(String, f64)> {
        v.iter()
            .map(|(a, t)| (a.clone(), (t * 1e3).round() / 1e3))
            .collect()
    };
    let (mut want, mut have) = (round(&wanted), round(&got));
    want.dedup();
    have.dedup();
    assert_eq!(have, want);
}

#[test]
fn a_bodys_own_marks_and_its_plain_area_go_in_its_materials() {
    let bodies = creature_bodies();
    // A barracuda's bars.
    let (_, json, _) = opened(&source("barracuda", &bodies).glb);
    let barred = json["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["extras"]["marks"].is_array())
        .expect("a material with marks of its own");
    assert_eq!(barred["extras"]["area"], "back");
    assert_eq!(barred["extras"]["marks"][0]["style"], 10);
    // A snake's markings go plain in the coral snake's scales, which band it themselves.
    let (_, json, _) = opened(&source("snake", &bodies).glb);
    let mats = json["materials"].as_array().unwrap();
    let names: Vec<&str> = json["extensions"]["KHR_materials_variants"]["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    let coral = names
        .iter()
        .position(|n| *n == "coral")
        .expect("a coral coloration");
    let marked = json["meshes"][0]["primitives"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| mats[p["material"].as_u64().unwrap() as usize]["extras"]["plain"] == "scales")
        .expect("markings that go plain");
    let shown = marked["extensions"]["KHR_materials_variants"]["mappings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["variants"].as_array().unwrap().iter().any(|v| v == coral))
        .unwrap();
    let scales = json["meshes"][0]["primitives"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| {
            let m = &mats[p["material"].as_u64().unwrap() as usize]["extras"];
            m["area"] == "scales" && m["plain"].is_null() && m["marks"].is_null()
        })
        .unwrap();
    let scales_shown = scales["extensions"]["KHR_materials_variants"]["mappings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["variants"].as_array().unwrap().iter().any(|v| v == coral))
        .unwrap();
    let color = |m: &Value| {
        mats[m["material"].as_u64().unwrap() as usize]["pbrMetallicRoughness"]["baseColorFactor"].clone()
    };
    let (a, b) = (color(shown), color(scales_shown));
    // Both the scales' color, though the markings' top tone may differ.
    let ratio: Vec<f64> = (0..3)
        .map(|k| a[k].as_f64().unwrap() / b[k].as_f64().unwrap().max(1e-9))
        .collect();
    assert!(
        (ratio[0] - ratio[1]).abs() < 0.02 && (ratio[1] - ratio[2]).abs() < 0.02,
        "{a} {b}"
    );
}

#[test]
fn a_serpent_carries_its_body_laid_out_along_its_spine() {
    let bodies = creature_bodies();
    let (doc, _, blob) = opened(&source("snake", &bodies).glb);
    let data = |b: gltf::Buffer| (b.index() == 0).then_some(blob.as_slice());
    // Every corner of every part, the whole length of the body.
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for prim in doc.meshes().flat_map(|m| m.primitives().collect::<Vec<_>>()) {
        let r = prim.reader(data);
        let along: Vec<[f32; 2]> = r.read_tex_coords(0).unwrap().into_f32().collect();
        let up: Vec<[f32; 2]> = r.read_tex_coords(1).unwrap().into_f32().collect();
        assert_eq!(along.len(), up.len());
        for a in along {
            (lo, hi) = (lo.min(a[1]), hi.max(a[1]));
        }
    }
    let reach = hi - lo;
    assert!(reach > 1.0, "laid out over {reach} m");
    // A wolf isn't.
    let (doc, _, _) = opened(&source("wolf", &bodies).glb);
    assert!(
        doc.meshes()
            .flat_map(|m| m.primitives().collect::<Vec<_>>())
            .all(|p| p.get(&gltf::Semantic::TexCoords(0)).is_none())
    );
}

#[test]
fn every_creatures_source_is_written_by_its_family_with_a_manifest() {
    let bodies = creature_bodies();
    let out = tempfile::tempdir().unwrap();
    // A few, one on a person's skeleton, and a person, who isn't a monster.
    let names = ["wolf", "owl", "snake", "zombie", "humanoid"];
    let n = write(&bodies, None, &names, out.path()).unwrap();
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("manifest.json")).unwrap()).unwrap();
    let listed = manifest["models"].as_array().unwrap();
    assert_eq!(n, 4);
    assert_eq!(listed.len(), n);
    assert!(
        listed
            .iter()
            .any(|m| m["name"] == "zombie" && m["family"] == "humanoid")
    );
    for m in listed {
        let glb = std::fs::read(out.path().join(m["model"].as_str().unwrap())).unwrap();
        gltf::Gltf::from_slice(&glb).unwrap();
        let meta: Value = serde_json::from_str(
            &std::fs::read_to_string(out.path().join(m["meta"].as_str().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(meta["name"], m["name"]);
        assert!(
            m["model"]
                .as_str()
                .unwrap()
                .starts_with(&format!("models/{}/", m["family"].as_str().unwrap()))
        );
    }
}

#[test]
fn each_creature_stands_at_its_true_size() {
    let bodies = creature_bodies();
    let height = |name: &str| source(name, &bodies).meta["height"].as_f64().unwrap();
    let (owl, wolf, dragon) = (height("owl"), height("wolf"), height("dragon"));
    assert!(
        owl < 0.9 && owl < wolf && wolf < dragon,
        "{owl} {wolf} {dragon} m"
    );
    // The game's own size of it: its frame's native height times its body's scale.
    let model = export("wolf", &bodies, &[], None);
    let native = model.extras["height"].as_f64().unwrap() / model.extras["scale"].as_f64().unwrap();
    let want = native * bodies.get("wolf").unwrap().scale.unwrap() * f64::from(METERS);
    assert!((wolf - want).abs() < 1e-6, "{wolf} m, not {want}");
}

#[test]
fn a_creature_on_a_persons_skeleton_is_written_as_the_game_builds_it() {
    let bodies = creature_bodies();
    let s = super::creature_source::humanoid_source("zombie", &bodies, None);
    let doc = gltf::Gltf::from_slice(&s.glb).unwrap();
    assert!(doc.meshes().count() > 0);
    assert_eq!(s.meta["family"], "humanoid");
    assert_eq!(s.meta["colorations"].as_array().map(Vec::len), Some(1));
    // Its height is its own, in meters.
    let h = s.meta["height"].as_f64().unwrap();
    assert!((1.0..4.0).contains(&h), "{h} m");
}

#[test]
fn the_marks_the_shader_draws_are_in_a_materials_extension_and_mixed_into_its_color() {
    let bodies = creature_bodies();
    let (_, json, _) = opened(&source("barracuda", &bodies).glb);
    let used: Vec<&str> = json["extensionsUsed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap())
        .collect();
    // Used, but not needed: a viewer that doesn't know it shows the colors mixed.
    assert!(used.contains(&super::source::MARKS), "{used:?}");
    assert!(json.get("extensionsRequired").is_none());
    let barred = json["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["extras"]["marks"].is_array())
        .unwrap();
    let ext = &barred["extensions"][super::source::MARKS];
    let mark = &ext["marks"][0];
    assert_eq!(mark["style"], "stripes-bands");
    assert!(mark["scale"].as_f64().unwrap() > 0.0 && mark["a"].as_f64().unwrap() > 0.0);
    let num = |v: &Value, k: usize| v[k].as_f64().unwrap();
    let (base, color, shown) = (
        &ext["base"],
        &mark["color"],
        &barred["pbrMetallicRoughness"]["baseColorFactor"],
    );
    // Its own color is between the color under the marks and theirs.
    for k in 0..3 {
        let (lo, hi) = (num(base, k).min(num(color, k)), num(base, k).max(num(color, k)));
        assert!(
            (lo - 1e-9..=hi + 1e-9).contains(&num(shown, k)),
            "{base} {color} {shown}"
        );
    }
    assert!(
        (0..3).any(|k| (num(shown, k) - num(base, k)).abs() > 1e-4),
        "mixed in"
    );
    // An unmarked area has none.
    let plain = json["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["extras"]["marks"].is_null() && m["extras"]["area"].is_string())
        .unwrap();
    assert!(plain.get("extensions").is_none() || plain["extensions"].get(super::source::MARKS).is_none());
}

#[test]
fn a_mark_styles_name_names_it_back() {
    use super::paint::{style_name, style_named};
    for style in 1..=16 {
        assert_eq!(style_named(&style_name(style)), style);
    }
    assert_eq!(style_name(1), "spots-round");
    assert_eq!(style_name(14), "stripes-tattoo");
    assert_eq!(style_named("nonsense"), 0);
}
