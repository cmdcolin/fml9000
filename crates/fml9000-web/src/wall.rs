use rand::seq::SliceRandom;
use rustfft::{num_complex::Complex, FftPlanner};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

const SAMPLE_RATE: usize = 22050;
const FRAME: usize = 2048;
const EXCERPT_SECS: usize = 20;
const MIN_SECS: usize = 5;
const MIN_LOUDNESS_DB: f32 = -12.0;
const MAX_DRIFT_DB: f32 = 1.4;

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
}

fn std_dev(values: &[f32]) -> f32 {
    let m = mean(values);
    (values.iter().map(|v| (v - m).powi(2)).sum::<f32>() / values.len() as f32).sqrt()
}

fn decibels(power: f32) -> f32 {
    10.0 * (power + 1e-10).log10()
}

fn loudness(samples: &[f32]) -> f32 {
    let levels: Vec<f32> = samples
        .chunks_exact(SAMPLE_RATE / 2)
        .map(|c| decibels(c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32))
        .collect();
    mean(&levels)
}

fn band_edges() -> Vec<usize> {
    let (low, high, steps) = (5.0_f32, (FRAME / 2) as f32, 24);
    let mut edges: Vec<usize> = (0..=steps)
        .map(|i| (low * (high / low).powf(i as f32 / steps as f32)).round() as usize)
        .collect();
    edges.dedup();
    edges
}

fn drift(samples: &[f32]) -> f32 {
    let fft = FftPlanner::<f32>::new().plan_fft_forward(FRAME);
    let edges = band_edges();
    let frames: Vec<Vec<f32>> = samples
        .chunks_exact(FRAME)
        .map(|frame| {
            let mut buffer: Vec<Complex<f32>> = frame
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let phase = std::f32::consts::TAU * i as f32 / (FRAME - 1) as f32;
                    Complex::new(s * (0.5 - 0.5 * phase.cos()), 0.0)
                })
                .collect();
            fft.process(&mut buffer);
            edges
                .windows(2)
                .map(|e| buffer[e[0]..e[1]].iter().map(|c| c.norm_sqr()).sum())
                .collect()
        })
        .collect();

    let seconds: Vec<Vec<f32>> = frames
        .chunks_exact(SAMPLE_RATE / FRAME)
        .map(|group| {
            (0..edges.len() - 1)
                .map(|band| group.iter().map(|f| f[band]).sum::<f32>() / group.len() as f32)
                .collect()
        })
        .collect();

    let (weighted, total) = (0..edges.len() - 1).fold((0.0, 0.0), |(weighted, total), band| {
        let energy: Vec<f32> = seconds.iter().map(|s| s[band]).collect();
        let db: Vec<f32> = energy.iter().map(|e| decibels(*e)).collect();
        let weight = mean(&energy);
        (weighted + std_dev(&db) * weight, total + weight)
    });
    weighted / total
}

pub fn is_wall(samples: &[f32]) -> bool {
    loudness(samples) > MIN_LOUDNESS_DB && drift(samples) < MAX_DRIFT_DB
}

fn decode_excerpt(path: &str, duration_secs: i32) -> Option<Vec<f32>> {
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-ss", &(duration_secs / 3).to_string()])
        .args(["-t", &EXCERPT_SECS.to_string(), "-i", path])
        .args(["-ac", "1", "-ar", &SAMPLE_RATE.to_string(), "-f", "f32le", "-"])
        .output()
        .ok()?;
    let samples: Vec<f32> = output
        .stdout
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    (samples.len() >= SAMPLE_RATE * MIN_SECS).then_some(samples)
}

pub struct WallCache {
    path: Option<PathBuf>,
    known: Mutex<HashMap<String, bool>>,
}

impl WallCache {
    pub fn load() -> Self {
        let path = fml9000_core::settings::get_project_dirs()
            .map(|dirs| dirs.config_dir().join("walls.tsv"));
        let known = path
            .as_deref()
            .and_then(|p: &Path| File::open(p).ok())
            .map(|file| {
                BufReader::new(file)
                    .lines()
                    .map_while(Result::ok)
                    .filter_map(|line| {
                        line.split_once('\t')
                            .map(|(flag, filename)| (filename.to_string(), flag == "1"))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            path,
            known: Mutex::new(known),
        }
    }

    pub fn known(&self, filename: &str) -> Option<bool> {
        self.known.lock().unwrap().get(filename).copied()
    }

    pub fn check(&self, filename: &str, duration_secs: i32) -> Option<bool> {
        self.known(filename).or_else(|| {
            let wall = is_wall(&decode_excerpt(filename, duration_secs)?);
            self.remember(filename, wall);
            Some(wall)
        })
    }

    fn remember(&self, filename: &str, wall: bool) {
        let mut known = self.known.lock().unwrap();
        if known.insert(filename.to_string(), wall).is_none() {
            if let Some(path) = &self.path {
                let written = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .and_then(|mut f| writeln!(f, "{}\t{filename}", u8::from(wall)));
                if let Err(e) = written {
                    eprintln!("Failed to save wall cache: {e}");
                }
            }
        }
    }

    pub fn survey(&self) {
        let mut tracks = fml9000_core::load_tracks().unwrap_or_default();
        tracks.retain(|t| self.known(&t.filename).is_none() && Path::new(&t.filename).exists());
        tracks.shuffle(&mut rand::rng());
        println!("Listening for walls in {} tracks...", tracks.len());
        for track in &tracks {
            self.check(&track.filename, track.duration_seconds.unwrap_or(0));
        }
        let walls = self.known.lock().unwrap().values().filter(|w| **w).count();
        println!("Wall survey done: {walls} walls");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(amplitude: impl Fn(usize) -> f32) -> Vec<f32> {
        let mut seed = 1u32;
        (0..SAMPLE_RATE * EXCERPT_SECS)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * amplitude(i)
            })
            .collect()
    }

    #[test]
    fn loud_unchanging_noise_is_a_wall() {
        assert!(is_wall(&noise(|_| 0.9)));
    }

    #[test]
    fn quiet_noise_is_not_a_wall() {
        assert!(!is_wall(&noise(|_| 0.05)));
    }

    #[test]
    fn noise_that_comes_and_goes_is_not_a_wall() {
        assert!(!is_wall(&noise(|i| if (i / SAMPLE_RATE / 3) % 2 == 0 {
            0.9
        } else {
            0.2
        })));
    }
}
