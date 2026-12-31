use serde_json::{Value, json};

use super::assemble::put_together;
use super::beast_export::export;
use super::body::BodyMesh;
use super::creature_source::{source, true_size};
use super::gltf::{Model, read, write};
use super::import::{import, write_all};
use super::look::Look;
use super::source::grow;
use crate::testing::creature_bodies;

/// The creatures read back: ones of many kinds, with marks of their own, a laid-out spine and
/// bones named twice at a corner among them.
const SOME: [&str; 6] = ["wolf", "owl", "snake", "barracuda", "bat", "wasp"];

/// A body's faces, each its nine numbers and its color.
fn faces(m: &BodyMesh) -> Vec<([f32; 9], [f32; 3])> {
    (0..m.positions.len() / 9)
        .map(|f| {
            let at: [f32; 9] = m.positions[f * 9..f * 9 + 9].try_into().unwrap();
            let rgb: [f32; 3] = m.colors[f * 9..f * 9 + 3].try_into().unwrap();
            (at, rgb)
        })
        .collect()
}

/// Whether bodies `a` and `b` have the same faces, in the same colors, in whatever order.
fn same_faces(name: &str, a: &BodyMesh, b: &BodyMesh) {
    let (a, mut b) = (faces(a), faces(b));
    assert_eq!(a.len(), b.len(), "{name}: faces");
    b.sort_by(|x, y| x.0[0].total_cmp(&y.0[0]));
    let mut taken = vec![false; b.len()];
    let near = |x: &[f32], y: &[f32], by: f32| x.iter().zip(y).all(|(p, q)| (p - q).abs() < by);
    for (at, rgb) in &a {
        let from = b.partition_point(|f| f.0[0] < at[0] - 1e-3);
        let found = (from..b.len())
            .take_while(|&i| b[i].0[0] < at[0] + 1e-3)
            .find(|&i| !taken[i] && near(&b[i].0, at, 1e-3) && near(&b[i].1, rgb, 2e-3));
        let i = found.unwrap_or_else(|| panic!("{name}: no face at {at:?} in {rgb:?}"));
        taken[i] = true;
    }
}

/// Whether `a` and `b` are the same, their numbers to a millionth.
fn close(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-6,
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| close(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| close(v, w)))
        }
        _ => a == b,
    }
}

/// A model's paints, their numbers to four places, in order.
fn paints(m: &Model) -> Vec<String> {
    let mut out: Vec<String> = m.extras["paints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let mut p = p.clone();
            for k in ["tone", "rgb", "tint"] {
                if let Some(v) = p.get(k).cloned() {
                    let r = |v: &Value| json!((v.as_f64().unwrap() * 1e4).round() / 1e4);
                    p[k] = match v.as_array() {
                        Some(a) => json!(a.iter().map(r).collect::<Vec<_>>()),
                        None => r(&v),
                    };
                }
            }
            p.to_string()
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[test]
fn a_package_model_made_from_a_source_file_puts_a_creature_together_as_the_builder_did() {
    let bodies = creature_bodies();
    for name in SOME {
        let mut built = export(name, &bodies, &[], None);
        let k = true_size(name, &bodies, &built);
        grow(&mut built, k);
        let s = source(name, &bodies);
        let made = read(&write(&import(&s.glb, &s.meta).unwrap())).unwrap();
        assert_eq!(made.targets, built.targets, "{name}");
        assert_eq!(
            made.bones
                .iter()
                .map(|b| (&b.name, &b.parent))
                .collect::<Vec<_>>(),
            built
                .bones
                .iter()
                .map(|b| (&b.name, &b.parent))
                .collect::<Vec<_>>(),
            "{name}"
        );
        assert_eq!(paints(&made), paints(&built), "{name}: paints, marks and all");
        assert_eq!(made.extras["wears"], built.extras["wears"], "{name}");
        for k in [
            "sliders",
            "scale",
            "scaleMoves",
            "shaderMarks",
            "glow",
            "painter",
            "options",
            "clips",
            "roles",
            "body",
        ] {
            assert!(close(&made.extras[k], &built.extras[k]), "{name}: {k}");
        }
        let height = |m: &Model| m.extras["height"].as_f64().unwrap();
        assert!((height(&made) - height(&built)).abs() < 1e-5, "{name}");
        for look in [
            json!({"body": name}),
            json!({"body": name, "build": 0.9, "head": 0.1}),
        ] {
            let look = Look::from_value(&look);
            let (a, b) = (
                put_together(&built, &look, &bodies),
                put_together(&made, &look, &bodies),
            );
            same_faces(name, &a, &b);
            for (x, y) in a.bones.iter().zip(&b.bones) {
                assert!(
                    (0..3).all(|k| (x.at[k] - y.at[k]).abs() < 1e-4),
                    "{name}: {} moved",
                    x.name
                );
            }
        }
        let laid = |m: &Model| m.parts.iter().any(|p| !p.pattern_at.is_empty());
        assert_eq!(laid(&made), laid(&built), "{name}: laid out along its spine");
        assert_eq!(made.clips.len(), built.clips.len(), "{name}");
        for (a, b) in made.clips.iter().zip(&built.clips) {
            assert_eq!((&a.name, a.times.len()), (&b.name, b.times.len()), "{name}");
            for bone in 0..a.translations.len() {
                let flat = |v: &[[f32; 3]]| v.iter().flatten().copied().collect::<Vec<_>>();
                let (x, y) = (flat(&a.translations[bone]), flat(&b.translations[bone]));
                assert_eq!(x.len(), y.len(), "{name} {}", a.name);
                assert!(
                    x.iter().zip(&y).all(|(p, q)| (p - q).abs() < 1e-4),
                    "{name} {}",
                    a.name
                );
                assert_eq!(
                    a.rotations[bone].len(),
                    b.rotations[bone].len(),
                    "{name} {}",
                    a.name
                );
            }
        }
    }
}

#[test]
fn a_serpents_laid_out_spine_comes_back_where_it_was() {
    let bodies = creature_bodies();
    let mut built = export("snake", &bodies, &[], None);
    let k = true_size("snake", &bodies, &built);
    grow(&mut built, k);
    let s = source("snake", &bodies);
    let made = import(&s.glb, &s.meta).unwrap();
    let corners = |m: &Model| -> Vec<[f32; 6]> {
        let mut out: Vec<[f32; 6]> = m
            .parts
            .iter()
            .flat_map(|p| {
                (0..p.positions.len() / 3).map(move |c| {
                    let k = |v: &[f32], i: usize| (v[c * 3 + i] * 1000.0).round();
                    [
                        k(&p.positions, 0),
                        k(&p.positions, 1),
                        k(&p.positions, 2),
                        k(&p.pattern_at, 0),
                        k(&p.pattern_at, 1),
                        k(&p.pattern_at, 2),
                    ]
                })
            })
            .collect();
        out.sort_by(|a, b| {
            a.iter()
                .zip(b)
                .map(|(x, y)| x.total_cmp(y))
                .find(|o| o.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out
    };
    let (a, b) = (corners(&built), corners(&made));
    assert_eq!(a.len(), b.len());
    let off = a
        .iter()
        .zip(&b)
        .filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| (p - q).abs() > 1.0))
        .count();
    assert!(off * 100 < a.len(), "{off} of {} corners out of place", a.len());
}

#[test]
fn every_model_a_source_folder_lists_is_written_as_a_package_model() {
    let bodies = creature_bodies();
    let dir = tempfile::tempdir().unwrap();
    let (from, out) = (dir.path().join("source"), dir.path().join("assets"));
    super::creature_source::write(&bodies, None, &["wolf", "owl", "humanoid", "zombie"], &from).unwrap();
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(from.join("manifest.json")).unwrap()).unwrap();
    let listed: Vec<&str> = manifest["models"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["name"].as_str().unwrap())
        .collect();
    assert_eq!(listed, ["wolf", "owl", "zombie"], "people aren't monsters");
    // The game builds a creature on a person's skeleton itself, so its model isn't the package's.
    let written = write_all(&from, &out).unwrap();
    assert_eq!(written.len(), 2);
    for name in ["wolf", "owl"] {
        let note: Value =
            serde_json::from_str(&std::fs::read_to_string(out.join(format!("models/{name}.json"))).unwrap())
                .unwrap();
        assert_eq!(note, json!({"name": name, "file": format!("{name}.glb")}));
        let model = read(&std::fs::read(out.join(format!("models/{name}.glb"))).unwrap()).unwrap();
        assert_eq!(model.extras["body"], name);
    }
}

#[test]
fn a_bodys_glow_and_flames_come_back_from_its_source_and_its_package_model() {
    let bodies = super::frames::tests::with_variants(creature_bodies());
    let name = "ite-hound-flame";
    let s = source(name, &bodies);
    let made = import(&s.glb, &s.meta).unwrap();
    let flowing = |m: &Model| -> Vec<[i64; 4]> {
        let mut out: Vec<[i64; 4]> = m
            .parts
            .iter()
            .flat_map(|p| p.flows.chunks(6))
            .filter(|f| f[0] > 0.0)
            .map(|f| [f[0], f[3] * 100.0, f[5], f[2] * 100.0].map(|v| v.round() as i64))
            .collect();
        out.sort();
        out
    };
    let mut built = export(name, &bodies, &[], None);
    let k = true_size(name, &bodies, &built);
    grow(&mut built, k);
    let (a, b) = (flowing(&built), flowing(&made));
    assert!(!a.is_empty(), "its mane and tail are flames");
    assert_eq!(a.len(), b.len(), "every flowing corner comes back");
    let off = a
        .iter()
        .zip(&b)
        .filter(|(x, y)| x[..3] != y[..3] || (x[3] - y[3]).abs() > 1)
        .count();
    assert!(
        off * 100 < a.len(),
        "{off} of {} flowing corners changed",
        a.len()
    );
    // Its element wears its hide, which a coloration area names, not its builder's part.
    assert!(
        built.parts.iter().flat_map(|p| &p.wears).any(|&w| w > 0),
        "its hide wears its element"
    );
    let glowing = |m: &Model| {
        m.parts
            .iter()
            .flat_map(|p| &p.glows)
            .filter(|&&g| g > 0.5)
            .count()
    };
    assert!(
        glowing(&built) > 0 && glowing(&built) == glowing(&made),
        "its glow comes back"
    );
    // The package model put together glows and flows where the body built does.
    let back = read(&write(&made)).unwrap();
    let look = Look::from_value(&json!({"body": name, "coloration": "abyss"}));
    let together = put_together(&back, &look, &bodies);
    let direct = super::frames::mesh(&look, &bodies).unwrap();
    let count = |m: &BodyMesh| {
        (
            m.flows.iter().filter(|f| f[0] > 0.0).count(),
            m.glows.iter().filter(|&&g| g).count(),
        )
    };
    assert_eq!(count(&together), count(&direct));
    let longest = |m: &BodyMesh| m.flows.iter().map(|f| f[2]).fold(0.0, f32::max);
    assert!(
        (longest(&together) - longest(&direct)).abs() < 0.05 * longest(&direct),
        "flames as long"
    );
}
