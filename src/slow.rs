use csv_report::{csv_entries, parse_args, process_file, read_headers, write_report, Stats};
use regex::Regex;

// Intentional bottleneck: regex recompiled on every line.
fn parse_csv_line(line: &str, stats: &mut [Stats]) {
    let re = Regex::new(r"[^,]+").unwrap();
    for (i, m) in re.find_iter(line).enumerate() {
        if i >= stats.len() {
            break;
        }
        if let Ok(v) = m.as_str().trim().parse::<f64>() {
            stats[i].update(v);
        }
    }
}

fn main() {
    let (dir, repeat) = parse_args();
    let entries = csv_entries(&dir);
    let headers = read_headers(&entries[0]);

    for _ in 0..repeat {
        // Sequential, regex per line: this is the version you profile first.
        let all_stats: Vec<Vec<Stats>> = entries
            .iter()
            .map(|p| process_file(p, &parse_csv_line))
            .collect();
        write_report(&all_stats, &headers);
    }
}
