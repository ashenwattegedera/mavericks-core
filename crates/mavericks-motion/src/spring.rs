use serde::{Deserialize, Serialize};

/// Named motion presets aligned with Mavericks design tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MotionPreset {
    Gentle,
    Responsive,
    Bouncy,
    Heavy,
    Quick,
}

/// Physical parameters of a damped harmonic oscillator spring:
/// `m * x'' + c * x' + k * (x - target) = 0`, with `c = 2 * zeta * sqrt(k * m)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spring {
    pub stiffness: f64,
    pub damping_ratio: f64,
    pub mass: f64,
}

/// Mutable state of a single 1D spring animation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringState {
    pub position: f64,
    pub velocity: f64,
    pub target: f64,
}

impl SpringState {
    /// Creates a settled spring state at `initial`.
    pub fn new(initial: f64) -> Self {
        Self {
            position: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    /// Updates the target without discarding current position or velocity (interruptible).
    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Returns `true` when position and velocity are within the given tolerances.
    pub fn is_settled(&self, position_epsilon: f64, velocity_epsilon: f64) -> bool {
        (self.position - self.target).abs() <= position_epsilon
            && self.velocity.abs() <= velocity_epsilon
    }
}

impl Spring {
    /// Creates a custom spring configuration.
    pub const fn new(stiffness: f64, damping_ratio: f64, mass: f64) -> Self {
        Self {
            stiffness,
            damping_ratio,
            mass,
        }
    }

    pub const fn from_preset(preset: MotionPreset) -> Self {
        match preset {
            MotionPreset::Gentle => Self::gentle(),
            MotionPreset::Responsive => Self::responsive(),
            MotionPreset::Bouncy => Self::bouncy(),
            MotionPreset::Heavy => Self::heavy(),
            MotionPreset::Quick => Self::quick(),
        }
    }

    /// Panel and menu transitions.
    pub const fn gentle() -> Self {
        Self::new(180.0, 0.95, 1.0)
    }

    /// Dock magnification and hover interactions.
    pub const fn responsive() -> Self {
        Self::new(300.0, 0.85, 1.0)
    }

    /// Launcher and application launch cues.
    pub const fn bouncy() -> Self {
        Self::new(240.0, 0.70, 1.0)
    }

    /// Workspace switching and Mission Control overview.
    pub const fn heavy() -> Self {
        Self::new(140.0, 1.00, 1.0)
    }

    /// Small button and icon state toggles.
    pub const fn quick() -> Self {
        Self::new(420.0, 0.95, 1.0)
    }

    /// Advances `state` analytically by `dt_secs`.
    ///
    /// Uses closed-form damped harmonic oscillator equations rather than variable-dt Euler
    /// integration so large frame delays remain unconditionally stable.
    pub fn step(&self, state: &mut SpringState, dt_secs: f64, reduced_motion: bool) {
        if reduced_motion {
            state.position = state.target;
            state.velocity = 0.0;
            return;
        }
        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            return;
        }
        let m = self.mass.max(1e-6);
        let k = self.stiffness.max(1e-6);
        let zeta = self.damping_ratio.max(0.0);

        let omega_n = (k / m).sqrt();
        let x0 = state.position - state.target;
        let v0 = state.velocity;

        let (x, v) = if (zeta - 1.0).abs() < 1e-6 {
            // Critically damped: x(t) = (A + B*t) * e^(-omega_n * t)
            let a = x0;
            let b = v0 + omega_n * x0;
            let exp_term = (-omega_n * dt_secs).exp();
            let pos = (a + b * dt_secs) * exp_term;
            let vel = (b - omega_n * (a + b * dt_secs)) * exp_term;
            (pos, vel)
        } else if zeta < 1.0 {
            // Underdamped: omega_d = omega_n * sqrt(1 - zeta^2)
            let omega_d = omega_n * (1.0 - zeta * zeta).sqrt();
            let decay = zeta * omega_n;
            let exp_term = (-decay * dt_secs).exp();
            let c1 = x0;
            let c2 = (v0 + decay * x0) / omega_d;
            let cos_t = (omega_d * dt_secs).cos();
            let sin_t = (omega_d * dt_secs).sin();
            let pos = exp_term * (c1 * cos_t + c2 * sin_t);
            let vel = exp_term
                * ((-decay * c1 + omega_d * c2) * cos_t - (decay * c2 + omega_d * c1) * sin_t);
            (pos, vel)
        } else {
            // Overdamped: two distinct real roots r1, r2
            let root_term = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega_n * (zeta - root_term);
            let r2 = -omega_n * (zeta + root_term);
            let denom = r1 - r2;
            let c1 = (v0 - r2 * x0) / denom;
            let c2 = (r1 * x0 - v0) / denom;
            let e1 = (r1 * dt_secs).exp();
            let e2 = (r2 * dt_secs).exp();
            let pos = c1 * e1 + c2 * e2;
            let vel = c1 * r1 * e1 + c2 * r2 * e2;
            (pos, vel)
        };

        state.position = state.target + x;
        state.velocity = v;
    }

    /// Advances `state` and snaps cleanly to `target` once within settling thresholds.
    pub fn step_and_settle(
        &self,
        state: &mut SpringState,
        dt_secs: f64,
        reduced_motion: bool,
        position_epsilon: f64,
        velocity_epsilon: f64,
    ) -> bool {
        self.step(state, dt_secs, reduced_motion);
        if state.is_settled(position_epsilon, velocity_epsilon) {
            state.position = state.target;
            state.velocity = 0.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Spring, SpringState};

    #[test]
    fn critically_damped_converges_without_overshoot() {
        let spring = Spring::heavy(); // damping_ratio = 1.0
        let mut state = SpringState::new(0.0);
        state.set_target(1.0);

        for _ in 0..180 {
            spring.step(&mut state, 1.0 / 60.0, false);
            assert!(
                state.position <= 1.0001 && state.position >= 0.0,
                "unexpected overshoot: {}",
                state.position
            );
        }
        assert!(state.is_settled(1e-3, 1e-3));
    }

    #[test]
    fn underdamped_overshoots_and_converges() {
        let spring = Spring::new(240.0, 0.5, 1.0);
        let mut state = SpringState::new(0.0);
        state.set_target(1.0);

        let mut max_pos = 0.0_f64;
        for _ in 0..240 {
            spring.step(&mut state, 1.0 / 60.0, false);
            max_pos = max_pos.max(state.position);
        }
        assert!(
            max_pos > 1.05,
            "expected underdamped overshoot, got {max_pos}"
        );
        assert!(state.is_settled(1e-3, 1e-3));
    }

    #[test]
    fn overdamped_converges_monotonically() {
        let spring = Spring::new(200.0, 1.5, 1.0);
        let mut state = SpringState::new(0.0);
        state.set_target(1.0);

        let mut prev = 0.0;
        for _ in 0..240 {
            spring.step(&mut state, 1.0 / 60.0, false);
            assert!(state.position >= prev - 1e-9);
            assert!(state.position <= 1.0001);
            prev = state.position;
        }
        assert!(state.is_settled(1e-3, 1e-3));
    }

    #[test]
    fn large_frame_delays_remain_stable_and_converge() {
        for spring in [
            Spring::gentle(),
            Spring::responsive(),
            Spring::bouncy(),
            Spring::heavy(),
            Spring::quick(),
        ] {
            for dt in [1.0, 10.0] {
                let mut state = SpringState::new(0.0);
                state.set_target(100.0);
                spring.step(&mut state, dt, false);
                assert!(state.position.is_finite());
                assert!(state.velocity.is_finite());
                assert!((state.position - 100.0).abs() < 0.05);
            }
        }
    }

    #[test]
    fn target_change_mid_flight_preserves_continuity() {
        let spring = Spring::responsive();
        let mut state = SpringState::new(0.0);
        state.set_target(1.0);
        for _ in 0..5 {
            spring.step(&mut state, 1.0 / 60.0, false);
        }
        let pos_before = state.position;
        let vel_before = state.velocity;
        assert!(vel_before > 0.0);

        // Retarget mid-flight back to 0.0; velocity and position start continuously from current state.
        state.set_target(0.0);
        assert_eq!(state.position, pos_before);
        assert_eq!(state.velocity, vel_before);

        for _ in 0..180 {
            spring.step(&mut state, 1.0 / 60.0, false);
        }
        assert!(state.is_settled(1e-3, 1e-3));
    }

    #[test]
    fn settling_threshold_and_reduced_motion_snap_cleanly() {
        let spring = Spring::quick();
        let mut state = SpringState::new(1.0);
        state.set_target(1.5);
        assert!(spring.step_and_settle(&mut state, 1.0 / 60.0, true, 1e-3, 1e-3));
        assert_eq!(state.position, 1.5);
        assert_eq!(state.velocity, 0.0);

        let mut normal_state = SpringState::new(1.0);
        normal_state.set_target(1.5);
        let mut settled = false;
        for _ in 0..120 {
            if spring.step_and_settle(&mut normal_state, 1.0 / 60.0, false, 1e-3, 1e-3) {
                settled = true;
                break;
            }
        }
        assert!(settled);
        assert_eq!(normal_state.position, 1.5);
        assert_eq!(normal_state.velocity, 0.0);
    }
}
