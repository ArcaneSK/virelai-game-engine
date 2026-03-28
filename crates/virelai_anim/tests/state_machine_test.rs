use virelai_anim::animation::{AnimFrame, Animation};
use virelai_anim::state_machine::AnimationStateMachine;

fn walk_anim() -> Animation {
    Animation::new(
        vec![
            AnimFrame { frame_index: 0, duration: 0.15 },
            AnimFrame { frame_index: 1, duration: 0.15 },
            AnimFrame { frame_index: 2, duration: 0.15 },
            AnimFrame { frame_index: 3, duration: 0.15 },
        ],
        true,
    )
}

fn idle_anim() -> Animation {
    Animation::new(
        vec![AnimFrame { frame_index: 4, duration: 1.0 }],
        true,
    )
}

#[test]
fn initial_state() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    assert_eq!(sm.current_state(), "idle");
}

#[test]
fn current_frame_from_active_state() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    assert_eq!(sm.current_frame(), Some(4));
}

#[test]
fn set_state_switches_animation() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.add_state("walk", walk_anim());
    sm.set_state("walk");
    assert_eq!(sm.current_state(), "walk");
    assert_eq!(sm.current_frame(), Some(0));
}

#[test]
fn set_state_resets_elapsed() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    sm.add_state("idle", idle_anim());
    sm.update(0.5);
    sm.set_state("idle");
    assert_eq!(sm.current_frame(), Some(4));
}

#[test]
fn set_same_state_does_not_reset() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    sm.update(0.2);
    sm.set_state("walk");
    assert_eq!(sm.current_frame(), Some(1));
}

#[test]
fn update_advances_time() {
    let mut sm = AnimationStateMachine::new("walk");
    sm.add_state("walk", walk_anim());
    assert_eq!(sm.current_frame(), Some(0));
    sm.update(0.15);
    assert_eq!(sm.current_frame(), Some(1));
    sm.update(0.15);
    assert_eq!(sm.current_frame(), Some(2));
}

#[test]
fn unknown_state_returns_none() {
    let sm = AnimationStateMachine::new("missing");
    assert_eq!(sm.current_frame(), None);
}

#[test]
fn set_unknown_state_is_ignored() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.set_state("nonexistent");
    assert_eq!(sm.current_state(), "idle");
}

#[test]
fn elapsed_time_accessible() {
    let mut sm = AnimationStateMachine::new("idle");
    sm.add_state("idle", idle_anim());
    sm.update(0.5);
    assert!((sm.elapsed() - 0.5).abs() < 0.001);
}
