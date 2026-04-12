use virelai_core::Vector2;
use virelai_scene::polygon::Polygon;
use virelai_scene::walkgrid::WalkGrid;

#[test]
fn create_grid_manually() {
    let grid = WalkGrid::new(10, 10, 8.0, Vector2::ZERO);
    assert!(grid.is_walkable(0, 0));
    assert!(grid.is_walkable(9, 9));
    assert!(!grid.is_walkable(10, 10)); // out of bounds
}

#[test]
fn set_walkable() {
    let mut grid = WalkGrid::new(10, 10, 8.0, Vector2::ZERO);
    grid.set_walkable(5, 5, false);
    assert!(!grid.is_walkable(5, 5));
    assert!(grid.is_walkable(5, 4));
}

#[test]
fn from_polygon_marks_interior_cells() {
    let poly = Polygon::new(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(80.0, 0.0),
        Vector2::new(80.0, 80.0),
        Vector2::new(0.0, 80.0),
    ]);
    let grid = WalkGrid::from_polygon(&poly, 8.0);
    assert!(grid.is_walkable(5, 5));
}

#[test]
fn straight_line_path() {
    let grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    let path = grid.find_path(Vector2::new(5.0, 5.0), Vector2::new(85.0, 5.0));
    assert!(path.is_some());
    let path = path.unwrap();
    assert!(!path.is_empty());
    let last = path.last().unwrap();
    assert!((last.x - 85.0).abs() < 15.0);
}

#[test]
fn path_around_obstacle() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    for y in 2..8 {
        grid.set_walkable(5, y, false);
    }
    let path = grid.find_path(Vector2::new(35.0, 45.0), Vector2::new(75.0, 45.0));
    assert!(path.is_some());
    let path = path.unwrap();
    assert!(path.len() > 2, "path should navigate around wall, got {} waypoints", path.len());
}

#[test]
fn no_path_when_blocked() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    for x in 0..10 {
        grid.set_walkable(x, 5, false);
    }
    let path = grid.find_path(Vector2::new(45.0, 25.0), Vector2::new(45.0, 75.0));
    assert!(path.is_none());
}

#[test]
fn no_path_to_unwalkable_cell() {
    let mut grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    grid.set_walkable(9, 9, false);
    let path = grid.find_path(Vector2::new(5.0, 5.0), Vector2::new(95.0, 95.0));
    assert!(path.is_none());
}

#[test]
fn path_to_same_cell() {
    let grid = WalkGrid::new(10, 10, 10.0, Vector2::ZERO);
    let path = grid.find_path(Vector2::new(15.0, 15.0), Vector2::new(18.0, 18.0));
    assert!(path.is_some());
    let path = path.unwrap();
    assert_eq!(path.len(), 1);
}

#[test]
fn grid_dimensions() {
    let grid = WalkGrid::new(20, 15, 8.0, Vector2::new(10.0, 20.0));
    assert_eq!(grid.width(), 20);
    assert_eq!(grid.height(), 15);
    assert!((grid.cell_size() - 8.0).abs() < 0.001);
}
