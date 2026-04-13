/// Performance statistics updated each frame.
#[derive(Debug, Clone, Copy)]
pub struct PerfStats {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub draw_calls: u32,
    pub texture_count: u32,
}

/// Smoothing factor for exponential moving average (0.0-1.0).
/// Higher = more responsive, lower = smoother.
const EMA_ALPHA: f32 = 0.1;

impl PerfStats {
    pub fn new() -> Self {
        Self {
            fps: 0.0,
            frame_time_ms: 0.0,
            draw_calls: 0,
            texture_count: 0,
        }
    }

    /// Update stats for the current frame.
    /// - `dt` -- frame delta time in seconds
    /// - `draw_calls` -- number of DrawCommands queued this frame
    /// - `texture_count` -- number of loaded textures
    pub fn update(&mut self, dt: f32, draw_calls: u32, texture_count: u32) {
        self.frame_time_ms = dt * 1000.0;
        self.draw_calls = draw_calls;
        self.texture_count = texture_count;

        if dt > 0.0 {
            let instant_fps = 1.0 / dt;
            if self.fps == 0.0 {
                self.fps = instant_fps;
            } else {
                self.fps = self.fps * (1.0 - EMA_ALPHA) + instant_fps * EMA_ALPHA;
            }
        }
    }
}

impl Default for PerfStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_perf_stats_are_zeroed() {
        let stats = PerfStats::new();
        assert_eq!(stats.fps, 0.0);
        assert_eq!(stats.frame_time_ms, 0.0);
        assert_eq!(stats.draw_calls, 0);
        assert_eq!(stats.texture_count, 0);
    }

    #[test]
    fn update_calculates_fps_from_dt() {
        let mut stats = PerfStats::new();
        // 60 FPS = 16.67ms per frame
        stats.update(1.0 / 60.0, 42, 12);
        assert!((stats.fps - 60.0).abs() < 1.0);
        assert!((stats.frame_time_ms - 16.67).abs() < 0.1);
        assert_eq!(stats.draw_calls, 42);
        assert_eq!(stats.texture_count, 12);
    }

    #[test]
    fn fps_uses_exponential_moving_average() {
        let mut stats = PerfStats::new();
        // First update at 60 FPS
        stats.update(1.0 / 60.0, 10, 5);
        let fps_after_first = stats.fps;
        // Second update at 30 FPS
        stats.update(1.0 / 30.0, 10, 5);
        // Should be somewhere between 30 and 60 due to smoothing
        assert!(stats.fps > 30.0);
        assert!(stats.fps < fps_after_first);
    }

    #[test]
    fn update_with_zero_dt_does_not_panic() {
        let mut stats = PerfStats::new();
        stats.update(0.0, 0, 0);
        // fps should remain 0 or be handled gracefully
        assert!(stats.fps.is_finite());
    }
}
