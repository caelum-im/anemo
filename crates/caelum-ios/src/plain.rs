// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What needs no iOS, for tests anywhere.

use std::path::{Path, PathBuf};

/// How much of a screen `height` high a keyboard takes at its bottom, whose
/// top is at `top` and which is `tall`. One that floats over the app, as on
/// iPads, takes nothing.
pub fn taken(height: f64, top: f64, tall: f64) -> f32 {
    if top + tall + 1. < height {
        return 0.;
    }
    (height - top).clamp(0., height) as f32
}

/// Where in `folder` a file of that name takes no other's place.
pub fn free_name(folder: &Path, name: &str) -> PathBuf {
    let name = Path::new(name)
        .file_name()
        .unwrap_or_else(|| "file".as_ref());
    let taken = folder.join(name);
    if !taken.exists() {
        return taken;
    }
    let stem = Path::new(name).file_stem().unwrap_or(name);
    let extension = Path::new(name).extension();
    (2u32..)
        .map(|n| {
            let mut name = stem.to_owned();
            name.push(format!(" {n}"));
            if let Some(extension) = extension {
                name.push(".");
                name.push(extension);
            }
            folder.join(name)
        })
        .find(|path| !path.exists())
        .unwrap_or(taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keyboard_takes_the_bottom_unless_it_floats() {
        assert_eq!(taken(800., 500., 300.), 300.);
        // Put away, it is below the screen.
        assert_eq!(taken(800., 800., 300.), 0.);
        assert_eq!(taken(800., 400., 300.), 0.);
    }

    #[test]
    fn a_saved_file_takes_no_others_place() {
        let folder = std::env::temp_dir().join(format!("caelum-saved-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let save = |name: &str| {
            let path = free_name(&folder, name);
            std::fs::write(&path, name).unwrap();
            path.strip_prefix(&folder).unwrap().to_owned()
        };
        assert_eq!(save("a cat.png"), Path::new("a cat.png"));
        assert_eq!(save("a cat.png"), Path::new("a cat 2.png"));
        assert_eq!(save("a cat.png"), Path::new("a cat 3.png"));
        assert_eq!(save("notes"), Path::new("notes"));
        assert_eq!(save("notes"), Path::new("notes 2"));
        // Nothing leaves the folder.
        assert_eq!(save("../../notes"), Path::new("notes 3"));
        assert_eq!(save(".."), Path::new("file"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
