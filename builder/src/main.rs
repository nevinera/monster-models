//! `make-monsters <stock-models> <out>`: writes every creature's model files into folder
//! `out`, as this repo has them, from the bodies and clips in a stock-models package folder.

use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow};
use monster_models::bodies::{Bodies, BodyDef};
use monster_models::clips::Baked;
use monster_models::creature_source;

fn main() -> anyhow::Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [package, out] = args.as_slice() else {
        return Err(anyhow!("usage: make-monsters <stock-models folder> <out folder>"));
    };
    let bodies = bodies_in(package)?;
    let baked = baked_in(package)?;
    let written = creature_source::write_all(&bodies, baked.as_ref(), out)?;
    println!("{written} models in {}", out.display());
    Ok(())
}

/// Every body in package folder `package`, each `assets/bodies/<name>.body.json`.
fn bodies_in(package: &Path) -> anyhow::Result<Bodies> {
    let mut bodies = Bodies::new();
    let folder = package.join("assets/bodies");
    for entry in std::fs::read_dir(&folder).with_context(|| format!("reading {}", folder.display()))? {
        let path = entry?.path();
        let file = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if let Some(name) = file.strip_suffix(".body.json") {
            let text = std::fs::read_to_string(&path)?;
            let body = BodyDef::parse(&text).with_context(|| format!("body {name}"))?;
            bodies.insert(name, body);
        }
    }
    Ok(bodies)
}

/// The person clips in package folder `package`, `assets/clips/baked.clips.json`, if it has them.
fn baked_in(package: &Path) -> anyhow::Result<Option<Baked>> {
    let path = package.join("assets/clips/baked.clips.json");
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)?;
    Ok(Some(Baked::parse(&text).map_err(|e| anyhow!("clips: {e}"))?))
}
