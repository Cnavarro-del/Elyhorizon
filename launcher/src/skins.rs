use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    pub skin: Option<PathBuf>,
    pub cape: Option<PathBuf>,
}

pub fn dir() -> PathBuf {
    crate::backend::data_dir().join("skins")
}

pub fn forget(_skins_dir: &Path, _name: &str) {}

pub fn env(_skins_dir: &Path, _name: &str, _look: &Look) -> Vec<(&'static str, String)> {
    Vec::new()
}

pub fn keep(_skins_dir: &Path, _name: &str, _file: &str, _is_cape: bool) -> Result<(), String> {
    Ok(())
}

pub fn files(_dir: &Path, _name: &str) -> (Option<PathBuf>, Option<PathBuf>) {
    (None, None)
}
