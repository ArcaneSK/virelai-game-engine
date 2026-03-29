#[derive(Debug, Clone)]
pub struct AnimFrame {
    pub frame_index: usize,
    pub duration: f32,
}

pub struct Animation {
    frames: Vec<AnimFrame>,
    total_duration: f32,
    looping: bool,
}

impl Animation {
    pub fn new(frames: Vec<AnimFrame>, looping: bool) -> Self {
        let total_duration = frames.iter().map(|f| f.duration).sum();
        Self { frames, total_duration, looping }
    }

    pub fn frame_count(&self) -> usize { self.frames.len() }
    pub fn looping(&self) -> bool { self.looping }
    pub fn total_duration(&self) -> f32 { self.total_duration }

    pub fn frame_at(&self, elapsed: f32) -> usize {
        if self.frames.is_empty() { return 0; }
        let t = if self.looping && self.total_duration > 0.0 {
            elapsed % self.total_duration
        } else {
            elapsed
        };
        let mut accumulated = 0.0;
        for frame in &self.frames {
            accumulated += frame.duration;
            if t < accumulated { return frame.frame_index; }
        }
        self.frames.last().map(|f| f.frame_index).unwrap_or(0)
    }

    pub fn is_finished(&self, elapsed: f32) -> bool {
        !self.looping && elapsed >= self.total_duration
    }
}
