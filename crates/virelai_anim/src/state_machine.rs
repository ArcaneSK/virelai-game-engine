use std::collections::HashMap;
use crate::animation::Animation;

pub struct AnimationStateMachine {
    states: HashMap<String, Animation>,
    current: String,
    elapsed: f32,
}

impl AnimationStateMachine {
    pub fn new(initial_state: &str) -> Self {
        Self { states: HashMap::new(), current: initial_state.to_string(), elapsed: 0.0 }
    }

    pub fn add_state(&mut self, name: &str, animation: Animation) {
        self.states.insert(name.to_string(), animation);
    }

    pub fn current_state(&self) -> &str { &self.current }
    pub fn elapsed(&self) -> f32 { self.elapsed }

    pub fn set_state(&mut self, name: &str) {
        if name == self.current || !self.states.contains_key(name) { return; }
        self.current = name.to_string();
        self.elapsed = 0.0;
    }

    pub fn update(&mut self, dt: f32) { self.elapsed += dt; }

    pub fn current_frame(&self) -> Option<usize> {
        self.states.get(&self.current).map(|anim| anim.frame_at(self.elapsed))
    }
}
