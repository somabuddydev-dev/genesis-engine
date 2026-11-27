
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

    /// World-space position [x, y, z], in scene units.
    pub position: [f32; 3],

    /// Rotation as Euler angles [x, y, z], applied in XYZ order.
    ///
    /// Per the Genesis Engine v0.4 specification, these values
    /// are in DEGREES, not radians.
    ///
    /// Convert degrees to radians before using trigonometric
    /// functions or quaternion constructors that expect radians.
    #[serde(default = "default_rotation")]
    pub rotation: [f32; 3],

    /// Non-uniform scale [x, y, z].
    ///
    /// Each component must be strictly positive, as enforced
    /// by the JSON schema and semantic validation.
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

    /// For a directional light, the direction the light travels in.
    ///
    /// Semantic validation normalizes this vector to unit length
    /// in place. Therefore, the SceneObject returned from
    /// validate_scene_json may contain a normalized direction
    /// different from the original JSON value.
    ///
    /// Preserve the original JSON separately if exact input
    /// round-tripping or prompt/data traceability is required.
    #[serde(default)]
    pub direction: Option<[f32; 3]>,
}

fn default_rotation() -> [f32; 3] {
    [0.0, 0.0, 0.0]
}

fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}
