use fujimod_emulator_camera::af_plus::{
    AfArea, AfPlusSettings, AfPlusTarget, AfTuning, CaptureMode, FocusResponse, Prerequisites,
    SubjectCandidate, SubjectId, SubjectLock,
};

fn prerequisites() -> Prerequisites {
    Prerequisites {
        af_area: AfArea::WideTracking,
        continuous_af: true,
        face_detection: true,
    }
}

#[test]
fn x_m5_emulator_target_runs_af_plus_in_photo_mode() {
    let mut target = AfPlusTarget::default();
    target
        .enable(
            CaptureMode::Photo,
            AfPlusSettings::default(),
            prerequisites(),
        )
        .unwrap();

    let decision = target
        .evaluate(&[SubjectCandidate {
            id: SubjectId(7),
            is_face: true,
            in_priority_box: false,
        }])
        .unwrap();

    assert_eq!(decision.mode, CaptureMode::Photo);
    assert_eq!(decision.subject, Some(SubjectId(7)));
}

#[test]
fn x_m5_emulator_target_runs_af_plus_in_movie_mode_with_all_controls() {
    let mut target = AfPlusTarget::default();
    target
        .enable(
            CaptureMode::Movie,
            AfPlusSettings {
                face_only: true,
                box_priority: true,
                subject_lock: SubjectLock::Sticky,
                af_tuning: AfTuning::Responsive,
            },
            prerequisites(),
        )
        .unwrap();

    let decision = target
        .evaluate(&[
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
            SubjectCandidate {
                id: SubjectId(3),
                is_face: true,
                in_priority_box: true,
            },
        ])
        .unwrap();

    assert_eq!(decision.mode, CaptureMode::Movie);
    assert_eq!(decision.subject, Some(SubjectId(3)));
    assert_eq!(decision.response, FocusResponse::Seek);
}

#[test]
fn x_m5_emulator_target_records_af_plus_state_transitions() {
    let mut target = AfPlusTarget::default();
    assert_eq!(target.transitions(), &[]);

    target
        .enable(
            CaptureMode::Photo,
            AfPlusSettings::default(),
            prerequisites(),
        )
        .unwrap();
    assert_eq!(
        target.transitions(),
        &[
            fujimod_emulator_camera::af_plus::AfPlusTransition::Activated {
                mode: CaptureMode::Photo,
            }
        ]
    );

    target.disable();
    assert_eq!(
        target.transitions(),
        &[
            fujimod_emulator_camera::af_plus::AfPlusTransition::Activated {
                mode: CaptureMode::Photo,
            },
            fujimod_emulator_camera::af_plus::AfPlusTransition::Disabled,
        ]
    );
}

#[test]
fn x_m5_emulator_target_records_rejected_activation_without_mutating_state() {
    let mut target = AfPlusTarget::default();
    let error = target
        .enable(
            CaptureMode::Photo,
            AfPlusSettings::default(),
            Prerequisites {
                af_area: AfArea::Zone,
                continuous_af: false,
                face_detection: false,
            },
        )
        .unwrap_err();

    assert!(matches!(
        error,
        fujimod_emulator_camera::af_plus::TargetError::Activation(_)
    ));
    assert_eq!(target.transitions().len(), 1);
    assert!(matches!(
        target.transitions()[0],
        fujimod_emulator_camera::af_plus::AfPlusTransition::Rejected { .. }
    ));
    assert!(matches!(
        target.evaluate(&[]),
        Err(fujimod_emulator_camera::af_plus::TargetError::Inactive)
    ));
}
