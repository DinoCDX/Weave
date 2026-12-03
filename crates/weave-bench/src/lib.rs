pub mod fixture;
pub mod render_fixture;
pub mod zones;

use std::fmt;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub runs: usize,
    pub min: Duration,
    pub median: Duration,
    pub max: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BenchError {
    NoSamples,
    Duplicate(String),
    Io(String),
}

impl fmt::Display for BenchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSamples => write!(f, "a benchmark needs at least one timed run"),
            Self::Duplicate(id) => write!(
                f,
                "benchmark {id} is already recorded; entries are never edited, record a new ID"
            ),
            Self::Io(reason) => write!(f, "the benchmark log could not be written: {reason}"),
        }
    }
}

impl std::error::Error for BenchError {}

pub fn summarise(samples: &mut [Duration]) -> Result<Stats, BenchError> {
    if samples.is_empty() {
        return Err(BenchError::NoSamples);
    }
    samples.sort_unstable();
    let n = samples.len();
    let median = if n % 2 == 1 {
        samples[n / 2]
    } else {
        (samples[n / 2 - 1] + samples[n / 2]) / 2
    };
    Ok(Stats {
        runs: n,
        min: samples[0],
        median,
        max: samples[n - 1],
    })
}

pub fn measure<F: FnMut()>(warmup: usize, runs: usize, mut work: F) -> Result<Stats, BenchError> {
    for _ in 0..warmup {
        work();
    }
    let mut samples = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        work();
        samples.push(start.elapsed());
    }
    summarise(&mut samples)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostInfo {
    pub cpu: String,
    pub logical_cores: usize,
    pub memory: String,
    pub os: String,
}

pub fn host_info() -> HostInfo {
    let cpu =
        read_first_field("/proc/cpuinfo", "model name").unwrap_or_else(|| "unknown CPU".to_owned());
    let memory = read_first_field("/proc/meminfo", "MemTotal")
        .map(format_kib)
        .unwrap_or_else(|| "unknown memory".to_owned());
    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    HostInfo {
        cpu,
        logical_cores,
        memory,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
    }
}

fn read_first_field(path: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then(|| value.trim().to_owned())
    })
}

fn format_kib(text: String) -> String {
    let kib: f64 = text
        .split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    format!("{:.1} GiB RAM", kib / 1024.0 / 1024.0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub command: String,
    pub hardware: HostInfo,
    pub date: String,
    pub result: String,
}

impl Entry {
    pub fn new(id: &str, title: &str, command: &str, result: &str) -> Self {
        Self {
            id: id.to_owned(),
            title: title.to_owned(),
            command: command.to_owned(),
            hardware: host_info(),
            date: today(),
            result: result.to_owned(),
        }
    }

    pub fn render(&self) -> String {
        format!(
            "\n### {}: {}\n\n- Recorded: {}\n- Command: `{}`\n- Hardware: {}; {} logical cores; {}; {}\n- Result: {}\n",
            self.id,
            self.title,
            self.date,
            self.command,
            self.hardware.cpu,
            self.hardware.logical_cores,
            self.hardware.memory,
            self.hardware.os,
            self.result
        )
    }
}

pub fn append_entry(log: &Path, entry: &Entry) -> Result<(), BenchError> {
    let existing = match std::fs::File::open(log) {
        Ok(mut file) => {
            let mut text = String::new();
            file.read_to_string(&mut text)
                .map_err(|e| BenchError::Io(e.to_string()))?;
            text
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(BenchError::Io(error.to_string())),
    };
    let heading = format!("### {}:", entry.id);
    if existing.contains(&heading) {
        return Err(BenchError::Duplicate(entry.id.clone()));
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|e| BenchError::Io(e.to_string()))?;
    file.write_all(entry.render().as_bytes())
        .map_err(|e| BenchError::Io(e.to_string()))
}

pub fn today() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn next_run_id(log: &str, prefix: &str) -> String {
    let highest = log
        .lines()
        .filter_map(|line| line.strip_prefix("### "))
        .filter_map(|rest| rest.split(':').next())
        .filter_map(|id| id.strip_prefix(prefix))
        .filter_map(|number| number.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{:03}", highest + 1)
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_run_id_follows_the_highest_existing_one_for_the_prefix() {
        let log = "### R-001: a\n\n### R-007: b\n\n### C-009: c\n";
        assert_eq!(next_run_id(log, "R-"), "R-008");
        assert_eq!(next_run_id("", "R-"), "R-001");
        assert_eq!(next_run_id("### C-004: x", "R-"), "R-001");
    }

    fn temp_log(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("weave-bench-{}-{}", std::process::id(), name));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("benchmarks.md");
        let _ = std::fs::remove_file(&path);
        path
    }

    fn sample_host() -> HostInfo {
        HostInfo {
            cpu: "test CPU".to_owned(),
            logical_cores: 1,
            memory: "4.0 GiB RAM".to_owned(),
            os: "linux x86_64".to_owned(),
        }
    }

    #[test]
    fn summary_gives_min_median_and_max_for_odd_and_even_counts() {
        let mut odd = [
            Duration::from_micros(5),
            Duration::from_micros(1),
            Duration::from_micros(3),
        ];
        let s = summarise(&mut odd).expect("summarises");
        assert_eq!(
            (s.runs, s.min, s.median, s.max),
            (
                3,
                Duration::from_micros(1),
                Duration::from_micros(3),
                Duration::from_micros(5)
            )
        );
        let mut even = [
            Duration::from_micros(4),
            Duration::from_micros(2),
            Duration::from_micros(8),
            Duration::from_micros(6),
        ];
        let s = summarise(&mut even).expect("summarises");
        assert_eq!(s.median, Duration::from_micros(5));
    }

    #[test]
    fn an_empty_measurement_is_an_error_not_a_zero() {
        assert_eq!(summarise(&mut []), Err(BenchError::NoSamples));
    }

    #[test]
    fn measure_runs_warmup_and_timed_iterations_separately() {
        let mut calls = 0usize;
        let stats = measure(3, 5, || calls += 1).expect("measures");
        assert_eq!(calls, 8);
        assert_eq!(stats.runs, 5);
        assert!(stats.min <= stats.median && stats.median <= stats.max);
    }

    #[test]
    fn civil_dates_match_known_days() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        assert_eq!(civil_from_days(20_787), (2026, 11, 30));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn a_new_entry_is_appended_and_earlier_text_is_unchanged() {
        let path = temp_log("append");
        let first = Entry {
            id: "T-001".to_owned(),
            title: "first".to_owned(),
            command: "cargo run".to_owned(),
            hardware: sample_host(),
            date: "2026-11-30".to_owned(),
            result: "1 ms".to_owned(),
        };
        append_entry(&path, &first).expect("first entry");
        let before = std::fs::read_to_string(&path).expect("reads");
        let second = Entry {
            id: "T-002".to_owned(),
            title: "second".to_owned(),
            result: "2 ms".to_owned(),
            ..first.clone()
        };
        append_entry(&path, &second).expect("second entry");
        let after = std::fs::read_to_string(&path).expect("reads");
        assert!(
            after.starts_with(&before),
            "earlier entries are byte-for-byte unchanged"
        );
        assert!(after.contains("### T-002: second"));
    }

    #[test]
    fn a_duplicate_id_is_refused_and_the_log_is_untouched() {
        let path = temp_log("duplicate");
        let entry = Entry {
            id: "T-010".to_owned(),
            title: "once".to_owned(),
            command: "cmd".to_owned(),
            hardware: sample_host(),
            date: "2026-11-30".to_owned(),
            result: "x".to_owned(),
        };
        append_entry(&path, &entry).expect("first");
        let before = std::fs::read_to_string(&path).expect("reads");
        assert_eq!(
            append_entry(&path, &entry),
            Err(BenchError::Duplicate("T-010".to_owned()))
        );
        assert_eq!(std::fs::read_to_string(&path).expect("reads"), before);
    }

    #[test]
    fn host_info_always_reports_a_core_count_and_an_os() {
        let host = host_info();
        assert!(host.logical_cores >= 1);
        assert!(host.os.contains(std::env::consts::OS));
    }
}
