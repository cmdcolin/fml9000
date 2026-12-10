use rodio::source::SeekError;
use rodio::{nz, ChannelCount, SampleRate, Source};
use std::io::Read;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};
use std::time::Duration;

const SAMPLE_RATE: SampleRate = nz!(48_000);
const CHANNELS: ChannelCount = nz!(2);
const CHUNK_BYTES: u64 = 16 * 1024;
const BUFFERED_CHUNKS: usize = 256;
const SILENCE_SAMPLES: usize = 960;
const START_TIMEOUT: Duration = Duration::from_secs(20);
const RECONNECT: [&str; 6] = [
    "-reconnect",
    "1",
    "-reconnect_streamed",
    "1",
    "-reconnect_delay_max",
    "5",
];

fn forward(mut output: ChildStdout, chunks: SyncSender<Vec<f32>>) {
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        let read = Read::by_ref(&mut output)
            .take(CHUNK_BYTES)
            .read_to_end(&mut bytes);
        let samples: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        if read.is_err() || samples.is_empty() || chunks.send(samples).is_err() {
            break;
        }
    }
}

struct Ffmpeg {
    child: Child,
    chunks: Receiver<Vec<f32>>,
}

impl Ffmpeg {
    fn start(input: &str, from: Duration) -> Result<Self, String> {
        let reconnect: &[&str] = if input.starts_with("http") {
            &RECONNECT
        } else {
            &[]
        };
        let mut child = Command::new("ffmpeg")
            .args(["-v", "error", "-nostdin"])
            .args(reconnect)
            .args(["-ss", &from.as_secs_f64().to_string(), "-i", input])
            .args(["-vn", "-f", "f32le", "-ac", &CHANNELS.to_string()])
            .args(["-ar", &SAMPLE_RATE.to_string(), "-"])
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to run ffmpeg: {e}"))?;
        let output = child.stdout.take().ok_or("ffmpeg has no output")?;
        let (sender, chunks) = sync_channel(BUFFERED_CHUNKS);
        std::thread::spawn(move || forward(output, sender));
        Ok(Self { child, chunks })
    }
}

impl Drop for Ffmpeg {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Stream {
    input: String,
    duration: Option<Duration>,
    ffmpeg: Ffmpeg,
    chunk: std::vec::IntoIter<f32>,
}

impl Stream {
    pub fn open(input: &str, duration: Option<Duration>) -> Result<Self, String> {
        let ffmpeg = Ffmpeg::start(input, Duration::ZERO)?;
        let first = ffmpeg
            .chunks
            .recv_timeout(START_TIMEOUT)
            .map_err(|_| "ffmpeg produced no audio")?;
        Ok(Self {
            input: input.to_string(),
            duration,
            ffmpeg,
            chunk: first.into_iter(),
        })
    }

    pub fn youtube(video_id: &str) -> Result<Self, String> {
        let output = Command::new("yt-dlp")
            .args(["-f", "bestaudio", "--no-warnings", "--socket-timeout", "15"])
            .args(["--print", "%(duration)s", "--print", "urls"])
            .arg(format!("https://www.youtube.com/watch?v={video_id}"))
            .output()
            .map_err(|e| format!("Failed to run yt-dlp: {e}"))?;
        let printed = String::from_utf8_lossy(&output.stdout);
        let mut lines = printed.lines();
        match (output.status.success(), lines.next(), lines.next()) {
            (true, Some(seconds), Some(url)) => Self::open(
                url,
                seconds.parse().ok().map(Duration::from_secs_f64),
            ),
            _ => Err(format!(
                "yt-dlp error: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )),
        }
    }
}

impl Iterator for Stream {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.chunk.next().or_else(|| {
            self.chunk = match self.ffmpeg.chunks.try_recv() {
                Ok(samples) => samples,
                Err(TryRecvError::Empty) => vec![0.0; SILENCE_SAMPLES],
                Err(TryRecvError::Disconnected) => Vec::new(),
            }
            .into_iter();
            self.chunk.next()
        })
    }
}

impl Source for Stream {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        CHANNELS
    }

    fn sample_rate(&self) -> SampleRate {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        self.duration
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        Ffmpeg::start(&self.input, position)
            .map(|ffmpeg| {
                self.ffmpeg = ffmpeg;
                self.chunk = Vec::new().into_iter();
            })
            .map_err(|e| SeekError::Other(std::sync::Arc::new(std::io::Error::other(e))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opus_tone(name: &str) -> String {
        let path = std::env::temp_dir().join(format!("fml9000-{name}-{}.opus", std::process::id()));
        let path = path.to_string_lossy().into_owned();
        let status = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=2", &path])
            .status()
            .unwrap();
        assert!(status.success());
        path
    }

    fn audible_seconds(stream: Stream) -> f32 {
        let audible = stream.filter(|s| s.abs() > 0.001).count();
        audible as f32 / (SAMPLE_RATE.get() * u32::from(CHANNELS.get())) as f32
    }

    #[test]
    fn plays_opus_to_the_end() {
        let path = opus_tone("play");
        let seconds = audible_seconds(Stream::open(&path, None).unwrap());
        std::fs::remove_file(path).unwrap();
        assert!((seconds - 2.0).abs() < 0.1, "{seconds}");
    }

    #[test]
    fn seeking_skips_ahead() {
        let path = opus_tone("seek");
        let mut stream = Stream::open(&path, None).unwrap();
        stream.try_seek(Duration::from_millis(1500)).unwrap();
        let seconds = audible_seconds(stream);
        std::fs::remove_file(path).unwrap();
        assert!((seconds - 0.5).abs() < 0.1, "{seconds}");
    }
}
