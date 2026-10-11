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
