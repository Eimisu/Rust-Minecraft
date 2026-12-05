pub mod chunk_fixture;

use std::fs::OpenOptions;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::time::{Duration, Instant};

pub const WIDTH: u32 = 1536;
pub const HEIGHT: u32 = 1024;
pub const BACKGROUND: [f32; 4] = [0.035, 0.055, 0.075, 1.0];
pub const CAMERA_Z: f32 = 3.0;
pub const CAMERA_FAR: f32 = 10.0;
pub const WARMUP: Duration = Duration::from_secs(2);
pub const SAMPLE_TIME: Duration = Duration::from_secs(10);
pub const QUAD_VERTEX_COUNT: usize = 6;

pub fn quad_positions([width, height]: [f32; 2]) -> [[f32; 3]; QUAD_VERTEX_COUNT] {
    let (x, y) = (width * 0.5, height * 0.5);
    let (bottom_left, bottom_right, top_right, top_left) =
        ([-x, -y, 0.0], [x, -y, 0.0], [x, y, 0.0], [-x, y, 0.0]);
    [
        bottom_left,
        bottom_right,
        top_right,
        bottom_left,
        top_right,
        top_left,
    ]
}

#[derive(Clone, Copy)]
pub struct Layer {
    pub center: [f32; 3],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

pub const OPAQUE: [Layer; 2] = [
    Layer {
        center: [-0.18, 0.10, 0.25],
        size: [0.90, 0.92],
        color: [0.53, 0.29, 0.12, 1.0],
    },
    Layer {
        center: [0.17, -0.05, -0.25],
        size: [1.32, 1.12],
        color: [0.18, 0.55, 0.23, 1.0],
    },
];

pub fn glass(elapsed: Duration) -> Layer {
    let z = if (elapsed.as_millis() / 500).is_multiple_of(2) {
        0.55
    } else {
        0.0
    };
    Layer {
        center: [0.02, -0.09, z],
        size: [0.62, 0.56],
        color: [0.18, 0.60, 0.90, 0.45],
    }
}

#[derive(Default)]
pub struct Frames {
    first: Option<Instant>,
    previous: Option<Instant>,
    intervals: Vec<(Duration, Duration)>,
}

impl Frames {
    pub fn elapsed(&self) -> Duration {
        self.first.map_or(Duration::ZERO, |first| first.elapsed())
    }

    pub fn sample(&mut self, now: Instant) -> bool {
        let first = *self.first.get_or_insert(now);
        let elapsed = now.duration_since(first);
        if let Some(previous) = self.previous.replace(now) {
            if previous.duration_since(first) >= WARMUP {
                self.intervals
                    .push((elapsed - WARMUP, now.duration_since(previous)));
            } else if elapsed >= WARMUP {
                eprintln!("probe_sample_started");
            }
        }
        elapsed >= WARMUP + SAMPLE_TIME
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        if self.intervals.is_empty() {
            return Err(io::Error::other("no measured frame intervals"));
        }
        let mut output =
            BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);
        writeln!(output, "elapsed_s,frame_ms")?;
        for (elapsed, interval) in &self.intervals {
            writeln!(
                output,
                "{:.9},{:.6}",
                elapsed.as_secs_f64(),
                interval.as_secs_f64() * 1000.0
            )?;
        }
        output.flush()?;
        eprintln!("probe_complete samples={}", self.intervals.len());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_intervals_exclude_warmup_and_cover_the_fixed_window() {
        let start = Instant::now();
        let mut frames = Frames::default();
        assert!(!frames.sample(start));
        assert!(!frames.sample(start + WARMUP));
        assert!(frames.intervals.is_empty());
        for step in 1..=200 {
            let elapsed = Duration::from_millis(step * 50);
            assert_eq!(
                frames.sample(start + WARMUP + elapsed),
                elapsed == SAMPLE_TIME
            );
        }
        assert_eq!(frames.intervals.len(), 200);
        assert_eq!(frames.intervals.first().unwrap().1.as_millis(), 50);
        assert_eq!(frames.intervals.last().unwrap().0, SAMPLE_TIME);
    }

    #[test]
    fn glass_alternates_between_front_and_partial_occlusion() {
        let front = glass(Duration::ZERO);
        let between = glass(Duration::from_millis(500));
        assert_eq!(glass(Duration::from_millis(499)).center, front.center);
        assert_eq!(glass(Duration::from_millis(999)).center, between.center);
        assert_eq!(glass(Duration::from_secs(1)).center, front.center);
        assert_eq!(front.center[..2], between.center[..2]);
        assert!(front.center[2] > OPAQUE[0].center[2]);
        assert!(OPAQUE[0].center[2] > between.center[2]);
        assert!(between.center[2] > OPAQUE[1].center[2]);
        assert!((0.0..1.0).contains(&front.color[3]));

        let covers = |layer: Layer, x: f32| {
            (x - layer.center[0]).abs() < layer.size[0] * 0.5
                && layer.center[1].abs() < layer.size[1] * 0.5
        };
        assert!(covers(between, 0.0) && covers(OPAQUE[0], 0.0) && covers(OPAQUE[1], 0.0));
        assert!(covers(between, 0.30) && !covers(OPAQUE[0], 0.30) && covers(OPAQUE[1], 0.30));
    }
}
