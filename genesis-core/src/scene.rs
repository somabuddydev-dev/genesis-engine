
use serde::{Deserialize, Serialize};

/// Root document for a Genesis Engine scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneFile {
    pub schema_version: String,
    pub scene: Scene,
}

/// Scene metadata and its objects.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub name: String,

    #[serde(default)]
    pub prompt: Option<String>,

    pub objects: Vec<SceneObject>,
}

/// Supported scene object categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ObjectType {
    Ground,
    Building,
    Vehicle,
    Prop,
    Light,
}

/// Supported light types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LightType {
    Directional,
    Point,
}

/// A single object in a Genesis Engine scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneObject {
    pub id: String,

    #[serde(rename = "type")]
    pub object_type: ObjectType,

    #[serde(default)]
    pub model: Option<String>,

    pub position: [f32; 3],

    #[serde(default = "default_rotation")]
    pub rotation: [f32; 3],

    #[serde(default = "default_scale")]
    pub scale: [f32; 3],

    #[serde(default)]
    pub prompt: Option<String>,

    #[serde(default)]
    pub light_type: Option<LightType>,

    #[serde(default)]
    pub color: Option<[f32; 3]>,

    #[serde(default)]
    pub intensity: Option<f32>,

    #[serde(default)]
    pub direction: Option<[f32; 3]>,
}

fn default_rotation() -> [f32; 3] {
    [0.0, 0.0, 0.0]
}

fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}
