use pretty_assertions::assert_eq;
use virelai_core::types::*;

#[test]
fn vector2_addition() {
    let a = Vector2::new(1.0, 2.0);
    let b = Vector2::new(3.0, 4.0);
    let result = a + b;
    assert_eq!(result, Vector2::new(4.0, 6.0));
}

#[test]
fn vector2_subtraction() {
    let a = Vector2::new(5.0, 7.0);
    let b = Vector2::new(2.0, 3.0);
    assert_eq!(a - b, Vector2::new(3.0, 4.0));
}

#[test]
fn vector2_scalar_multiply() {
    let v = Vector2::new(3.0, 4.0);
    assert_eq!(v * 2.0, Vector2::new(6.0, 8.0));
}

#[test]
fn vector2_length() {
    let v = Vector2::new(3.0, 4.0);
    assert!((v.length() - 5.0).abs() < f32::EPSILON);
}

#[test]
fn vector2_distance() {
    let a = Vector2::new(0.0, 0.0);
    let b = Vector2::new(3.0, 4.0);
    assert!((a.distance_to(b) - 5.0).abs() < f32::EPSILON);
}

#[test]
fn vector2_zero() {
    assert_eq!(Vector2::ZERO, Vector2::new(0.0, 0.0));
}

#[test]
fn color_from_rgba() {
    let c = Color::rgba(255, 128, 0, 255);
    assert_eq!(c.r, 1.0);
    assert!((c.g - 0.502).abs() < 0.01);
    assert_eq!(c.b, 0.0);
    assert_eq!(c.a, 1.0);
}

#[test]
fn color_to_array() {
    let c = Color::new(0.5, 0.6, 0.7, 1.0);
    assert_eq!(c.to_array(), [0.5, 0.6, 0.7, 1.0]);
}

#[test]
fn color_presets() {
    assert_eq!(Color::WHITE, Color::new(1.0, 1.0, 1.0, 1.0));
    assert_eq!(Color::BLACK, Color::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(Color::TRANSPARENT, Color::new(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn rect_contains_point() {
    let r = Rect::new(10.0, 20.0, 100.0, 50.0);
    assert!(r.contains(Vector2::new(50.0, 40.0)));
    assert!(!r.contains(Vector2::new(5.0, 40.0)));
    assert!(!r.contains(Vector2::new(50.0, 80.0)));
}

#[test]
fn rect_intersects() {
    let a = Rect::new(0.0, 0.0, 10.0, 10.0);
    let b = Rect::new(5.0, 5.0, 10.0, 10.0);
    let c = Rect::new(20.0, 20.0, 5.0, 5.0);
    assert!(a.intersects(&b));
    assert!(!a.intersects(&c));
}

#[test]
fn entity_id_uniqueness() {
    let a = EntityId::new();
    let b = EntityId::new();
    assert_ne!(a, b);
}
