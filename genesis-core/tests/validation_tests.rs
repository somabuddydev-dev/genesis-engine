
use genesis_core::validate_scene_json;

const VALID_SCENE: &str = r#"
{
    "schema_version": "0.4",
    "scene": {
        "name": "Test Scene",
        "objects": [
            {
                "id": "ground_01",
                "type": "ground",
                "model": "assets/models/ground.glb",
                "position": [0.0, 0.0, 0.0]
            }
        ]
    }
}
"#;

#[test]
fn accepts_valid_scene() {
    let result = validate_scene_json(VALID_SCENE);
    assert!(result.is_ok());
}

#[test]
fn accepts_harbor_outpost_example() {
    let scene = include_str!("../examples/scenes/harbor_outpost.json");

    let report = validate_scene_json(scene).unwrap();

    assert_eq!(report.scene.schema_version, "0.4");
    assert_eq!(report.scene.scene.objects.len(), 6);
}

#[test]
fn rejects_duplicate_object_ids() {
    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Duplicate Test",
            "objects": [
                {
                    "id": "building_01",
                    "type": "building",
                    "model": "assets/models/building.glb",
                    "position": [0.0, 0.0, 0.0]
                },
                {
                    "id": "building_01",
                    "type": "building",
                    "model": "assets/models/building.glb",
                    "position": [2.0, 0.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_json(scene);
    assert!(result.is_err());
}

#[test]
fn rejects_incompatible_schema_version() {
    let scene = r#"
    {
        "schema_version": "1.0",
        "scene": {
            "name": "Version Test",
            "objects": []
        }
    }
    "#;

    let result = validate_scene_json(scene);
    assert!(result.is_err());
}

#[test]
fn rejects_geometry_without_model() {
    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Missing Model Test",
            "objects": [
                {
                    "id": "building_01",
                    "type": "building",
                    "position": [0.0, 0.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_json(scene);
    assert!(result.is_err());
}

#[test]
fn rejects_light_without_required_fields() {
    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Missing Light Fields",
            "objects": [
                {
                    "id": "sun",
                    "type": "light",
                    "position": [0.0, 5.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_json(scene);
    assert!(result.is_err());
}

#[test]
fn normalizes_directional_light_vector() {
    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Light Test",
            "objects": [
                {
                    "id": "sun",
                    "type": "light",
                    "light_type": "directional",
                    "color": [1.0, 1.0, 1.0],
                    "intensity": 1.0,
                    "direction": [0.0, -10.0, 0.0],
                    "position": [0.0, 5.0, 0.0]
                }
            ]
        }
    }
    "#;

    let report = validate_scene_json(scene).unwrap();
    let direction = report.scene.scene.objects[0]
        .direction
        .unwrap();

    assert!((direction[0] - 0.0).abs() < 0.0001);
    assert!((direction[1] - -1.0).abs() < 0.0001);
    assert!((direction[2] - 0.0).abs() < 0.0001);
}

#[test]
fn validates_scene_with_existing_assets() {
    use std::fs;
    use genesis_core::validate_scene_with_assets;
    use tempfile::tempdir;

    let project = tempdir().unwrap();
    let models = project.path().join("assets/models");

    fs::create_dir_all(&models).unwrap();
    fs::write(models.join("ground.glb"), b"test model").unwrap();

    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Asset Integration Test",
            "objects": [
                {
                    "id": "ground_01",
                    "type": "ground",
                    "model": "assets/models/ground.glb",
                    "position": [0.0, 0.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_with_assets(scene, project.path());

    assert!(result.is_ok());

    let report = result.unwrap();
    assert!(report.resolved_assets.contains_key("ground_01"));
}

#[test]
fn rejects_scene_with_missing_asset() {
    use std::fs;
    use genesis_core::validate_scene_with_assets;
    use tempfile::tempdir;

    let project = tempdir().unwrap();
    fs::create_dir_all(project.path().join("assets/models")).unwrap();

    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Missing Asset Integration Test",
            "objects": [
                {
                    "id": "ground_01",
                    "type": "ground",
                    "model": "assets/models/missing.glb",
                    "position": [0.0, 0.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_with_assets(scene, project.path());

    assert!(result.is_err());
}

#[test]
fn validates_light_without_model_asset() {
    use std::fs;
    use genesis_core::validate_scene_with_assets;
    use tempfile::tempdir;

    let project = tempdir().unwrap();
    fs::create_dir_all(project.path().join("assets/models")).unwrap();

    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Light Only Test",
            "objects": [
                {
                    "id": "sun",
                    "type": "light",
                    "light_type": "directional",
                    "color": [1.0, 1.0, 1.0],
                    "intensity": 1.0,
                    "direction": [0.0, -1.0, 0.0],
                    "position": [0.0, 5.0, 0.0]
                }
            ]
        }
    }
    "#;

    let report =
        validate_scene_with_assets(scene, project.path()).unwrap();

    assert!(report.resolved_assets.is_empty());
}

#[test]
fn rejects_point_light_with_direction() {
    let scene = r#"
    {
        "schema_version": "0.4",
        "scene": {
            "name": "Invalid Point Light",
            "objects": [
                {
                    "id": "lamp",
                    "type": "light",
                    "light_type": "point",
                    "color": [1.0, 1.0, 1.0],
                    "intensity": 1.0,
                    "direction": [0.0, -1.0, 0.0],
                    "position": [0.0, 5.0, 0.0]
                }
            ]
        }
    }
    "#;

    let result = validate_scene_json(scene);
    assert!(result.is_err());
}
