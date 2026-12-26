//! Builders shared by the unit tests.

use std::fs;
use std::path::{Path, PathBuf};

use crate::nvm::{Entry, GlobalPackage, NodeVersion, parse_version};

pub fn pkg<'a>(
    name: &str,
    version: impl Into<Option<&'a str>>,
    bins: &[&str],
    linked: bool,
) -> GlobalPackage {
    GlobalPackage {
        name: name.to_string(),
        version: version.into().map(str::to_string),
        linked,
        bins: bins.iter().map(|b| b.to_string()).collect(),
        ..Default::default()
    }
}

pub fn version(name: &str) -> NodeVersion {
    NodeVersion {
        name: name.to_string(),
        parts: parse_version(name).unwrap(),
        path: PathBuf::from(format!("/nvm/versions/node/{name}")),
    }
}

pub fn entry(name: &str, label: Option<&'static str>, packages: Vec<GlobalPackage>) -> Entry {
    Entry {
        version: version(name),
        label,
        packages,
        node: None,
        eol: None,
        size: None,
    }
}

/// Writes a file, creating its parent folders.
pub fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
