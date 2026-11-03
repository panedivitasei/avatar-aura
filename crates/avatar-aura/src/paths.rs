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

/// The pack folder the installed recomps read, then the installed AE's `avatarpack`, its assets and the exe folder.
fn asset_roots() -> Vec<PathBuf> {
    let recomp = recomp_install_assets();
    recomp_paths("avatar_asset_pack_dir")
        .into_iter()
        .chain([recomp.join(AE_PACK_DIR), recomp, exe_dir()])
        .collect()
}

/// The installed AE's `assets`, where JMinstaller puts the recomp's game files.
fn recomp_install_assets() -> PathBuf {
    install_dir("avatar-editor", "Avatar Editor").join("assets")
}

/// The recomps JMinstaller sets up: product id, default folder under `Documents/JMstudios`, config file.
const RECOMPS: [(&str, &str, &str); 2] = [
    ("avatar-editor", "Avatar Editor", "avatareditor.toml"),
    ("cc2", "Crash Course 2", "crashcourse2.toml"),
];

/// The install folder from the product's uninstall entry, else its default under `Documents/JMstudios`.
fn install_dir(product: &str, folder: &str) -> PathBuf {
    install_location(product).unwrap_or_else(|| jmstudios_dir().join(folder))
}

/// A path setting from each installed recomp's config, Avatar Editor first.
fn recomp_paths(key: &str) -> Vec<PathBuf> {
    RECOMPS
        .iter()
        .filter_map(|(product, folder, config)| {
            let dir = install_dir(product, folder);
            let text = std::fs::read_to_string(dir.join(config)).ok()?;
            let table: toml::Table = toml::from_str(text.trim_start_matches('\u{feff}')).ok()?;
            let value = table.get(key)?.as_str().filter(|v| !v.trim().is_empty())?;
            Some(dir.join(expand(&value.replace('/', std::path::MAIN_SEPARATOR_STR))))
        })
        .collect()
}

/// `InstallLocation` from JMinstaller's uninstall entry for the product.
#[cfg(windows)]
#[allow(unsafe_code)]
fn install_location(product: &str) -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(&format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\JMstudios.{product}"));
    let name = wide("InstallLocation");
    let mut buf = [0u16; 1024];
    let mut len = std::mem::size_of_val(&buf) as u32;
    // SAFETY: both names are NUL-terminated and `len` is the byte size of `buf`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    let chars = (len as usize / 2).saturating_sub(1);
    (status == 0 && chars > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..chars])))
}

#[cfg(not(windows))]
fn install_location(_: &str) -> Option<PathBuf> {
    None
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

/// The saved avatar: the recomps' avatar folder, `userdata/Avatar/Manifest`, or `userdata/avatar` or `avatars` for dev builds.
pub fn default_manifest() -> String {
    recomp_paths("avatar_data_dir")
        .into_iter()
        .chain(avatar_dirs("Manifest", &["avatar", "avatars"]))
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

/// The closet the recomps read, else the shared `userdata/Avatar/Closet`, made on the first import.
pub fn default_closet() -> String {
    let shared = userdata().join("Avatar").join("Closet");
    recomp_paths("avatar_closet_dir")
        .into_iter()
        .find(|p| p.is_dir())
        .unwrap_or(shared)
        .display()
        .to_string()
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
