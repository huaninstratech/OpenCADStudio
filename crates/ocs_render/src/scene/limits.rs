use super::*;

impl Scene {
    fn model_limits(&self) -> Option<(glam::DVec2, glam::DVec2)> {
        let min = self.session.document.header.model_space_limits_min;
        let max = self.session.document.header.model_space_limits_max;
        Self::valid_limits(
            glam::DVec2::new(min.x, min.y),
            glam::DVec2::new(max.x, max.y),
        )
    }

    fn paper_layout_limits(&self) -> Option<(glam::DVec2, glam::DVec2)> {
        self.session.document.objects.values().find_map(|object| {
            let ObjectType::Layout(layout) = object else {
                return None;
            };
            (layout.name == self.session.current_layout).then(|| {
                Self::valid_limits(
                    glam::DVec2::new(layout.min_limits.0, layout.min_limits.1),
                    glam::DVec2::new(layout.max_limits.0, layout.max_limits.1),
                )
            })?
        })
    }

    fn valid_limits(min: glam::DVec2, max: glam::DVec2) -> Option<(glam::DVec2, glam::DVec2)> {
        const SANE_LIMIT: f64 = 1.0e16;
        (min.is_finite()
            && max.is_finite()
            && min.x < max.x
            && min.y < max.y
            && min.abs().max_element() < SANE_LIMIT
            && max.abs().max_element() < SANE_LIMIT)
            .then_some((min, max))
    }

    /// LIMITS rectangle for the active point-input space.
    pub fn current_drawing_limits(&self) -> Option<(glam::DVec2, glam::DVec2)> {
        if self.session.input_uses_model_space() {
            self.model_limits()
        } else {
            self.paper_layout_limits().or_else(|| {
                let min = self.session.document.header.paper_space_limits_min;
                let max = self.session.document.header.paper_space_limits_max;
                Self::valid_limits(
                    glam::DVec2::new(min.x, min.y),
                    glam::DVec2::new(max.x, max.y),
                )
            })
        }
    }

    /// LIMITS rectangle belonging to a rendered grid viewport. Floating
    /// viewports display model space; the sheet viewport displays paper space.
    pub fn grid_limits_for_viewport(&self, viewport: Handle) -> Option<(glam::DVec2, glam::DVec2)> {
        if self.session.current_layout == "Model" {
            return self.model_limits();
        }
        let sheet = self.current_layout_sheet_viewport_handle();
        if viewport.is_valid() && viewport != sheet {
            self.model_limits()
        } else {
            self.paper_layout_limits()
        }
    }

    pub fn point_inside_drawing_limits(&self, point: glam::DVec3) -> bool {
        let Some((min, max)) = self.current_drawing_limits() else {
            return true;
        };
        point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
    }

    pub fn set_current_drawing_limits(&mut self, min: glam::DVec2, max: glam::DVec2) {
        if self.session.input_uses_model_space() {
            self.session.document.header.model_space_limits_min =
                document::types::Vector2::new(min.x, min.y);
            self.session.document.header.model_space_limits_max =
                document::types::Vector2::new(max.x, max.y);
        } else {
            self.session.document.header.paper_space_limits_min =
                document::types::Vector2::new(min.x, min.y);
            self.session.document.header.paper_space_limits_max =
                document::types::Vector2::new(max.x, max.y);
        }

        // Keep the current Layout object synchronized with the header values.
        // DWG stores per-layout limits here as well as the current-space header.
        for object in self.session.document.objects.values_mut() {
            if let ObjectType::Layout(layout) = object {
                if layout.name == self.session.current_layout {
                    layout.min_limits = (min.x, min.y);
                    layout.max_limits = (max.x, max.y);
                    break;
                }
            }
        }
        self.caches.paper_viewport_cache
            .borrow_mut()
            .remove(&self.session.current_layout);
    }

    /// ZOOM All frames the configured drawing limits, extended to include
    /// the drawing extents whenever entities reach beyond them (AutoCAD
    /// parity): a drawing inside the limits still shows the whole limits
    /// rectangle, a drawing that spills out is framed in full. Object-only
    /// framing without the limits remains the responsibility of ZOOM Extents.
    pub fn fit_all_with_limits(&mut self) {
        let Some((limit_min, limit_max)) = self.current_drawing_limits() else {
            self.fit_all();
            return;
        };
        // In a 3D view ZOOM All is Zoom Extents. In plan it shows the larger
        // of the limits and the extents, so geometry outside the limits (a
        // drawing placed at survey coordinates) stays on screen (#1829).
        // ponytail: plan means looking down world Z; a rotated UCS plan view
        // counts as 3D and gets Zoom Extents.
        let eye = self.view_state.camera.borrow().rotation * glam::Vec3::Z;
        if self.session.active_viewport.is_none() && eye.z.abs() < 0.999 {
            self.fit_all();
            return;
        }

        let mut min = glam::DVec3::new(limit_min.x, limit_min.y, 0.0);
        let mut max = glam::DVec3::new(limit_max.x, limit_max.y, 0.0);
        let block = if self.session.current_layout == "Model" || self.session.active_viewport.is_some() {
            self.model_space_block_handle()
        } else {
            self.current_layout_block_handle()
        };
        if let Some((lo, hi)) = self.visible_block_bounds(block) {
            min = min.min(lo);
            max = max.max(hi);
        }

        // MSPACE owns a camera encoded on the active viewport entity.
        if self.session.active_viewport.is_some() {
            self.fit_active_viewport_to_bounds(min, max);
            return;
        }

        let aspect = self.active_camera_aspect();
        let pixels = self.active_camera_pixels();
        self.view_state.camera
            .borrow_mut()
            .fit_to_bounds_bordered(min, max, aspect, pixels);
        self.epochs.camera_generation += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drawings exported by nesting/CAM tools sit far outside a template's
    /// default LIMITS: ZOOM All must frame the union of limits and extents
    /// (the U311 nest-file case), while a drawing inside the limits keeps
    /// the limits rectangle as its frame.
    #[test]
    fn zoom_all_frames_entities_that_spill_past_the_limits() {
        let frame = |entity: EntityType| {
            let mut scene = Scene::new();
            scene.add_entity(entity);
            scene.set_current_drawing_limits(glam::DVec2::ZERO, glam::DVec2::new(12.0, 9.0));
            scene.fit_all_with_limits();
            let target = scene.view_state.camera.borrow().target;
            target
        };

        // Template-default limits in inches while the geometry sits at
        // millimetre nesting coordinates: the frame centres on the union of
        // limits and extents, not on the 12×9 limits rectangle.
        let mut line = document::entities::Line::new();
        line.start = document::types::Vector3::new(1000.0, 1000.0, 0.0);
        line.end = document::types::Vector3::new(2000.0, 2000.0, 0.0);
        let target = frame(EntityType::Line(line));
        assert!((target.x - 1000.0).abs() < 1.0, "target: {target:?}");
        assert!((target.y - 1000.0).abs() < 1.0, "target: {target:?}");

        // A drawing fully inside the limits still frames the whole limits
        // rectangle (AutoCAD keeps the limits as the frame).
        let mut line = document::entities::Line::new();
        line.start = document::types::Vector3::new(3.0, 3.0, 0.0);
        line.end = document::types::Vector3::new(5.0, 5.0, 0.0);
        let target = frame(EntityType::Line(line));
        assert!((target.x - 6.0).abs() < 1.0, "target: {target:?}");
        assert!((target.y - 4.5).abs() < 1.0, "target: {target:?}");
    }
}
