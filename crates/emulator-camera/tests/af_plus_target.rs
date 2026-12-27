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
fn x_m5_emulator_target_refuses_conflicting_prerequisites() {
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
}
