use virelai_core::Vector2;
use virelai_scene::polygon::Polygon;

#[test]
fn create_polygon_from_points() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert_eq!(poly.vertex_count(), 4);
}

#[test]
fn point_inside_square() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(50.0, 50.0)));
}

#[test]
fn point_outside_square() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(!poly.contains(Vector2::new(150.0, 50.0)));
    assert!(!poly.contains(Vector2::new(50.0, -10.0)));
}

#[test]
fn point_inside_triangle() {
    let poly = Polygon::new(vec![
        Vector2::new(50.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(50.0, 60.0)));
}

#[test]
fn point_outside_triangle() {
    let poly = Polygon::new(vec![
        Vector2::new(50.0, 0.0),
        Vector2::new(100.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(!poly.contains(Vector2::new(10.0, 10.0)));
}

#[test]
fn point_inside_concave_l_shape() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(100.0, 0.0),
        Vector2::new(100.0, 50.0),
        Vector2::new(50.0, 50.0),
        Vector2::new(50.0, 100.0),
        Vector2::new(0.0, 100.0),
    ]);
    assert!(poly.contains(Vector2::new(25.0, 75.0)));
    assert!(poly.contains(Vector2::new(75.0, 25.0)));
    assert!(!poly.contains(Vector2::new(75.0, 75.0)));
}

#[test]
fn bounding_box() {
    let poly = Polygon::new(vec![
        Vector2::new(10.0, 20.0),
        Vector2::new(110.0, 20.0),
        Vector2::new(110.0, 120.0),
        Vector2::new(10.0, 120.0),
    ]);
    let bb = poly.bounding_box();
    assert!((bb.x - 10.0).abs() < 0.001);
    assert!((bb.y - 20.0).abs() < 0.001);
    assert!((bb.width - 100.0).abs() < 0.001);
    assert!((bb.height - 100.0).abs() < 0.001);
}

#[test]
fn from_tuples() {
    let poly = Polygon::from_tuples(&[(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)]);
    assert_eq!(poly.vertex_count(), 4);
    assert!(poly.contains(Vector2::new(50.0, 50.0)));
}
