//! Emulator-visible AF+ state contract for X-M5 behavior work.

/// The camera mode in which AF+ is active.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureMode {
    Photo,
    Movie,
}

/// Fuji's focus-area mode required by AF+.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AfArea {
    WideTracking,
    Zone,
    SinglePoint,
    All,
}

/// Stock-camera settings that AF+ must not silently change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prerequisites {
    pub af_area: AfArea,
    pub continuous_af: bool,
    pub face_detection: bool,
}

/// The externally observable AF+ state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AfPlusState {
    Off,
    Active { mode: CaptureMode },
}

/// Whether stock autofocus remains untouched or is being augmented.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StockBehavior {
    Unchanged,
    Augmented,
}

/// Why activation was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActivationError {
    WrongAfArea { required: AfArea, actual: AfArea },
    ContinuousAfRequired,
    FaceDetectionRequired,
}

/// The AF+ controller's public state boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AfPlusController {
    state: AfPlusState,
    stock_behavior: StockBehavior,
}

impl Default for AfPlusController {
    fn default() -> Self {
        Self {
            state: AfPlusState::Off,
            stock_behavior: StockBehavior::Unchanged,
        }
    }
}

impl AfPlusController {
    /// Attempt to activate AF+ without changing incompatible Fuji settings.
    pub fn activate(
        &mut self,
        mode: CaptureMode,
        prerequisites: Prerequisites,
    ) -> Result<(), ActivationError> {
        if prerequisites.af_area != AfArea::WideTracking {
            return Err(ActivationError::WrongAfArea {
                required: AfArea::WideTracking,
                actual: prerequisites.af_area,
            });
        }
        if !prerequisites.continuous_af {
            return Err(ActivationError::ContinuousAfRequired);
        }
        if !prerequisites.face_detection {
            return Err(ActivationError::FaceDetectionRequired);
        }

        self.state = AfPlusState::Active { mode };
        self.stock_behavior = StockBehavior::Augmented;
        Ok(())
    }

    /// Disable AF+ and return control to Fuji's stock behavior.
    pub fn disable(&mut self) {
        self.state = AfPlusState::Off;
        self.stock_behavior = StockBehavior::Unchanged;
    }

    pub fn state(&self) -> AfPlusState {
        self.state
    }

    pub fn stock_behavior(&self) -> StockBehavior {
        self.stock_behavior
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compatible() -> Prerequisites {
        Prerequisites {
            af_area: AfArea::WideTracking,
            continuous_af: true,
            face_detection: true,
        }
    }

    #[test]
    fn af_plus_is_off_by_default_and_stock_behavior_is_preserved() {
        let controller = AfPlusController::default();

        assert_eq!(controller.state(), AfPlusState::Off);
        assert_eq!(controller.stock_behavior(), StockBehavior::Unchanged);
    }

    #[test]
    fn activation_requires_all_cine_prerequisites() {
        let mut controller = AfPlusController::default();

        let error = controller
            .activate(
                CaptureMode::Movie,
                Prerequisites {
                    af_area: AfArea::Zone,
                    continuous_af: true,
                    face_detection: true,
                },
            )
            .expect_err("incompatible AF area must refuse activation");

        assert_eq!(
            error,
            ActivationError::WrongAfArea {
                required: AfArea::WideTracking,
                actual: AfArea::Zone,
            }
        );
        assert_eq!(controller.state(), AfPlusState::Off);
    }

    #[test]
    fn compatible_activation_is_mode_aware() {
        let mut controller = AfPlusController::default();

        controller
            .activate(CaptureMode::Movie, compatible())
            .expect("compatible Movie prerequisites should activate AF+");

        assert_eq!(
            controller.state(),
            AfPlusState::Active {
                mode: CaptureMode::Movie
            }
        );
        assert_eq!(controller.stock_behavior(), StockBehavior::Augmented);
    }

    #[test]
    fn disabling_af_plus_restores_stock_behavior() {
        let mut controller = AfPlusController::default();
        controller
            .activate(CaptureMode::Photo, compatible())
            .expect("compatible Photo prerequisites should activate AF+");

        controller.disable();

        assert_eq!(controller.state(), AfPlusState::Off);
        assert_eq!(controller.stock_behavior(), StockBehavior::Unchanged);
    }
}
