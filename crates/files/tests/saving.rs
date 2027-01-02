//! Checks which files may be replaced.
#![allow(clippy::unwrap_used)]

use std::{fs, ops::ControlFlow, path::Path};

use image::DynamicImage;
use wordportrait_core::{AnimationConfig, Font, RenderConfig, Rendered, render};
use wordportrait_files::save_artwork;

fn save(path: &Path) -> anyhow::Result<()> {
    let (photo, config, font) =
        (DynamicImage::new_luma8(20, 20), RenderConfig::default(), Font::default());
    let artwork = render(&photo, &config, &font, &mut ()).unwrap();
    let rendered = Rendered { artwork: &artwork, photo: &photo, config: &config, font: &font };

    save_artwork(path, rendered, &AnimationConfig::default(), &|_| ControlFlow::Continue(()))
}

#[test]
fn read_only_files_are_kept() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.png");
    fs::write(&path, "original").unwrap();
    save(&path).unwrap();

    fs::write(&path, "original").unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();

    assert!(format!("{:#}", save(&path).unwrap_err()).contains("read-only"));
    assert_eq!(fs::read(&path).unwrap(), b"original");
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_kept() {
    let folder = tempfile::tempdir().unwrap();
    let (target, link) = (folder.path().join("target.png"), folder.path().join("link.png"));
    fs::write(&target, "original").unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();

    assert!(format!("{:#}", save(&link).unwrap_err()).contains("regular file"));
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read(&target).unwrap(), b"original");
}
