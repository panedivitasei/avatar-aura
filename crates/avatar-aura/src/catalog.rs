// The clip list: the recomp's three stock animations by file, then every animation in the asset pack.

use std::path::{Path, PathBuf};

use anyhow::Context;
use avatar_bake::manifest::category;
use avatar_formats::animation::load_option;
use avatar_formats::Animation;
use serde::{Deserialize, Serialize};

use crate::paths;

/// Clip name and the AvatarEditorRecomp file it is read from.
pub const RECOMP_CLIPS: [(&str, &str); 3] = [
    ("Cheer", "Cheer.AvatarAnimation"),
    ("Idle", "Look.AvatarAnimation"),
    ("Salute", "Salute.AvatarAnimation"),
];

/// Thumbnail file name for a clip, `clip_<safe name>.png`.
pub fn clip_thumb(name: &str) -> String {
    format!("clip_{}.png", paths::safe_name(name))
}

/// Thumbnail file name for an expression id such as `mouth:3`.
pub fn expression_thumb(id: &str) -> String {
    format!("{}.png", paths::safe_name(id))
}

/// Where a clip comes from: a pack animation by name or an `.AvatarAnimation` file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClipSource {
    Pack,
    File(PathBuf),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClipEntry {
    pub name: String,
    pub fps: f64,
    pub frames: u32,
    pub thumb: String,
    pub source: ClipSource,
}

impl ClipEntry {
    fn new(name: String, fps: f64, frames: u32, source: ClipSource) -> Self {
        ClipEntry {
            thumb: clip_thumb(&name),
            name,
            fps,
            frames,
            source,
        }
    }
}

/// The recomp clip files present in `recomp_assets`, in table order.
pub fn recomp_clip_files(recomp_assets: &Path) -> Vec<(String, PathBuf)> {
    if recomp_assets.as_os_str().is_empty() {
        return Vec::new();
    }
    RECOMP_CLIPS
        .iter()
        .map(|(name, file)| (name.to_string(), recomp_assets.join(file)))
        .filter(|(_, path)| path.is_file())
        .collect()
}

fn header(bytes: &[u8]) -> Option<(f64, u32)> {
    let anim = Animation::load(bytes, load_option::NONE).ok().flatten()?;
    Some((f64::from(anim.frames_per_second), anim.frame_count))
}

/// Reads the pack once to list its animations after the recomp clips.
pub fn clip_list(recomp_assets: &Path, pack: &Path) -> anyhow::Result<Vec<ClipEntry>> {
    let mut clips: Vec<ClipEntry> = recomp_clip_files(recomp_assets)
        .into_iter()
        .map(|(name, path)| {
            let (fps, frames) = std::fs::read(&path)
                .ok()
                .and_then(|b| header(&b))
                .unwrap_or((30.0, 0));
            ClipEntry::new(name, fps, frames, ClipSource::File(path))
        })
        .collect();
    let data = std::fs::read(pack).with_context(|| format!("reading {}", pack.display()))?;
    let pack = avatar_formats::AssetPack::load(data).with_context(|| format!("parsing {}", pack.display()))?;
    for (i, info) in pack.asset_infos().iter().enumerate() {
        if info.categories & category::ANIMATION == 0 {
            continue;
        }
        let name = pack.asset_name_by_index(i);
        if name.is_empty() || clips.iter().any(|c| c.name == name) {
            continue;
        }
        let Some((fps, frames)) = pack.asset_data_by_index(i).and_then(header) else {
            continue;
        };
        clips.push(ClipEntry::new(name, fps, frames, ClipSource::Pack));
    }
    Ok(clips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_the_default_pack() {
        let packs = paths::default_packs();
        let pack = paths::expand(&packs).join(paths::PACK_TOC);
        if !pack.is_file() {
            return;
        }
        let recomp = paths::expand(&paths::default_recomp_assets(&packs));
        let clips = clip_list(&recomp, &pack).unwrap();
        assert!(clips.iter().any(|c| c.name == "Animation Generic Stand 1" && c.frames > 0));
        assert_eq!(expression_thumb("brows:2"), "brows2.png");
    }
}
