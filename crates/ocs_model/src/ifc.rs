//! The records an IFC import leaves behind, as plain data.
//!
//! The parser is the file code's (`ocs_io::io::ifc`, left out of the `mobile`
//! build); these types are what the drawing model and the scene keep per
//! element afterwards — the editable shape parameters, the semantic record
//! and the spatial tree — so they live here, where every crate can name them.

/// Which IFC hierarchy level a click selects in the IFC Model Tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IfcSelectLevel {
    /// The element leaf itself.
    Object,
    /// Its parent assembly (one level up).
    Assembly,
    /// The topmost assembly in its chain.
    TopAssembly,
    /// Every element in the element's storey.
    Storey,
}

/// Semantic shape parameters of an extrusion-based element, stored in
/// MILLIMETRES with world-space placement — the substrate for parametric
/// BIM editing: change a value, rebuild the mesh, no re-parse needed.
#[derive(Clone, Debug)]
pub struct IfcExtrusionParams {
    /// Element placement × solid position (linear part may rotate).
    pub world: glam::DMat4,
    /// Unit extrusion direction in world space.
    pub dir_world: [f64; 3],
    /// Extrusion length in millimetres.
    pub depth: f64,
    pub profile: IfcProfile,
    /// Resolved outline for arbitrary profiles (mm, position applied) —
    /// the rebuild source when dims are not parametric.
    pub outline: Option<Vec<Vec<[f64; 2]>>>,
}

/// Profile families whose dimensions are captured (and editable). `Points`
/// covers arbitrary outlines: only the extrusion depth stays editable.
#[derive(Clone, Debug)]
pub enum IfcProfile {
    Rectangle {
        x: f64,
        y: f64,
    },
    Circle {
        radius: f64,
    },
    CircleHollow {
        radius: f64,
        thickness: f64,
    },
    RectangleHollow {
        x: f64,
        y: f64,
        thickness: f64,
    },
    Trapezium {
        bottom: f64,
        top: f64,
        height: f64,
        offset: f64,
    },
    IShape {
        width: f64,
        depth: f64,
        web: f64,
        flange: f64,
    },
    LShape {
        depth: f64,
        width: f64,
        thickness: f64,
    },
    Points,
}

impl IfcProfile {
    /// Editable dimension rows (key, label, current mm value).
    pub fn editable_rows(&self, rows: &mut Vec<(&'static str, &'static str, f64)>) {
        match self {
            IfcProfile::Rectangle { x, y } => {
                rows.push(("xdim", "Profile width (X)", *x));
                rows.push(("ydim", "Profile height (Y)", *y));
            }
            IfcProfile::Circle { radius } => rows.push(("radius", "Profile radius", *radius)),
            IfcProfile::CircleHollow { radius, thickness } => {
                rows.push(("radius", "Profile radius", *radius));
                rows.push(("thickness", "Wall thickness", *thickness));
            }
            IfcProfile::RectangleHollow { x, y, thickness } => {
                rows.push(("xdim", "Profile width (X)", *x));
                rows.push(("ydim", "Profile height (Y)", *y));
                rows.push(("thickness", "Wall thickness", *thickness));
            }
            IfcProfile::Trapezium {
                bottom,
                top,
                height,
                offset,
            } => {
                rows.push(("bottom", "Bottom width", *bottom));
                rows.push(("top", "Top width", *top));
                rows.push(("pheight", "Profile height", *height));
                rows.push(("poffset", "Top offset", *offset));
            }
            IfcProfile::IShape {
                width,
                depth,
                web,
                flange,
            } => {
                rows.push(("iwidth", "Flange width", *width));
                rows.push(("idepth", "Section depth", *depth));
                rows.push(("web", "Web thickness", *web));
                rows.push(("flange", "Flange thickness", *flange));
            }
            IfcProfile::LShape {
                depth,
                width,
                thickness,
            } => {
                rows.push(("ldepth", "Leg depth", *depth));
                rows.push(("lwidth", "Leg width", *width));
                rows.push(("thickness", "Leg thickness", *thickness));
            }
            IfcProfile::Points => {}
        }
    }

    /// Apply one edited dimension; returns false for unknown keys.
    pub fn set(&mut self, key: &str, value: f64) -> bool {
        let positive = value > 0.0;
        match (key, self) {
            ("xdim", IfcProfile::Rectangle { x, .. } | IfcProfile::RectangleHollow { x, .. })
                if positive =>
            {
                *x = value
            }
            ("ydim", IfcProfile::Rectangle { y, .. } | IfcProfile::RectangleHollow { y, .. })
                if positive =>
            {
                *y = value
            }
            ("radius", IfcProfile::Circle { radius } | IfcProfile::CircleHollow { radius, .. })
                if positive =>
            {
                *radius = value
            }
            ("thickness", IfcProfile::CircleHollow { radius, thickness })
                if positive && value < *radius =>
            {
                *thickness = value
            }
            ("thickness", IfcProfile::RectangleHollow { x, y, thickness })
                if positive && value < x.min(*y) =>
            {
                *thickness = value
            }
            ("bottom", IfcProfile::Trapezium { bottom, .. }) if positive => *bottom = value,
            ("top", IfcProfile::Trapezium { top, .. }) if positive => *top = value,
            ("pheight", IfcProfile::Trapezium { height, .. }) if positive => *height = value,
            ("poffset", IfcProfile::Trapezium { offset, .. }) => *offset = value,
            ("iwidth", IfcProfile::IShape { width, .. }) if positive => *width = value,
            ("idepth", IfcProfile::IShape { depth, .. }) if positive => *depth = value,
            ("web", IfcProfile::IShape { web, .. }) if positive => *web = value,
            ("flange", IfcProfile::IShape { flange, .. }) if positive => *flange = value,
            ("ldepth", IfcProfile::LShape { depth, .. }) if positive => *depth = value,
            ("lwidth", IfcProfile::LShape { width, .. }) if positive => *width = value,
            ("thickness", IfcProfile::LShape { thickness, .. }) if positive => *thickness = value,
            _ => return false,
        }
        true
    }
}

impl IfcExtrusionParams {
    /// All editable rows: extrusion depth plus the profile dimensions.
    pub fn editable_rows(&self) -> Vec<(&'static str, &'static str, f64)> {
        let mut rows = vec![("depth", "Extrusion depth", self.depth)];
        self.profile.editable_rows(&mut rows);
        rows
    }

    /// Apply one edit; unknown keys or invalid values return false.
    pub fn set(&mut self, key: &str, value: f64) -> bool {
        if key == "depth" {
            if value <= 0.0 {
                return false;
            }
            self.depth = value;
            return true;
        }
        self.profile.set(key, value)
    }
}

/// Persisted semantic record of one imported element (mức 3 substrate).
#[derive(Clone, Debug)]
pub struct IfcElementRecord {
    pub guid: String,
    pub class: String,
    pub name: String,
    pub storey: String,
    /// Aggregation parent among elements (assembly chains) — drives
    /// hierarchical (first/leaf/last) selection.
    pub parent_guid: Option<String>,
    pub params: Option<IfcExtrusionParams>,
}

/// Node of the spatial model tree (Project → … → Storey → elements).
#[derive(Clone, Debug)]
pub struct IfcTreeNode {
    pub label: String,
    pub children: Vec<IfcTreeNode>,
    /// Set on element leaves: the IFC GlobalId used for click-to-select.
    pub leaf_guid: Option<String>,
}
