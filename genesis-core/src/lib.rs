
pub mod assets;
pub mod errors;
pub mod scene;
pub mod validation;

pub use assets::validate_asset_path;
pub use errors::{GenesisError, GenesisResult};
pub use scene::{LightType, ObjectType, Scene, SceneFile, SceneObject};
pub use validation::{
    validate_scene_json,
    validate_scene_with_assets,
    SceneAssetReport,
    ValidationReport,
};
