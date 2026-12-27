//! Emulator-visible AF+ state contract for X-M5 behavior work.

use serde::{Deserialize, Serialize};

/// The menu-level AF+ settings persisted to the SD-card configuration model.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct AfPlusSettings {
    pub face_only: bool,
    pub box_priority: bool,
    pub subject_lock: SubjectLock,
    pub af_tuning: AfTuning,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum SubjectLock {
    #[default]
    Off,
    Sticky,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum AfTuning {
    #[default]
    Stable,
    Responsive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsError {
    Active,
}

pub fn encode_settings(settings: &AfPlusSettings) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(settings)
}

pub fn decode_settings(bytes: &[u8]) -> serde_json::Result<AfPlusSettings> {
    serde_json::from_slice(bytes)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SubjectId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SubjectCandidate {
    pub id: SubjectId,
    pub is_face: bool,
    pub in_priority_box: bool,
}

pub fn select_subject(
    settings: &AfPlusSettings,
    candidates: &[SubjectCandidate],
) -> Option<SubjectId> {
    candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| !settings.face_only || candidate.is_face)
        .min_by_key(|(index, candidate)| {
            (
                if settings.box_priority && !candidate.in_priority_box {
                    1
                } else {
                    0
                },
                *index,
            )
        })
        .map(|(_, candidate)| candidate.id)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FocusResponse {
    Hold,
    Seek,
}

pub fn focus_response(tuning: AfTuning) -> FocusResponse {
    match tuning {
        AfTuning::Stable => FocusResponse::Hold,
        AfTuning::Responsive => FocusResponse::Seek,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SubjectTracker {
    locked: Option<SubjectId>,
}

impl SubjectTracker {
    pub fn choose(
        &mut self,
        settings: &AfPlusSettings,
        candidates: &[SubjectCandidate],
    ) -> Option<SubjectId> {
        if settings.subject_lock == SubjectLock::Sticky {
            if let Some(locked) = self.locked
                && candidates.iter().any(|candidate| candidate.id == locked)
            {
                return Some(locked);
            }
        } else {
            self.locked = None;
        }

        let selected = select_subject(settings, candidates);
        self.locked = if settings.subject_lock == SubjectLock::Sticky {
            selected
        } else {
            None
        };
        selected
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetError {
    Activation(ActivationError),
    Settings(SettingsError),
    Inactive,
}

/// State transitions emitted by the emulator-facing AF+ boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AfPlusTransition {
    Activated { mode: CaptureMode },
    Rejected { error: ActivationError },
    Disabled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AfPlusDecision {
    pub mode: CaptureMode,
    pub subject: Option<SubjectId>,
    pub response: FocusResponse,
}

/// Emulator-facing AF+ target. This is a behavior adapter, not a firmware hook.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AfPlusTarget {
    controller: AfPlusController,
    tracker: SubjectTracker,
    transitions: Vec<AfPlusTransition>,
}

impl AfPlusTarget {
    pub fn enable(
        &mut self,
        mode: CaptureMode,
        settings: AfPlusSettings,
        prerequisites: Prerequisites,
    ) -> Result<(), TargetError> {
        let mut controller = self.controller;
        controller
            .set_settings(settings)
            .map_err(TargetError::Settings)?;
        if let Err(error) = controller.activate(mode, prerequisites) {
            self.transitions.push(AfPlusTransition::Rejected { error });
            return Err(TargetError::Activation(error));
        }
        self.controller = controller;
        self.transitions.push(AfPlusTransition::Activated { mode });
        Ok(())
    }

    pub fn disable(&mut self) {
        if matches!(self.controller.state(), AfPlusState::Active { .. }) {
            self.transitions.push(AfPlusTransition::Disabled);
        }
        self.controller.disable();
    }

    pub fn transitions(&self) -> &[AfPlusTransition] {
        &self.transitions
    }

    pub fn evaluate(
        &mut self,
        candidates: &[SubjectCandidate],
    ) -> Result<AfPlusDecision, TargetError> {
        let mode = match self.controller.state() {
            AfPlusState::Active { mode } => mode,
            AfPlusState::Off => return Err(TargetError::Inactive),
        };
        let settings = self.controller.settings();
        Ok(AfPlusDecision {
            mode,
            subject: self.tracker.choose(&settings, candidates),
            response: focus_response(settings.af_tuning),
        })
    }
}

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
    settings: AfPlusSettings,
}

impl Default for AfPlusController {
    fn default() -> Self {
        Self {
            state: AfPlusState::Off,
            stock_behavior: StockBehavior::Unchanged,
            settings: AfPlusSettings::default(),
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

    pub fn set_settings(&mut self, settings: AfPlusSettings) -> Result<(), SettingsError> {
        if matches!(self.state, AfPlusState::Active { .. }) {
            return Err(SettingsError::Active);
        }
        self.settings = settings;
        Ok(())
    }

    pub fn settings(&self) -> AfPlusSettings {
        self.settings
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
    fn sticky_retains_the_selected_subject_while_it_remains_eligible() {
        let mut tracker = SubjectTracker::default();
        let settings = AfPlusSettings {
            subject_lock: SubjectLock::Sticky,
            ..AfPlusSettings::default()
        };
        let first = [SubjectCandidate {
            id: SubjectId(1),
            is_face: true,
            in_priority_box: false,
        }];
        let competing = [
            SubjectCandidate {
                id: SubjectId(2),
                is_face: true,
                in_priority_box: true,
            },
            first[0],
        ];

        assert_eq!(tracker.choose(&settings, &first), Some(SubjectId(1)));
        assert_eq!(tracker.choose(&settings, &competing), Some(SubjectId(1)));
    }

    #[test]
    fn sticky_reselects_when_the_locked_subject_leaves_eligibility() {
        let mut tracker = SubjectTracker::default();
        let settings = AfPlusSettings {
            subject_lock: SubjectLock::Sticky,
            ..AfPlusSettings::default()
        };
        let first = [SubjectCandidate {
            id: SubjectId(1),
            is_face: true,
            in_priority_box: false,
        }];
        let replacement = [SubjectCandidate {
            id: SubjectId(2),
            is_face: true,
            in_priority_box: false,
        }];

        tracker.choose(&settings, &first);
        assert_eq!(tracker.choose(&settings, &replacement), Some(SubjectId(2)));
    }

    #[test]
    fn af_tuning_exposes_distinct_focus_response_policies() {
        assert_eq!(focus_response(AfTuning::Stable), FocusResponse::Hold);
        assert_eq!(focus_response(AfTuning::Responsive), FocusResponse::Seek);
    }

    #[test]
    fn face_only_rejects_non_face_candidates() {
        let candidates = [
            SubjectCandidate {
                id: SubjectId(1),
                is_face: false,
                in_priority_box: true,
            },
            SubjectCandidate {
                id: SubjectId(2),
                is_face: true,
                in_priority_box: false,
            },
        ];

        assert_eq!(
            select_subject(
                &AfPlusSettings {
                    face_only: true,
                    ..AfPlusSettings::default()
                },
                &candidates,
            ),
            Some(SubjectId(2))
        );
    }

    #[test]
    fn box_priority_wins_when_eligible_subjects_compete() {
        let candidates = [
            SubjectCandidate {
                id: SubjectId(1),
                is_face: true,
                in_priority_box: false,
            },
            SubjectCandidate {
                id: SubjectId(2),
                is_face: false,
                in_priority_box: true,
            },
        ];

        assert_eq!(
            select_subject(
                &AfPlusSettings {
                    box_priority: true,
                    ..AfPlusSettings::default()
                },
                &candidates,
            ),
            Some(SubjectId(2))
        );
    }

    #[test]
    fn settings_round_trip_through_the_sd_card_configuration_model() {
        let settings = AfPlusSettings {
            face_only: true,
            box_priority: true,
            subject_lock: SubjectLock::Sticky,
            af_tuning: AfTuning::Responsive,
        };

        let encoded = encode_settings(&settings).expect("settings should serialize");
        let decoded = decode_settings(&encoded).expect("settings should deserialize");

        assert_eq!(decoded, settings);
    }

    #[test]
    fn settings_can_be_changed_only_while_af_plus_is_off() {
        let mut controller = AfPlusController::default();
        let settings = AfPlusSettings {
            face_only: true,
            box_priority: false,
            subject_lock: SubjectLock::Off,
            af_tuning: AfTuning::Stable,
        };

        controller
            .set_settings(settings)
            .expect("menu settings should be editable while AF+ is off");
        assert_eq!(controller.settings(), settings);

        controller
            .activate(CaptureMode::Photo, compatible())
            .expect("compatible prerequisites should activate AF+");
        assert_eq!(
            controller.set_settings(AfPlusSettings::default()),
            Err(SettingsError::Active)
        );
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
