
use std::fs;

use genesis_core::validate_asset_path;
use tempfile::tempdir;

#[test]
fn accepts_valid_glb_asset() {
    let project = tempdir().unwrap();
    let models = project.path().join("assets/models");

    fs::create_dir_all(&models).unwrap();
    fs::write(models.join("ground.glb"), b"test model").unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/ground.glb",
    );

    assert!(result.is_ok());
}

#[test]
fn rejects_path_outside_assets_directory() {
    let project = tempdir().unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/textures/ground.glb",
    );

    assert!(result.is_err());
}

#[test]
fn rejects_parent_directory_traversal() {
    let project = tempdir().unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/../../secret.glb",
    );

    assert!(result.is_err());
}

#[test]
fn rejects_non_glb_file() {
    let project = tempdir().unwrap();
    let models = project.path().join("assets/models");

    fs::create_dir_all(&models).unwrap();
    fs::write(models.join("ground.obj"), b"test model").unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/ground.obj",
    );

    assert!(result.is_err());
}

#[test]
fn rejects_missing_asset() {
    let project = tempdir().unwrap();
    let models = project.path().join("assets/models");

    fs::create_dir_all(&models).unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/missing.glb",
    );

    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn rejects_symlink_escape_from_models_directory() {
    use std::os::unix::fs::symlink;

    let project = tempdir().unwrap();
    let outside = tempdir().unwrap();

    let models = project.path().join("assets/models");
    fs::create_dir_all(&models).unwrap();

    let outside_model = outside.path().join("outside.glb");
    fs::write(&outside_model, b"outside model").unwrap();

    symlink(&outside_model, models.join("escape.glb")).unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/escape.glb",
    );

    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn rejects_models_directory_symlink_escape() {
    use std::os::unix::fs::symlink;

    let project = tempdir().unwrap();
    let outside = tempdir().unwrap();

    let assets = project.path().join("assets");
    fs::create_dir_all(&assets).unwrap();

    fs::write(outside.path().join("outside.glb"), b"outside model").unwrap();

    symlink(
        outside.path(),
        assets.join("models"),
    ).unwrap();

    let result = validate_asset_path(
        project.path(),
        "assets/models/outside.glb",
    );

    assert!(result.is_err());
}
