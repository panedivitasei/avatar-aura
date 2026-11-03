// Persisted UI state: last paths, export formats and window size, as TOML in the user config folder.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormatFlags {
    pub glb: bool,
    pub obj: bool,
    pub dae: bool,
    pub smd: bool,
}

impl Default for FormatFlags {
    fn default() -> Self {
        Self {
            glb: true,
            obj: false,
            dae: false,
            smd: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub manifest: String,
    /// Folder holding AvatarAssetPack.toc and AvatarAssetPackLegacyV1.toc; older files stored the main TOC itself.
    #[serde(alias = "pack")]
    pub packs: String,
    pub closet: String,
    /// The AvatarEditorRecomp assets folder, read for the stock clips.
    pub recomp_assets: String,
    pub output: String,
    pub import_closet: String,
    /// Picked per import, never remembered.
    #[serde(skip)]
    pub icon_path: String,
    pub formats: FormatFlags,
    pub window: Option<[f32; 2]>,
    /// `import` or `export`.
    pub tab: String,
    /// Off pairs each body clip with the face animation of the same name; on selects them separately.
    pub split_animations: bool,
}

impl Settings {
    pub fn path() -> PathBuf {
        paths::config_dir().join("settings.toml")
    }

    /// Stored settings with empty paths filled from the userdata defaults.
    pub fn load() -> Self {
        let mut s: Settings = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|t| toml::from_str(t.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        s.fill_defaults();
        s
    }

    pub fn fill_defaults(&mut self) {
        // A remembered path that is gone falls back to the default instead of failing the load.
        for field in [
            &mut self.manifest,
            &mut self.packs,
            &mut self.closet,
            &mut self.recomp_assets,
            &mut self.import_closet,
        ] {
            if !field.is_empty() && !paths::expand(field).exists() {
                field.clear();
            }
        }
        if self.manifest.is_empty() {
            self.manifest = paths::default_manifest();
        }
        let packs = paths::expand(&self.packs);
        if packs.is_file() {
            self.packs = packs.parent().map(|p| p.display().to_string()).unwrap_or_default();
        }
        if self.recomp_assets.is_empty() {
            self.recomp_assets = paths::default_recomp_assets(&self.packs);
        }
        let recomp = paths::expand(&self.recomp_assets);
        if self.packs.is_empty() {
            self.packs = [recomp.join(paths::AE_PACK_DIR), recomp.clone()]
                .into_iter()
                .find(|d| d.join(paths::PACK_TOC).is_file())
                .map(|d| d.display().to_string())
                .unwrap_or_else(paths::default_packs);
        }
        if self.closet.is_empty() {
            let closet = recomp.join("closet");
            self.closet = if closet.is_dir() { closet.display().to_string() } else { paths::default_closet() };
        }
        if self.import_closet.is_empty() {
            self.import_closet = paths::default_closet();
        }
    }

    /// The main pack TOC inside the packs folder.
    pub fn pack_toc(&self) -> PathBuf {
        paths::expand(&self.packs).join(paths::PACK_TOC)
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_toml() {
        let s = Settings {
            output: "C:/out".into(),
            window: Some([1280.0, 850.0]),
            ..Settings::default()
        };
        let text = toml::to_string_pretty(&s).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back, s);
        assert!(back.formats.glb && !back.formats.obj);
    }
}
