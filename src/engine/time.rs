use std::time::{Duration, Instant};

pub(crate) struct Time {
    second_start: Instant,
    target_frame_time: Duration,
    previous_frame_start: Instant,
    fps_count: u32,
}

impl Time {
    pub(crate) fn new(target_frame_time: Duration) -> Self {
        let second_start = Instant::now();
        let previous_frame_start = second_start;
        let fps_count: u32 = 0;

        Self {
            second_start,
            target_frame_time,
            previous_frame_start,
            fps_count,
        }
    }
}
