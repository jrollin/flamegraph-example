use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Stats {
    pub count: u64,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            min: f64::MAX,
            max: f64::MIN,
            ..Default::default()
        }
    }

    pub fn update(&mut self, v: f64) {
        self.count += 1;
        self.sum += v;
        if v < self.min {
            self.min = v;
        }
        if v > self.max {
            self.max = v;
        }
    }

    pub fn merge(&mut self, other: &Stats) {
        self.count += other.count;
        self.sum += other.sum;
        if other.min < self.min {
            self.min = other.min;
        }
        if other.max > self.max {
            self.max = other.max;
        }
    }

    pub fn mean(&self) -> f64 {
        if self.count == 0 {
            return 0.0;
        }
        self.sum / self.count as f64
    }
}

/// Process one file into per-column stats, using the supplied per-line parser.
/// The parser is the only thing that differs between the slow/mid/fast binaries:
/// it pushes each line's values into `out` (positionally by column). Taking the
/// accumulator by `&mut` avoids any per-line allocation in the fast path.
pub fn process_file<P>(path: &Path, parse_line: &P) -> Vec<Stats>
where
    P: Fn(&str, &mut [Stats]),
{
    let content = fs::read_to_string(path).expect("failed to read file");
    let mut lines = content.lines();

    let header = match lines.next() {
        Some(h) => h,
        None => return vec![],
    };
    let ncols = header.split(',').count();
    let mut stats: Vec<Stats> = (0..ncols).map(|_| Stats::new()).collect();

    for line in lines {
        parse_line(line, &mut stats);
    }
    stats
}

pub fn write_report(all_stats: &[Vec<Stats>], headers: &[String]) {
    for (col, header) in headers.iter().enumerate() {
        let mut merged = Stats::new();
        for file_stats in all_stats {
            if let Some(s) = file_stats.get(col) {
                merged.merge(s);
            }
        }
        // A column with no numeric values keeps the sentinel min/max; report 0 instead.
        let (min, max) = if merged.count == 0 {
            (0.0, 0.0)
        } else {
            (merged.min, merged.max)
        };
        println!(
            "{}: count={} mean={:.2} min={:.2} max={:.2}",
            header,
            merged.count,
            merged.mean(),
            min,
            max
        );
    }
}

/// List the `.csv` files in `dir`. Exits the process with a message if none are found.
pub fn csv_entries(dir: &str) -> Vec<PathBuf> {
    let entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("cannot read dir")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "csv").unwrap_or(false))
        .collect();

    if entries.is_empty() {
        eprintln!("no CSV files found in {dir}");
        std::process::exit(0);
    }
    entries
}

/// Read the header row of the first file as trimmed column names.
pub fn read_headers(first: &Path) -> Vec<String> {
    let content = fs::read_to_string(first).expect("failed to read");
    content
        .lines()
        .next()
        .unwrap_or("")
        .split(',')
        .map(|s| s.trim().to_string())
        .collect()
}

/// Parse `dir` and `repeat` from CLI args, with defaults `./data` and `1`.
pub fn parse_args() -> (String, usize) {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "./data".into());
    let repeat: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    (dir, repeat)
}
