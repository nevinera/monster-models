//! The builders that make this repo's creatures: each beast built by its skeleton's frame, and
//! each creature on a person's body by the people's builders in character-models, written as the
//! model files in this repo. They're only for making the models. A game reads the models, as
//! WanderDelve does with `wanderdelve-models`, which these build on.

pub use character_models::{armor, body, export, extras, head, people, source, toon, weapon_builder};
pub use wanderdelve_models::{
    assemble, bodies, clips, files, gltf, held, import, look, math, mesh, paint, posed, quat, rules, vary,
};

pub mod beast_export;
pub mod creature_source;
pub mod frames;

/// Looks resolved from recipes, a creature on a frame sized by the frame's builder.
pub mod recipe {
    pub use wanderdelve_models::recipe::*;

    use serde_json::{Map, Value};

    use super::bodies::Bodies;
    use super::look::Look;

    /// A look with every choice made, as JSON (the models' `resolve_recipe_value`).
    pub fn resolve_recipe_value(
        own: &Value,
        bodies: &Bodies,
        random: &mut dyn FnMut() -> f64,
    ) -> Map<String, Value> {
        wanderdelve_models::recipe::resolve_recipe_value(own, bodies, &super::frames::native_height, random)
    }

    /// A look with every choice made, as a Look (the models' `resolve_recipe`).
    pub fn resolve_recipe(own: &Value, bodies: &Bodies, random: &mut dyn FnMut() -> f64) -> Look {
        wanderdelve_models::recipe::resolve_recipe(own, bodies, &super::frames::native_height, random)
    }
}

#[cfg(test)]
mod assemble_tests;
#[cfg(test)]
mod creatures_tests;
#[cfg(test)]
mod export_tests;
#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod source_tests;
#[cfg(test)]
mod testing;
