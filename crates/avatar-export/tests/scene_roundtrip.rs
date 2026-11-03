// The golden avatar.json parses into the scene types and survives a round trip.

use std::path::PathBuf;

use avatar_export::scene::{Joint, Scene, Skeleton};

fn fixtures() -> Option<PathBuf> {
    let root = std::env::var("AVATAR_AURA_FIXTURES")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Users\edward\Documents\ReXGlue\avatar-aura-rust-fixtures"));
    root.is_dir().then_some(root)
}

#[test]
fn golden_avatar_json_round_trips() {
    let Some(root) = fixtures() else {
        eprintln!("fixtures missing, skipped");
        return;
    };
    let text = std::fs::read_to_string(root.join("golden/avatar/avatar.json")).unwrap();
    let scene = Scene::from_json(&text).unwrap();
    assert_eq!(scene.format, avatar_export::scene::FORMAT);
    assert_eq!(scene.skeleton.joints.len(), 71);
    assert_eq!(scene.meshes[0].vertex_count, 1137);
    assert_eq!(scene.meshes[0].positions.len(), 3411);
    assert_eq!(scene.animations.len(), 44);
    let again = Scene::from_json(&scene.to_json().unwrap()).unwrap();
    assert_eq!(scene, again);
}

#[test]
fn prop_skeleton_parses_without_version_bind_world_or_scale() {
    let skeleton: Skeleton = serde_json::from_str(
        r#"{"joints":[{"name":"prop_joint_0","parent":-1,"rest_world":[0,0,0],"rest_world_rot":[0,0,0,1],"rest_local":[0,0,0]}]}"#,
    )
    .unwrap();
    assert_eq!(skeleton.version, 0);
    let joint: &Joint = &skeleton.joints[0];
    assert_eq!(joint.bind_world, [0.0; 3]);
    assert_eq!(joint.scale, [1.0; 3]);
}
