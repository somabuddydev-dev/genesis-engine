
use std::path::{Component, Path, PathBuf};

use crate::errors::{GenesisError, GenesisResult};

/// Resolves a model path and verifies that it stays inside
/// the project's approved assets/models directory.
pub fn validate_asset_path(
    project_root: &Path,
    model_path: &str,
) -> GenesisResult<PathBuf> {
    let relative_path = Path::new(model_path);

    // Only project-relative paths are allowed.
    if relative_path.is_absolute()
        || relative_path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir
                    | Component::RootDir
                    | Component::Prefix(_)
            )
        })
    {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "Absolute paths and parent-directory traversal are forbidden".into(),
        });
    }

    // Require the approved asset directory.
    if !model_path.starts_with("assets/models/") {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "Models must be inside assets/models/".into(),
        });
    }

    // Require the GLB extension.
    if relative_path.extension().and_then(|ext| ext.to_str()) != Some("glb") {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "Only .glb model files are supported".into(),
        });
    }

    let canonical_project = project_root.canonicalize()?;

    let assets_root = canonical_project.join("assets/models");

    let canonical_assets = assets_root.canonicalize().map_err(|_| {
        GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "The assets/models directory does not exist or cannot be resolved".into(),
        }
    })?;

    // Reject assets/models if the directory itself is a symlink
    // pointing outside the project.
    if !canonical_assets.starts_with(&canonical_project) {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "The assets/models directory resolves outside the project".into(),
        });
    }

    if !canonical_assets.is_dir() {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "The assets/models path is not a directory".into(),
        });
    }

    let candidate = canonical_project.join(relative_path);

    let canonical_candidate = candidate.canonicalize().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            GenesisError::MissingAsset(model_path.to_string())
        } else {
            GenesisError::InvalidAssetPath {
                path: model_path.to_string(),
                reason: format!("Could not resolve asset: {error}"),
            }
        }
    })?;

    // Reject files or nested symlinks that escape assets/models.
    if !canonical_candidate.starts_with(&canonical_assets) {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "Asset resolves outside assets/models/".into(),
        });
    }

    if !canonical_candidate.is_file() {
        return Err(GenesisError::InvalidAssetPath {
            path: model_path.to_string(),
            reason: "Asset path is not a regular file".into(),
        });
    }

    Ok(canonical_candidate)
}
