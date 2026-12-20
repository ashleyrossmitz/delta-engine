use std::time::{Duration, Instant};

pub(crate) struct Time {
    pub(crate) second_start: Instant,
    pub(crate) debug_start: Instant,
    target_frame_time: Duration,
    previous_frame_start: Instant,
    fps_count: u32,
}

impl Time {
    pub(crate) fn new(target_frame_time: Duration) -> Self {
        let second_start = Instant::now();
        let debug_start = Instant::now();
        let previous_frame_start = second_start;
        let fps_count: u32 = 0;

        Self {
            second_start,
            debug_start,
            target_frame_time,
            previous_frame_start,
            fps_count,
        }
    }

    pub(crate) fn begin_frame(&mut self) -> f64 {
        let now = Instant::now();
        let mut delta_time = (now - self.previous_frame_start).as_secs_f64();

        if delta_time > 0.05 {
            delta_time = 0.05;
        }

        self.previous_frame_start = now;

        delta_time
    }

    pub(crate) fn show_fps(&mut self) {
        let now = Instant::now();
        let second_elapsed = (now - self.second_start).as_secs_f64();

        if second_elapsed >= 1.0 {
            println!("FPS: {}", self.fps_count);
            self.fps_count = 0;
            self.second_start = now;
        }

        self.fps_count += 1;
    }

    pub(crate) fn frame_limit(&self, frame_start: Instant) {
        let frame_work_duration = frame_start.elapsed();
        if frame_work_duration < self.target_frame_time {
            std::thread::sleep(self.target_frame_time - frame_work_duration);
        }
    }
}
