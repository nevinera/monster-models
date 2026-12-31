//! Every creature body, exported as a model and put back together at a few looks, held to what the
//! builder makes of it.

use serde_json::json;

use crate::assemble::put_together as person;
use crate::beast_export::export;
use crate::bodies::Bodies;
use crate::frames;
use crate::gltf::{read, write};
use crate::look::Look;
use crate::testing::{by_part, creature_bodies, off_by};

#[test]
fn every_creature_put_together_from_its_model_is_shaped_and_painted_as_built() {
    let bodies = creature_bodies();
    let names: Vec<&str> = bodies
        .iter()
        // The rebuilt animals' models come from their source files, held to them there.
        .filter(|(n, b)| b.skeleton != "humanoid" && !frames::rebuilt(n, &bodies))
        .map(|(n, _)| n)
        .collect();
    // The wisp, at least.
    assert!(!names.is_empty());
    put_together_as_built(&names, &bodies);
}

/// Puts each of `names` together from its exported model at a few looks, held to the builder's.
fn put_together_as_built(names: &[&str], bodies: &Bodies) {
    for &body in names {
        let model = read(&write(&export(body, bodies, &[], None))).unwrap();
        assert!(model.extras["painter"]["unit"].as_f64().is_some(), "{body}");
        for raw in [
            json!({"body": body}),
            json!({"body": body, "height": 2.5, "build": 0.8, "coloration": "black"}),
            json!({"body": body, "height": 4.0, "coloration": "soot", "legs": 0.2, "head": 0.9}),
        ] {
            let mut look = Look::from_value(&raw);
            look.steady = true;
            let want = frames::mesh(&look, bodies).unwrap();
            look.steady = false;
            let got = person(&model, &look, bodies);
            // A frame's size goes with its sliders the way they shape it, so in between their
            // ends it's near, not exact.
            assert!(
                (got.scale / want.scale - 1.0).abs() < 0.005,
                "{raw}: {} {}",
                got.scale,
                want.scale
            );
            assert_eq!(got.bones.len(), want.bones.len(), "{raw}");
            // A worn flesh, as coalhounds' molten one, wears faces as it's put together; the
            // builder held to it leaves it off. The rest are held to it face by face.
            if model.extras["wears"].as_array().is_none_or(Vec::is_empty) {
                let (got, want) = (by_part(&got), by_part(&want));
                for (name, (at, rgb)) in &want {
                    let (got_at, got_rgb) = &got[name];
                    assert_eq!(at.len(), got_at.len(), "{name} in {raw}");
                    let off = off_by(at, got_at);
                    // Sliders are morphs from either end, so a few frames' in-betweens bend apart:
                    // a dragon's and a duneshk's build, by a few hundredths of their height.
                    assert!(
                        f64::from(off) < 0.04 * look.height,
                        "{name} in {raw} is off by {off} ft"
                    );
                    // A chimera's goat and snake heads keep the colors the plain look painted them.
                    let off = off_by(rgb, got_rgb);
                    let plain = raw.as_object().is_some_and(|o| o.len() == 1);
                    assert!(
                        off < 2e-3 || (body == "chimera" && !plain),
                        "{name} in {raw} is colored off by {off}"
                    );
                }
            } else {
                assert!(
                    got.positions.len().abs_diff(want.positions.len()) * 20 < want.positions.len(),
                    "{raw}"
                );
            }
        }
    }
}
