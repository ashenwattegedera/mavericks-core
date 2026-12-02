use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

/// Parameters controlling pointer-distance dock magnification falloff.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DockMagnificationConfig {
    pub max_scale: f64,
    pub influence_radius_px: f64,
}

impl DockMagnificationConfig {
    pub const fn new(max_scale: f64, influence_radius_px: f64) -> Self {
        Self {
            max_scale,
            influence_radius_px,
        }
    }
}

impl Default for DockMagnificationConfig {
    fn default() -> Self {
        Self {
            max_scale: 1.35,
            influence_radius_px: 130.0,
        }
    }
}

/// Computes a smooth C1 cosine-bell target scale for a dock item at `distance_px`
/// from the pointer.
pub fn target_scale_for_distance(distance_px: f64, config: &DockMagnificationConfig) -> f64 {
    if !config.max_scale.is_finite()
        || !config.influence_radius_px.is_finite()
        || config.max_scale <= 1.0
        || config.influence_radius_px <= 0.0
    {
        return 1.0;
    }

    if !distance_px.is_finite() {
        return 1.0;
    }

    if distance_px <= 0.0 {
        return config.max_scale;
    }

    if distance_px >= config.influence_radius_px {
        return 1.0;
    }

    let normalized = distance_px / config.influence_radius_px;
    let weight = 0.5 * (1.0 + (PI * normalized).cos());
    1.0 + (config.max_scale - 1.0) * weight
}

#[cfg(test)]
mod tests {
    use super::{DockMagnificationConfig, target_scale_for_distance};

    #[test]
    fn peak_at_zero_and_clamped_negative_distances() {
        let cfg = DockMagnificationConfig::new(1.35, 130.0);
        assert!((target_scale_for_distance(0.0, &cfg) - 1.35).abs() < 1e-9);
        assert!((target_scale_for_distance(-12.0, &cfg) - 1.35).abs() < 1e-9);
    }

    #[test]
    fn neighbor_falloff_is_strictly_decreasing_with_cosine_midpoint() {
        let cfg = DockMagnificationConfig::new(1.40, 120.0);
        let center = target_scale_for_distance(0.0, &cfg);
        let near = target_scale_for_distance(30.0, &cfg);
        let mid = target_scale_for_distance(60.0, &cfg);
        let far = target_scale_for_distance(90.0, &cfg);
        let edge = target_scale_for_distance(120.0, &cfg);

        assert!(center > near && near > mid && mid > far && far > edge);
        assert!((mid - 1.20).abs() < 1e-9);
        assert!((edge - 1.0).abs() < 1e-9);
    }

    #[test]
    fn beyond_radius_and_invalid_inputs_return_unit_scale() {
        let cfg = DockMagnificationConfig::new(1.35, 130.0);
        assert_eq!(target_scale_for_distance(130.0, &cfg), 1.0);
        assert_eq!(target_scale_for_distance(260.0, &cfg), 1.0);
        assert_eq!(target_scale_for_distance(f64::NAN, &cfg), 1.0);
        assert_eq!(target_scale_for_distance(f64::INFINITY, &cfg), 1.0);

        let zero_radius = DockMagnificationConfig::new(1.35, 0.0);
        assert_eq!(target_scale_for_distance(10.0, &zero_radius), 1.0);

        let no_zoom = DockMagnificationConfig::new(0.9, 130.0);
        assert_eq!(target_scale_for_distance(0.0, &no_zoom), 1.0);
    }
}
