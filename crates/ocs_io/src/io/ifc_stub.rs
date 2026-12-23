//! The `mobile` build's stand-in for [`super::ifc`].
//!
//! IFC is a whole schema (2×3, 4, 4×3), a STEP physical-file reader and a mesh
//! tessellator; together they are the second largest thing in the wasm after
//! the geometry kernel. A phone opens 2D drawings, so the parser is left out
//! and this module keeps the types the rest of the tree names, so nothing else
//! needs a `cfg`. Every entry point that would parse says what is missing
//! instead of returning an empty model, which would look like a corrupt file.

use crate::display::mesh_model::MeshModel;

/// One element of an imported model.
#[derive(Clone, Debug)]
pub struct IfcElement {
    pub guid: String,
    pub name: String,
    pub type_name: String,
    pub storey: String,
    /// (property set, property name, value)
    pub props: Vec<(String, String, String)>,
}

/// One imported mesh plus the GUID that links it to the element list.
#[derive(Clone, Debug)]
pub struct IfcMeshOut {
    pub mesh: MeshModel,
    pub guid: String,
    pub class: String,
    pub element_id: u64,
    pub params: Option<IfcExtrusionParams>,
    /// Feature edges computed on the worker thread.
    pub edges: (Vec<[f32; 3]>, Vec<[f32; 3]>),
}

// The record types are the drawing model's (`ocs_model::ifc`): the scene
// keeps them per element, and the renderer does not use the file code.
pub use ocs_model::ifc::{IfcElementRecord, IfcExtrusionParams, IfcProfile, IfcSelectLevel, IfcTreeNode};

/// Result of parsing an IFC file.
#[derive(Clone, Debug)]
pub struct IfcImportResult {
    pub schema: String,
    pub meshes: Vec<IfcMeshOut>,
    pub elements: Vec<IfcElement>,
    pub warnings: Vec<String>,
    pub records: Vec<IfcElementRecord>,
    pub tree: Vec<IfcTreeNode>,
}

/// The message every entry point gives.
const UNAVAILABLE: &str =
    "IFC import is not available in this build. Open the model in the desktop app.";

impl IfcImportResult {
    /// Kept with the real signature: the import path calls it, and on a phone
    /// it fails with the explanation above.
    pub fn parse_ifc_with_progress(
        _bytes: &[u8],
        _progress: Option<&crate::io::OpenProgressState>,
    ) -> Result<Self, String> {
        Err(UNAVAILABLE.to_string())
    }
}

pub fn parse_ifc(_bytes: &[u8]) -> Result<IfcImportResult, String> {
    Err(UNAVAILABLE.to_string())
}

pub fn properties_csv_string(_bytes: &[u8]) -> Result<String, String> {
    Err(UNAVAILABLE.to_string())
}

/// Parametric rebuild needs the extrusion pipeline, so it cannot run here.
pub fn rebuild_extrusion(
    _params: &IfcExtrusionParams,
    _name: &str,
    _color: [f32; 4],
    _scale: f64,
) -> Option<MeshModel> {
    None
}
