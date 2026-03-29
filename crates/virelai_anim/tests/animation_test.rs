use virelai_anim::animation::{AnimFrame, Animation};

#[test]
fn create_looping_animation() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
            AnimFrame { frame_index: 2, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_count(), 3);
    assert!(anim.looping());
    assert!((anim.total_duration() - 0.3).abs() < 0.001);
}

#[test]
fn frame_at_time_zero_is_first() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_at(0.0), 0);
}

#[test]
fn frame_advances_with_time() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
            AnimFrame { frame_index: 2, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_at(0.0), 0);
    assert_eq!(anim.frame_at(0.05), 0);
    assert_eq!(anim.frame_at(0.1), 1);
    assert_eq!(anim.frame_at(0.15), 1);
    assert_eq!(anim.frame_at(0.2), 2);
}

#[test]
fn looping_animation_wraps_around() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        true,
    );
    assert_eq!(anim.frame_at(0.25), 0);
    assert_eq!(anim.frame_at(0.3), 1);
}

#[test]
fn non_looping_animation_stays_on_last_frame() {
    let anim = Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.1 },
            AnimFrame { frame_index: 1, duration: 0.1 },
        ],
        false,
    );
    assert_eq!(anim.frame_at(0.5), 1);
}

#[test]
fn is_finished_for_non_looping() {
    let anim = Animation::new(
        vec![AnimFrame { frame_index: 0, duration: 0.1 }],
        false,
    );
    assert!(!anim.is_finished(0.05));
    assert!(anim.is_finished(0.1));
    assert!(anim.is_finished(1.0));
}

#[test]
fn looping_animation_never_finishes() {
    let anim = Animation::new(
        vec![AnimFrame { frame_index: 0, duration: 0.1 }],
        true,
    );
    assert!(!anim.is_finished(0.0));
    assert!(!anim.is_finished(100.0));
}

#[test]
fn single_frame_animation() {
    let anim = Animation::new(
        vec![AnimFrame { frame_index: 5, duration: 1.0 }],
        false,
    );
    assert_eq!(anim.frame_at(0.0), 5);
    assert_eq!(anim.frame_at(0.5), 5);
    assert_eq!(anim.frame_at(2.0), 5);
}
