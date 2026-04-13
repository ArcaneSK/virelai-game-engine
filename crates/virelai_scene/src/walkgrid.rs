use std::cmp::Ordering;
use std::collections::BinaryHeap;
use virelai_core::Vector2;
use crate::polygon::Polygon;

pub struct WalkGrid {
    w: usize,
    h: usize,
    cell_size: f32,
    origin: Vector2,
    walkable: Vec<bool>,
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct AStarNode {
    f_cost: u32,
    g_cost: u32,
    x: usize,
    y: usize,
}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost.cmp(&self.f_cost)
            .then_with(|| other.g_cost.cmp(&self.g_cost))
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const DIRS: [(i32, i32); 8] = [
    (-1, -1), (0, -1), (1, -1),
    (-1,  0),          (1,  0),
    (-1,  1), (0,  1), (1,  1),
];

impl WalkGrid {
    pub fn new(width: usize, height: usize, cell_size: f32, origin: Vector2) -> Self {
        Self {
            w: width,
            h: height,
            cell_size,
            origin,
            walkable: vec![true; width * height],
        }
    }

    pub fn from_polygon(polygon: &Polygon, cell_size: f32) -> Self {
        let bb = polygon.bounding_box();
        let w = ((bb.width / cell_size).ceil() as usize).max(1);
        let h = ((bb.height / cell_size).ceil() as usize).max(1);
        let origin = Vector2::new(bb.x, bb.y);

        let mut grid = Self::new(w, h, cell_size, origin);
        for gy in 0..h {
            for gx in 0..w {
                let world = Vector2::new(
                    origin.x + (gx as f32 + 0.5) * cell_size,
                    origin.y + (gy as f32 + 0.5) * cell_size,
                );
                grid.set_walkable(gx, gy, polygon.contains(world));
            }
        }
        grid
    }

    pub fn width(&self) -> usize { self.w }
    pub fn height(&self) -> usize { self.h }
    pub fn cell_size(&self) -> f32 { self.cell_size }
    pub fn origin(&self) -> Vector2 { self.origin }
    pub fn walkable_data(&self) -> &[bool] { &self.walkable }

    pub fn set_walkable(&mut self, x: usize, y: usize, walkable: bool) {
        if x < self.w && y < self.h {
            self.walkable[y * self.w + x] = walkable;
        }
    }

    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        x < self.w && y < self.h && self.walkable[y * self.w + x]
    }

    fn world_to_grid(&self, pos: Vector2) -> (usize, usize) {
        let gx = ((pos.x - self.origin.x) / self.cell_size).floor() as isize;
        let gy = ((pos.y - self.origin.y) / self.cell_size).floor() as isize;
        (
            (gx.max(0) as usize).min(self.w.saturating_sub(1)),
            (gy.max(0) as usize).min(self.h.saturating_sub(1)),
        )
    }

    fn grid_to_world(&self, x: usize, y: usize) -> Vector2 {
        Vector2::new(
            self.origin.x + (x as f32 + 0.5) * self.cell_size,
            self.origin.y + (y as f32 + 0.5) * self.cell_size,
        )
    }

    pub fn find_path(&self, from: Vector2, to: Vector2) -> Option<Vec<Vector2>> {
        let (sx, sy) = self.world_to_grid(from);
        let (gx, gy) = self.world_to_grid(to);

        if !self.is_walkable(sx, sy) || !self.is_walkable(gx, gy) {
            return None;
        }

        if sx == gx && sy == gy {
            return Some(vec![to]);
        }

        let size = self.w * self.h;
        let mut g_costs = vec![u32::MAX; size];
        let mut came_from: Vec<Option<(usize, usize)>> = vec![None; size];
        let mut open = BinaryHeap::new();

        g_costs[sy * self.w + sx] = 0;
        open.push(AStarNode {
            f_cost: octile_heuristic(sx, sy, gx, gy),
            g_cost: 0,
            x: sx,
            y: sy,
        });

        while let Some(current) = open.pop() {
            if current.x == gx && current.y == gy {
                let mut path = vec![to];
                let mut cx = gx;
                let mut cy = gy;
                while let Some((px, py)) = came_from[cy * self.w + cx] {
                    if px == sx && py == sy {
                        break;
                    }
                    path.push(self.grid_to_world(px, py));
                    cx = px;
                    cy = py;
                }
                path.reverse();
                return Some(path);
            }

            let idx = current.y * self.w + current.x;
            if current.g_cost > g_costs[idx] {
                continue;
            }

            for &(dx, dy) in &DIRS {
                let nx = current.x as i32 + dx;
                let ny = current.y as i32 + dy;
                if nx < 0 || ny < 0 {
                    continue;
                }
                let (nx, ny) = (nx as usize, ny as usize);
                if !self.is_walkable(nx, ny) {
                    continue;
                }

                if dx != 0 && dy != 0
                    && (!self.is_walkable(current.x, ny)
                        || !self.is_walkable(nx, current.y))
                {
                    continue;
                }

                let cost = if dx != 0 && dy != 0 { 14 } else { 10 };
                let new_g = current.g_cost + cost;
                let n_idx = ny * self.w + nx;

                if new_g < g_costs[n_idx] {
                    g_costs[n_idx] = new_g;
                    came_from[n_idx] = Some((current.x, current.y));
                    open.push(AStarNode {
                        f_cost: new_g + octile_heuristic(nx, ny, gx, gy),
                        g_cost: new_g,
                        x: nx,
                        y: ny,
                    });
                }
            }
        }

        None
    }
}

fn octile_heuristic(ax: usize, ay: usize, bx: usize, by: usize) -> u32 {
    let dx = (ax as i32 - bx as i32).unsigned_abs();
    let dy = (ay as i32 - by as i32).unsigned_abs();
    let (min, max) = if dx < dy { (dx, dy) } else { (dy, dx) };
    max * 10 + min * 4
}
