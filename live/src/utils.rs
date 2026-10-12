use once_cell::sync::OnceCell;
use std::{
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

static DATA_DIR: OnceCell<PathBuf> = OnceCell::new();

/// Overrides the folder where config, env and clickpacks are stored.
/// Needed on Android, where the working directory is not writable.
pub fn set_data_dir(path: PathBuf) {
    let _ = DATA_DIR.set(path);
}

/// Folder where config, env and clickpacks are stored (`.zcb` by default).
pub fn data_dir() -> PathBuf {
    DATA_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| PathBuf::from(".zcb"))
}

/// `data_dir()/<rel>`
pub fn data_path(rel: impl AsRef<Path>) -> PathBuf {
    data_dir().join(rel)
}

/// Human readable name for the data folder, used in UI texts.
pub fn data_dir_label() -> String {
    data_dir().to_string_lossy().replace('\\', "/")
}

/// Extra clickpack folder that is NOT hidden (Android): `<save dir>/clickpacks`,
/// next to the hidden `.zcb` folder. `None` on PC.
pub fn extra_clickpacks_dir() -> Option<PathBuf> {
    DATA_DIR
        .get()
        .and_then(|dir| dir.parent())
        .map(|base| base.join("clickpacks"))
}

/// Folder of the clickpack called `name`: looked up in `.zcb/clickpacks` first,
/// then in the extra folder.
pub fn clickpack_dir(name: &str) -> PathBuf {
    let primary = data_path("clickpacks").join(name);
    if primary.is_dir() {
        return primary;
    }
    if let Some(extra) = extra_clickpacks_dir() {
        let path = extra.join(name);
        if path.is_dir() {
            return path;
        }
    }
    primary
}

/// Where the user should put clickpacks, for UI texts.
pub fn clickpacks_label() -> String {
    match extra_clickpacks_dir() {
        Some(dir) => dir.to_string_lossy().replace('\\', "/"),
        None => format!("{}/clickpacks", data_dir_label()),
    }
}

pub fn capitalize_first_letter(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

#[inline]
pub fn f64_range(range: RangeInclusive<f64>) -> f64 {
    fastrand::f64() * (range.end() - range.start()) + range.start()
}
