use std::sync::OnceLock;

use serde_json::{Value, json};

use super::assemble::put_together as person;
use super::beast_export::export;
use super::body::{BodyMesh, body_mesh};
use super::export::choices;
use super::gltf::{Model, read, write};
use super::look::Look;
use crate::testing::sample_bodies;
use crate::testing::{by_part, off_by};

/// A person exported with a few options, read back from its file.
fn model() -> &'static Model {
    static MODEL: OnceLock<Model> = OnceLock::new();
    MODEL.get_or_init(|| {
        let wanted = [
            ("hair", "long"),
            ("ears", "pointed"),
            ("flesh", "rotting"),
            ("flesh", "fur"),
            ("armor:chest", "plate"),
            ("face", "scar"),
        ];
        let some: Vec<_> = choices()
            .into_iter()
            .filter(|c| wanted.contains(&(c.key.as_str(), c.value.as_str())))
            .collect();
        read(&write(&export("humanoid", &sample_bodies(), &some, None))).unwrap()
    })
}

fn both(raw: &Value, steady: bool) -> (BodyMesh, BodyMesh) {
    let bodies = sample_bodies();
    let mut look = Look::from_value(raw);
    let assembled = person(model(), &look, &bodies);
    look.steady = steady;
    (assembled, body_mesh(&look, &bodies))
}

#[test]
fn a_person_put_together_from_the_model_is_shaped_and_painted_as_built() {
    let armor = json!({"chest": {"type": "plate", "colors": ["#a05020", "#3060c0"]}});
    // Plate's trim bands go by height in feet, so armor is held to it at the plain height only.
    for raw in [
        json!({"body": "humanoid", "hair": "long", "ears": "pointed", "colors": {"skin": "#c08060", "hair": "#203040"}}),
        json!({"body": "humanoid", "hair": "bald", "build": 0.9, "legs": 0.2, "chin": 0.7, "rear": 0.6, "height": 7.0}),
        json!({"body": "humanoid", "hair": "bald", "face": ["scar"], "armor": armor, "shoulders": 0.1}),
        json!({"body": "humanoid", "hair": "bald", "flesh": "fur", "jaw": 0.8}),
    ] {
        let (got, want) = both(&raw, true);
        // The bones, in the order the rig poses them, where the builder puts them.
        assert_eq!(got.bones.len(), want.bones.len(), "{raw}");
        for (a, b) in got.bones.iter().zip(&want.bones) {
            assert_eq!(a.name, b.name, "{raw}");
            let off = (0..3).map(|k| (a.at[k] - b.at[k]).abs()).fold(0.0, f64::max);
            assert!(off < 0.05, "{} in {raw} is off by {off} ft", a.name);
        }
        assert!((got.scale - want.scale).abs() < 0.01, "{raw}");
        let (got, want) = (by_part(&got), by_part(&want));
        assert_eq!(
            got.keys().collect::<Vec<_>>(),
            want.keys().collect::<Vec<_>>(),
            "{raw}"
        );
        for (name, (at, rgb)) in &want {
            let (got_at, got_rgb) = &got[name];
            assert_eq!(at.len(), got_at.len(), "{name} in {raw}");
            let off = off_by(at, got_at);
            assert!(off < 0.05, "{name} in {raw} is off by {off} ft");
            let off = rgb
                .iter()
                .zip(got_rgb)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f32::max);
            // A flesh's wear goes on as it's put together; the builder held to it leaves it off.
            assert!(
                off < 1e-3 || raw.get("flesh").is_some(),
                "{name} in {raw} is colored off by {off}"
            );
        }
    }
}

#[test]
fn a_person_put_together_from_the_model_wears_its_flesh() {
    // The builder dents corners before it proportions the body, so a file's corners hash to
    // other dents and shades than the builder's: the same wear, falling elsewhere.
    let bodies = sample_bodies();
    let living = person(
        model(),
        &Look::from_value(&json!({"body": "humanoid", "hair": "bald"})),
        &bodies,
    );
    let raw = json!({"body": "humanoid", "hair": "bald", "flesh": "rotting"});
    let rotting = person(model(), &Look::from_value(&raw), &bodies);
    assert_eq!(rotting.positions.len(), living.positions.len());
    let corners = living.positions.len() / 3;
    let corner = |m: &BodyMesh, c: usize, of: fn(&BodyMesh) -> &Vec<f32>| -> Vec<f32> {
        of(m)[c * 3..c * 3 + 3].to_vec()
    };
    let (mut dented, mut recolored) = (0, 0);
    for c in 0..corners {
        let (a, b) = (
            corner(&living, c, |m| &m.positions),
            corner(&rotting, c, |m| &m.positions),
        );
        let off = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
        dented += usize::from(off > 1e-5);
        recolored += usize::from(corner(&living, c, |m| &m.colors) != corner(&rotting, c, |m| &m.colors));
    }
    let off = off_by(&living.positions, &rotting.positions);
    assert!(off <= 0.0081, "dented {off} ft");
    assert!(dented * 10 > corners * 9, "{dented} of {corners} dented");
    assert!(recolored * 10 > corners * 9, "{recolored} of {corners} recolored");
}

#[test]
fn at_the_plain_sliders_a_worn_person_is_worn_as_built() {
    // The builder dents corners before it proportions the body; at the plain sliders that moves
    // nothing, so corners hash to the builder's shades, and nearly all to its dents: a few faces,
    // mostly at tips, are dented apart. The head's brow is built a little apart.
    let (got, want) = both(
        &json!({"body": "humanoid", "hair": "bald", "flesh": "rotting"}),
        false,
    );
    let (got, want) = (by_part(&got), by_part(&want));
    let (mut faces, mut apart) = (0, 0);
    for (name, (at, rgb)) in want.iter().filter(|(n, _)| *n != "head") {
        let (got_at, got_rgb) = &got[name];
        assert_eq!(at.len(), got_at.len(), "{name}");
        let off = off_by(rgb, got_rgb);
        assert!(off < 1e-4, "{name} is colored off by {off}");
        let off = off_by(at, got_at);
        assert!(off < 2.0 * 0.0081, "{name} is off by {off} ft");
        faces += at.len() / 9;
        apart += (0..at.len() / 9)
            .filter(|&f| off_by(&at[f * 9..f * 9 + 9], &got_at[f * 9..f * 9 + 9]) > 1e-4)
            .count();
    }
    assert!(apart * 25 < faces, "{apart} of {faces} faces dented apart");
}

#[test]
fn a_new_body_put_together_from_its_model_is_painted_and_marked_as_built_in_every_coloration() {
    // A canine, a striped cat, an owl with its face disc, a serpent laid out along its spine and
    // banded or plain by coloration, a barred fish, a turtle's plates, a bird's lifted iris, a bat
    // and the eyeshaug.
    painted_and_marked_as_built(&[
        "wolf",
        "tiger",
        "owl",
        "snake",
        "barracuda",
        "turtle",
        "crow",
        "bat",
        "eyeshaug",
    ]);
}

#[test]
fn a_creature_of_grafted_parts_or_jelly_put_together_from_its_model_is_painted_as_built() {
    // The chimera's heads, wings and tail, the hydra's many heads on four legs or a dragon's, and
    // slimes of every style.
    painted_and_marked_as_built(&["chimera", "hydra", "dragon-hydra", "slime", "jelly", "ooze"]);
}

/// Each of `bodies`, exported and put back together in every coloration at two heights, held to
/// what the builder makes of it: shape, colors and the shader's marks.
fn painted_and_marked_as_built(names: &[&str]) {
    let bodies = super::frames::tests::with_variants(super::frames::tests::creature_bodies());
    for &body in names {
        let model = read(&write(&export(body, &bodies, &[], None))).unwrap();
        assert_eq!(model.extras["shaderMarks"], true, "{body}");
        let colorations: Vec<String> = bodies
            .get(body)
            .unwrap()
            .colorations
            .iter()
            .filter_map(|c| c["name"].as_str().map(str::to_string))
            .collect();
        assert!(!colorations.is_empty(), "{body}");
        for coloration in &colorations {
            for raw in [
                json!({"body": body, "coloration": coloration}),
                json!({"body": body, "coloration": coloration, "height": 3.0}),
            ] {
                let look = Look::from_value(&raw);
                let want = super::frames::mesh(&look, &bodies).unwrap();
                let got = person(&model, &look, &bodies);
                assert_eq!(got.positions.len(), want.positions.len(), "{raw}");
                let off = off_by(&got.positions, &want.positions);
                assert!(off < 1e-3, "{raw}: off by {off} ft");
                let off = got
                    .colors
                    .iter()
                    .zip(&want.colors)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f32::max);
                assert!(off < 1e-3, "{raw}: colored off by {off}");
                assert_eq!(got.patterns.is_empty(), want.patterns.is_empty(), "{raw}: marks");
                for (c, (a, b)) in got.patterns.iter().zip(&want.patterns).enumerate() {
                    for k in 0..2 {
                        // Colors and styles exactly; the numbers sized to the body within a step.
                        assert_eq!(a[k][0], b[k][0], "{raw}: corner {c}'s mark {k}");
                        for i in 1..4 {
                            let near = |x: u32, y: u32| {
                                ((x & 0xffff) as i32 - (y & 0xffff) as i32).abs() <= 1
                                    && ((x >> 16) as i32 - (y >> 16) as i32).abs() <= 1
                            };
                            assert!(near(a[k][i], b[k][i]), "{raw}: corner {c}'s mark {k}");
                        }
                    }
                }
                assert_eq!(got.pattern_at.len(), want.pattern_at.len(), "{raw}: laid out");
                let off = got
                    .pattern_at
                    .iter()
                    .zip(&want.pattern_at)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f32::max);
                assert!(off < 1e-3, "{raw}: laid out off by {off} ft");
            }
        }
    }
}

#[test]
fn a_piece_in_a_style_bodies_dont_build_is_picked_as_a_fine_one() {
    use super::assemble::picks;
    let worn = |style: &str| {
        Look::from_value(
            &json!({"body": "humanoid", "armor": {"chest": {"type": "cloth", "style": style, "colors": ["#808080", "#404040"]}}}),
        )
    };
    assert!(picks(&worn("plain"), "armor:chest", "cloth"));
    assert!(picks(&worn("fine"), "armor:chest", "cloth"));
    assert!(picks(&worn("tattered"), "armor:chest", "cloth-tattered"));
    assert!(!picks(&worn("tattered"), "armor:chest", "cloth"));
}
