//! Records what Wine's programs use while they run: processor, memory and graphics processor.
//! It only reads from the system (`ps`, `ioreg`, `date`); the samples go to `perf.csv` in the
//! environment's folder. The frame rate is not visible from outside a game and is not recorded.
use crate::env::Env;
use crate::paths::DataDir;
use anyhow::{Result, bail};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const HEADER: &str = "time,processes,cpu_percent,memory_mb,gpu_percent,gpu_memory_mb";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub processes: u32,
    /// Sum over Wine's processes; 100 is one processor core fully used.
    pub cpu_percent: f32,
    pub memory_mb: u64,
    /// Load of the whole graphics processor, not only Wine's share.
    pub gpu_percent: Option<u32>,
    pub gpu_memory_mb: Option<u64>,
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Summary {
    pub samples: usize,
    pub cpu_percent_average: f64,
    pub cpu_percent_peak: f64,
    pub memory_mb_peak: u64,
    pub gpu_percent_average: Option<u32>,
    pub gpu_percent_peak: Option<u32>,
    pub file: PathBuf,
}

/// Sums Wine's processes in the output of `ps -xo pcpu=,rss=,command=` (this user's processes).
// shortcut: counts every Wine process of this user, not only this environment's, because `ps`
// shows a Wine program by its Windows path only; attribute per environment once two run at once
fn parse_ps(text: &str) -> (u32, f32, u64) {
    let (mut n, mut cpu, mut kib) = (0, 0.0, 0);
    for line in text.lines() {
        let mut parts = line.trim_start().splitn(2, char::is_whitespace);
        let pcpu = parts.next().and_then(|v| v.parse::<f32>().ok());
        let mut parts = parts
            .next()
            .unwrap_or("")
            .trim_start()
            .splitn(2, char::is_whitespace);
        let rss = parts.next().and_then(|v| v.parse::<u64>().ok());
        let command = parts.next().unwrap_or("").trim_start().as_bytes();
        let windows_path =
            command.len() > 2 && command[0].is_ascii_alphabetic() && command[1..3] == *b":\\";
        let wine = windows_path || command.ends_with(b"/Wine/bin/wineserver");
        if let (Some(pcpu), Some(rss), true) = (pcpu, rss, wine) {
            n += 1;
            cpu += pcpu;
            kib += rss;
        }
    }
    (n, cpu, kib / 1024)
}

/// Reads load and memory of the graphics processor from `ioreg -r -d 1 -c IOAccelerator`.
fn parse_gpu(text: &str) -> (Option<u32>, Option<u64>) {
    let number = |key: &str| {
        let rest = &text[text.find(key)? + key.len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits.parse::<u64>().ok()
    };
    (
        number("\"Device Utilization %\"=").map(|v| v as u32),
        number("\"In use system memory\"=").map(|v| v / 1_048_576),
    )
}

fn summary(samples: &[Sample], file: PathBuf) -> Summary {
    let gpu: Vec<u32> = samples.iter().filter_map(|s| s.gpu_percent).collect();
    let cpu: Vec<f64> = samples.iter().map(|s| f64::from(s.cpu_percent)).collect();
    // one decimal is all the measurement is good for
    let round = |v: f64| (v * 10.0).round() / 10.0;
    Summary {
        samples: samples.len(),
        cpu_percent_average: round(cpu.iter().sum::<f64>() / cpu.len().max(1) as f64),
        cpu_percent_peak: round(cpu.iter().copied().fold(0.0, f64::max)),
        memory_mb_peak: samples.iter().map(|s| s.memory_mb).max().unwrap_or(0),
        gpu_percent_average: (!gpu.is_empty()).then(|| gpu.iter().sum::<u32>() / gpu.len() as u32),
        gpu_percent_peak: gpu.iter().copied().max(),
        file,
    }
}

fn csv_line(time: &str, s: &Sample) -> String {
    let opt = |v: Option<u64>| v.map(|v| v.to_string()).unwrap_or_default();
    format!(
        "{time},{},{:.1},{},{},{}",
        s.processes,
        s.cpu_percent,
        s.memory_mb,
        opt(s.gpu_percent.map(u64::from)),
        opt(s.gpu_memory_mb)
    )
}

fn output(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn sample() -> Sample {
    let (processes, cpu_percent, memory_mb) =
        parse_ps(&output("ps", &["-xo", "pcpu=,rss=,command="]));
    let (gpu_percent, gpu_memory_mb) =
        parse_gpu(&output("ioreg", &["-r", "-d", "1", "-c", "IOAccelerator"]));
    Sample {
        processes,
        cpu_percent,
        memory_mb,
        gpu_percent,
        gpu_memory_mb,
    }
}

/// Take a sample every `interval` until no Wine program runs any more or `max` samples are
/// taken, and append them to the environment's `perf.csv`.
pub fn record(data: &DataDir, env: &Env, interval: Duration, max: Option<u32>) -> Result<Summary> {
    record_with(data, env, interval, max, sample)
}

fn record_with(
    data: &DataDir,
    env: &Env,
    interval: Duration,
    max: Option<u32>,
    sample: impl Fn() -> Sample,
) -> Result<Summary> {
    let file = data.guard(&env.path.join("perf.csv"))?;
    let mut samples = Vec::new();
    let mut out = None;
    loop {
        let s = sample();
        if s.processes == 0 {
            break;
        }
        if out.is_none() {
            let new = !file.exists();
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&file)?;
            if new {
                writeln!(f, "{HEADER}")?;
            }
            out = Some(f);
        }
        let time = output("date", &["+%Y-%m-%d %H:%M:%S"]);
        writeln!(
            out.as_mut().expect("opened above"),
            "{}",
            csv_line(time.trim(), &s)
        )?;
        samples.push(s);
        if max.is_some_and(|m| samples.len() as u32 >= m) {
            break;
        }
        std::thread::sleep(interval);
    }
    if samples.is_empty() {
        bail!("no Wine program is running; start Steam first");
    }
    Ok(summary(&samples, file))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PS: &str = r"  0.0  1024 /sbin/launchd
 12.5 204800 C:\Program Files (x86)\Steam\steam.exe -silent
  0.6  10240 /Users/u/Library/Application Support/Torkel/runtimes/rt/Wine/bin/wineserver
 30.0 409600 C:\Program Files (x86)\Steam\bin\cef\cef.win64\steamwebhelper.exe --type=gpu-process
151.5  20480 /System/Library/corespotlightd
broken line
";

    #[test]
    fn ps_counts_only_wine_processes() {
        let (n, cpu, mem) = parse_ps(PS);
        assert_eq!(n, 3);
        assert!((cpu - 43.1).abs() < 0.01, "{cpu}");
        assert_eq!(mem, 610); // 624640 KiB
        assert_eq!(parse_ps(""), (0, 0.0, 0));
    }

    #[test]
    fn gpu_values_are_read() {
        let io = r#"    "PerformanceStatistics" = {"In use system memory"=1180450816,"Device Utilization %"=8,"Renderer Utilization %"=7}"#;
        assert_eq!(parse_gpu(io), (Some(8), Some(1125)));
        assert_eq!(parse_gpu("no accelerator"), (None, None));
    }

    #[test]
    fn summary_and_csv() {
        let a = Sample {
            processes: 2,
            cpu_percent: 50.0,
            memory_mb: 800,
            gpu_percent: Some(20),
            gpu_memory_mb: Some(1000),
        };
        let b = Sample {
            processes: 3,
            cpu_percent: 150.0,
            memory_mb: 600,
            gpu_percent: None,
            gpu_memory_mb: None,
        };
        let s = summary(&[a, b], PathBuf::from("perf.csv"));
        assert_eq!(s.samples, 2);
        assert_eq!(s.cpu_percent_average, 100.0);
        assert_eq!(s.cpu_percent_peak, 150.0);
        assert_eq!(s.memory_mb_peak, 800);
        // a sample without a graphics value does not pull the average down
        assert_eq!(s.gpu_percent_average, Some(20));
        assert_eq!(s.gpu_percent_peak, Some(20));
        assert_eq!(csv_line("t", &a), "t,2,50.0,800,20,1000");
        assert_eq!(csv_line("t", &b), "t,3,150.0,600,,");
        assert_eq!(
            HEADER.split(',').count(),
            csv_line("t", &b).split(',').count()
        );
    }

    #[test]
    fn record_refuses_when_nothing_runs() {
        // no Wine process in an empty listing: nothing is written
        let (_t, d) = crate::env::tests::fake();
        let e = crate::env::create(&d, "main", "rt").unwrap();
        let err = record_with(&d, &e, Duration::ZERO, Some(1), Sample::default).unwrap_err();
        assert!(err.to_string().contains("no Wine program is running"));
        assert!(!e.path.join("perf.csv").exists());

        let one = Sample {
            processes: 1,
            ..Sample::default()
        };
        let s = record_with(&d, &e, Duration::ZERO, Some(2), || one).unwrap();
        assert_eq!(s.samples, 2);
        let csv = std::fs::read_to_string(e.path.join("perf.csv")).unwrap();
        assert_eq!(csv.lines().count(), 3);
        assert_eq!(csv.lines().next(), Some(HEADER));
        // a second recording appends and writes no second header
        record_with(&d, &e, Duration::ZERO, Some(1), || one).unwrap();
        let csv = std::fs::read_to_string(e.path.join("perf.csv")).unwrap();
        assert_eq!(csv.lines().count(), 4);
    }
}
