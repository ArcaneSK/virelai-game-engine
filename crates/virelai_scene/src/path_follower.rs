use virelai_core::Vector2;

pub struct PathFollower {
    waypoints: Vec<Vector2>,
    current_index: usize,
    speed: f32,
    finished: bool,
}

impl PathFollower {
    pub fn new(waypoints: Vec<Vector2>, speed: f32) -> Self {
        let finished = waypoints.is_empty();
        Self {
            waypoints,
            current_index: 0,
            speed,
            finished,
        }
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn current_target(&self) -> Option<Vector2> {
        if self.finished {
            None
        } else {
            self.waypoints.get(self.current_index).copied()
        }
    }

    pub fn update(&mut self, position: Vector2, dt: f32) -> (Vector2, bool) {
        if self.finished {
            return (position, true);
        }

        let target = self.waypoints[self.current_index];
        let to_target = target - position;
        let dist = to_target.length();
        let step = self.speed * dt;

        if step >= dist {
            if self.current_index + 1 >= self.waypoints.len() {
                self.finished = true;
                return (target, true);
            }
            self.current_index += 1;
            return (target, false);
        }

        let dir = to_target.normalized();
        let new_pos = position + dir * step;
        (new_pos, false)
    }
}
