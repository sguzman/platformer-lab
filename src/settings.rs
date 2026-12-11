//! Local prototype audio preferences, isolated from other projects.
use std::{
    fs,
    path::{Path, PathBuf},
};
const DEFAULT: [u8; 3] = [60, 25, 70];
fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("PL_SETTINGS_PATH") {
        return Some(p.into());
    }
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))?;
    Some(root.join("platformer-lab/audio-levels"))
}
fn parse(s: &str) -> Option<[u8; 3]> {
    let mut parts = s.split_whitespace();
    let mut levels = [0; 3];
    for n in &mut levels {
        *n = parts.next()?.parse().ok()?;
        if *n > 100 {
            return None;
        }
    }
    if parts.next().is_some() {
        return None;
    }
    Some(levels)
}
pub fn load() -> [u8; 3] {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| parse(&s))
        .unwrap_or(DEFAULT)
}
fn write(p: &Path, levels: [u8; 3]) -> std::io::Result<()> {
    if let Some(parent) = p.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, format!("{} {} {}\n", levels[0], levels[1], levels[2]))?;
    fs::rename(tmp, p)
}
pub fn save(levels: [u8; 3]) {
    if let Some(p) = path()
        && let Err(e) = write(&p, levels)
    {
        eprintln!("settings: {e}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validated_settings() {
        assert_eq!(parse("0 25 100\n"), Some([0, 25, 100]));
        for s in ["", "1 2", "1 2 3 4", "101 0 0", "-1 0 0", "x 0 0"] {
            assert_eq!(parse(s), None);
        }
    }
}
