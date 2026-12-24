
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use jsonschema::{Draft, JSONSchema};
use serde_json::Value;

use crate::assets::validate_asset_path;
use crate::errors::{GenesisError, GenesisResult};
use crate::scene::{ObjectType, SceneFile};

const CURRENT_MAJOR: u64 = 0;
const CURRENT_MINOR: u64 = 4;

pub struct ValidationReport {
    pub scene: SceneFile,
    pub warnings: Vec<String>,
}

/// A validated scene together with its verified, canonical asset paths.
/// Keys are scene object IDs.
pub struct SceneAssetReport {
    pub validation: ValidationReport,
    pub resolved_assets: HashMap<String, PathBuf>,
}

/// Validates JSON, schema rules, and scene semantics.
pub fn validate_scene_json(input: &str) -> GenesisResult<ValidationReport> {
    let root: Value = serde_json::from_str(input)?;

    let root_object = root.as_object().ok_or_else(|| {
        GenesisError::Schema("Root JSON value must be an object".into())
    })?;

    let version = root_object
        .get("schema_version")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            GenesisError::InvalidVersion(
                "Missing or invalid schema_version".into()
            )
        })?;

    let (major, minor) = parse_version(version)?;

    if major != CURRENT_MAJOR {
        return Err(GenesisError::IncompatibleVersion(
            version.to_string()
        ));
    }

    let mut warnings = Vec::new();

    if minor > CURRENT_MINOR {
        warnings.push(format!(
            "Scene schema version {version} is newer than supported version 0.4"
        ));
    }

    for key in root_object.keys() {
        if key != "schema_version" && key != "scene" {
            warnings.push(format!(
                "Unknown root metadata field '{key}' was ignored"
            ));
        }
    }

    let schema_json: Value =
        serde_json::from_str(include_str!("../schemas/schema_v0.4.json"))?;

    let compiled_schema = JSONSchema::options()
        .with_draft(Draft::Draft7)
        .compile(&schema_json)
        .map_err(|error| {
            GenesisError::Schema(format!(
                "Could not compile Genesis schema: {error}"
            ))
        })?;

    if let Err(errors) = compiled_schema.validate(&root) {
        let messages: Vec<String> =
            errors.map(|error| error.to_string()).collect();

        return Err(GenesisError::Schema(messages.join("; ")));
    }

    let mut scene_file: SceneFile = serde_json::from_value(root)?;

    validate_semantics(&mut scene_file)?;

    Ok(ValidationReport {
        scene: scene_file,
        warnings,
    })
}

/// Validates a scene and verifies every referenced model asset.
/// Returns canonical asset paths keyed by object ID.
pub fn validate_scene_with_assets(
    input: &str,
    project_root: &Path,
) -> GenesisResult<SceneAssetReport> {
    let validation = validate_scene_json(input)?;
    let mut resolved_assets = HashMap::new();

    for object in &validation.scene.scene.objects {
        if object.object_type == ObjectType::Light {
            continue;
        }

        let model_path = object.model.as_deref().ok_or_else(|| {
            GenesisError::InvalidObject {
                object_id: object.id.clone(),
                reason: "Geometry object is missing its model path".into(),
            }
        })?;

        let resolved_path = validate_asset_path(project_root, model_path)?;

        resolved_assets.insert(object.id.clone(), resolved_path);
    }

    Ok(SceneAssetReport {
        validation,
        resolved_assets,
    })
}

fn parse_version(version: &str) -> GenesisResult<(u64, u64)> {
    let mut parts = version.split('.');

    let major = parts
        .next()
        .and_then(|part| part.parse::<u64>().ok());

    let minor = parts
        .next()
        .and_then(|part| part.parse::<u64>().ok());

    match (major, minor, parts.next()) {
        (Some(major), Some(minor), None) => Ok((major, minor)),
        _ => Err(GenesisError::InvalidVersion(version.to_string())),
    }
}

fn validate_semantics(scene_file: &mut SceneFile) -> GenesisResult<()> {
    let mut ids = HashSet::new();

    for object in &mut scene_file.scene.objects {
        if !ids.insert(object.id.clone()) {
            return Err(GenesisError::DuplicateId(object.id.clone()));
        }

        let id = object.id.clone();

        let vectors = [
            object.position,
            object.rotation,
            object.scale,
        ];

        if vectors.iter().flatten().any(|value| !value.is_finite()) {
            return Err(GenesisError::InvalidObject {
                object_id: id.clone(),
                reason: "Numeric vectors must contain finite values".into(),
            });
        }

        if object.scale.iter().any(|value| *value <= 0.0) {
            return Err(GenesisError::InvalidObject {
                object_id: id.clone(),
                reason: "Scale values must be greater than zero".into(),
            });
        }

        if let Some(intensity) = object.intensity {
            if !intensity.is_finite() {
                return Err(GenesisError::InvalidObject {
                    object_id: id.clone(),
                    reason: "Light intensity must be finite".into(),
                });
            }
        }

        if let Some(color) = object.color {
            if color.iter().any(|value| !value.is_finite()) {
                return Err(GenesisError::InvalidObject {
                    object_id: id.clone(),
                    reason: "Light color values must be finite".into(),
                });
            }
        }

        if object.object_type == ObjectType::Light {
            if let Some(direction) = object.direction.as_mut() {
                if direction.iter().any(|value| !value.is_finite()) {
                    return Err(GenesisError::InvalidObject {
                        object_id: id.clone(),
                        reason: "Light direction must be finite".into(),
                    });
                }

                let length_squared: f64 = direction
                    .iter()
                    .map(|value| {
                        let value = *value as f64;
                        value * value
                    })
                    .sum();

                let length = length_squared.sqrt();

                if !length.is_finite() || length == 0.0 {
                    return Err(GenesisError::InvalidObject {
                        object_id: id.clone(),
                        reason: "Directional light direction must be non-zero and finite".into(),
                    });
                }

                for component in direction.iter_mut() {
                    *component = ((*component as f64) / length) as f32;
                }
            }
        }
    }

    Ok(())
}
