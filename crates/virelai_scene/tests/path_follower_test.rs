use virelai_core::Vector2;
use virelai_scene::path_follower::PathFollower;

#[test]
fn new_path_follower_not_finished() {
    let pf = PathFollower::new(
        vec![Vector2::new(100.0, 100.0)],
        200.0,
    );
    assert!(!pf.is_finished());
}

#[test]
fn empty_path_is_immediately_finished() {
    let pf = PathFollower::new(vec![], 200.0);
    assert!(pf.is_finished());
}

#[test]
fn current_target_is_first_waypoint() {
    let pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0), Vector2::new(200.0, 0.0)],
        200.0,
    );
    let target = pf.current_target().unwrap();
    assert_eq!(target, Vector2::new(100.0, 0.0));
}

#[test]
fn moves_toward_target() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 0.1);
    assert!(!done);
    assert!(pos.x > 0.0, "should have moved right");
    assert!(pos.x < 100.0, "should not have reached target");
}

#[test]
fn reaches_waypoint_and_advances() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 0.0), Vector2::new(200.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 0.5);
    assert!(!done);
    assert!((pos.x - 100.0).abs() < 1.0);
    assert_eq!(pf.current_target().unwrap(), Vector2::new(200.0, 0.0));
}

#[test]
fn finishes_at_last_waypoint() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(50.0, 0.0)],
        200.0,
    );
    let (pos, done) = pf.update(Vector2::ZERO, 1.0);
    assert!(done);
    assert!((pos.x - 50.0).abs() < 0.001, "should snap to waypoint");
    assert!(pf.is_finished());
}

#[test]
fn diagonal_movement() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(100.0, 100.0)],
        200.0,
    );
    let (pos, _) = pf.update(Vector2::ZERO, 0.1);
    assert!(pos.x > 0.0);
    assert!(pos.y > 0.0);
    assert!((pos.x - pos.y).abs() < 0.01, "should move at 45 degrees");
}

#[test]
fn update_after_finished_stays_put() {
    let mut pf = PathFollower::new(
        vec![Vector2::new(10.0, 0.0)],
        200.0,
    );
    let (pos, _) = pf.update(Vector2::ZERO, 1.0);
    let (pos2, done) = pf.update(pos, 1.0);
    assert!(done);
    assert_eq!(pos2, pos);
}
