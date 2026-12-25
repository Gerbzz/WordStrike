//! Upstream WordCraft Flatpak update manifest test intentionally omitted in WordStrike:
//! upstream `packaging/` files and ArtCraft auto-update channels are excluded.

#[test]
fn wordstrike_excludes_upstream_flatpak_update_manifests() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(!root.join("packaging/linux/flatpak/ai.storyteller.wordcraft.yml").exists());
    assert!(!root.join("packaging/linux/flatpak/ai.storyteller.wordcraft.bundle.yml").exists());
}
