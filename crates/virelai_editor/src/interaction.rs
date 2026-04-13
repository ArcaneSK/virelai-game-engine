//! Mouse/keyboard interaction handling for the editor viewport.

use virelai_scene::room::RoomDef;

/// Test if a point is inside a rect defined as (x, y, w, h).
fn point_in_rect(px: f32, py: f32, rect: (f32, f32, f32, f32)) -> bool {
    px >= rect.0 && px <= rect.0 + rect.2 && py >= rect.1 && py <= rect.1 + rect.3
}

/// Find hotspot under world-space point. Returns hotspot ID if hit.
pub fn hotspot_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.hotspots
        .iter()
        .find(|h| point_in_rect(world_pos.0, world_pos.1, h.region))
        .map(|h| h.id.clone())
}

/// Find exit under world-space point. Returns exit ID if hit.
pub fn exit_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.exits
        .iter()
        .find(|e| point_in_rect(world_pos.0, world_pos.1, e.region))
        .map(|e| e.id.clone())
}

/// Find walk area containing world-space point (point-in-polygon test).
/// Returns walk area ID if found.
pub fn walkarea_at_point(room: &RoomDef, world_pos: (f32, f32)) -> Option<String> {
    room.walk_areas
        .iter()
        .find(|wa| point_in_polygon(world_pos.0, world_pos.1, &wa.polygon))
        .map(|wa| wa.id.clone())
}

/// Ray-casting point-in-polygon test.
fn point_in_polygon(px: f32, py: f32, polygon: &[(f32, f32)]) -> bool {
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Find any entity at point. Priority: hotspot > exit > walk area.
/// Returns `SelectedEntity` if found.
pub fn entity_at_point(
    room: &RoomDef,
    world_pos: (f32, f32),
) -> Option<crate::state::SelectedEntity> {
    use crate::state::SelectedEntity;
    if let Some(id) = hotspot_at_point(room, world_pos) {
        return Some(SelectedEntity::Hotspot(id));
    }
    if let Some(id) = exit_at_point(room, world_pos) {
        return Some(SelectedEntity::Exit(id));
    }
    if let Some(id) = walkarea_at_point(room, world_pos) {
        return Some(SelectedEntity::WalkArea(id));
    }
    None
}
