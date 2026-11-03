// Default locations from avatar_aura/paths.py: userdata, asset roots, closet, config and cache folders.

use std::path::{Path, PathBuf};

/// The recomp file whose presence marks an AvatarEditorRecomp assets folder.
pub const RECOMP_MARKER: &str = "Look.AvatarAnimation";
pub const PACK_TOC: &str = "AvatarAssetPack.toc";
pub const LEGACY_TOC: &str = "AvatarAssetPackLegacyV1.toc";
/// The folder inside the AE recomp's assets that holds the asset pack TOCs.
pub const AE_PACK_DIR: &str = "avatarpack";

/// Trims blanks and surrounding quotes, and expands a leading `~`.
pub fn expand(value: &str) -> PathBuf {
    let trimmed = value.trim().trim_matches('"');
    if let Some(rest) = trimmed.strip_prefix('~') {
        if let Some(home) = home_dir() {
            return home.join(rest.trim_start_matches(['/', std::path::MAIN_SEPARATOR]));
        }
    }
    PathBuf::from(trimmed)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// `Documents/JMstudios/userdata`, the user-data root every JMstudios title reads.
pub fn userdata() -> PathBuf {
    if let Some(configured) = std::env::var_os("AVATAR_AURA_USERDATA") {
        return expand(&configured.to_string_lossy());
    }
    let shared = jmstudios_dir().join("userdata");
    [exe_dir().join("userdata"), shared.clone()]
        .into_iter()
        .find(|c| c.is_dir())
        .unwrap_or(shared)
}

/// The installed layout (`Avatar/<sub>`) first, then the flat folder dev builds use.
fn avatar_dirs(installed: &str, flat: &[&str]) -> Vec<PathBuf> {
    let root = userdata();
    std::iter::once(root.join("Avatar").join(installed))
        .chain(flat.iter().map(|f| root.join(f)))
        .collect()
}

/// The installed AE's `avatarpack` folder first, then the recomp assets themselves and the exe folder.
fn asset_roots() -> Vec<PathBuf> {
    let recomp = recomp_install_assets();
    vec![recomp.join(AE_PACK_DIR), recomp, exe_dir()]
}

/// `Documents/JMstudios/Avatar Editor/assets`, where JMinstaller puts the recomp's game files.
fn recomp_install_assets() -> PathBuf {
    jmstudios_dir().join("Avatar Editor").join("assets")
}

/// The AvatarEditorRecomp assets folder: the install, else the packs folder when it carries the recomp files.
pub fn default_recomp_assets(packs: &str) -> String {
    [recomp_install_assets(), expand(packs)]
        .into_iter()
        .find(|d| d.join(RECOMP_MARKER).is_file())
        .map(|d| d.display().to_string())
        .unwrap_or_default()
}

/// `Documents/JMstudios`, the user-data tree every JMstudios recomp reads.
pub fn jmstudios_dir() -> PathBuf {
    home_dir().unwrap_or_default().join("Documents").join("JMstudios")
}

/// The saved avatar: `userdata/Avatar/Manifest` for installs, `userdata/avatar` or `avatars` for dev builds.
pub fn default_manifest() -> String {
    avatar_dirs("Manifest", &["avatar", "avatars"])
        .into_iter()
        .map(|d| d.join("avatar_manifest.bin"))
        .find(|m| m.is_file())
        .map(|m| m.display().to_string())
        .unwrap_or_default()
}

/// The first asset root holding the main pack TOC.
pub fn default_packs() -> String {
    asset_roots()
        .into_iter()
        .find(|r| r.join(PACK_TOC).is_file())
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

/// The shared `userdata/Avatar/Closet`, else a `closet` folder in an asset root; one with an index wins.
pub fn default_closet() -> String {
    let candidates: Vec<PathBuf> = std::iter::once(userdata().join("Avatar").join("Closet"))
        .chain(asset_roots().into_iter().map(|r| r.join("closet")))
        .collect();
    candidates
        .iter()
        .find(|p| p.join("closet_index.tsv").is_file())
        .or_else(|| candidates.iter().find(|p| p.is_dir()))
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

fn project() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("org", "ReXGlue", "Avatar Aura")
}

pub fn config_dir() -> PathBuf {
    project()
        .map(|p| p.config_dir().to_path_buf())
        .unwrap_or_else(|| exe_dir().join("config"))
}

pub fn cache_dir() -> PathBuf {
    project()
        .map(|p| p.cache_dir().to_path_buf())
        .unwrap_or_else(|| exe_dir().join("cache"))
}

/// SanitizeName's byte classification: letters, digits, `_` and `-` survive, blanks become `_`.
pub fn safe_name(value: &str) -> String {
    let out: String = value
        .chars()
        .filter_map(|c| match c {
            c if c.is_ascii_alphanumeric() || c == '_' || c == '-' => Some(c),
            ' ' => Some('_'),
            _ => None,
        })
        .collect();
    if out.is_empty() {
        "item".into()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_names_match_python() {
        assert_eq!(
            safe_name("Animation Generic Stand 1"),
            "Animation_Generic_Stand_1"
        );
        assert_eq!(safe_name("mouth:3"), "mouth3");
        assert_eq!(safe_name("::"), "item");
    }
}
