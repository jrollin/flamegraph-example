use csv_report::{csv_entries, parse_args, process_file, read_headers, write_report, Stats};
use rayon::prelude::*;

// Direct split: no regex, no per-line allocation.
fn parse_csv_line(line: &str, stats: &mut [Stats]) {
    for (i, field) in line.split(',').enumerate() {
        if i >= stats.len() {
            break;
        }
        if let Ok(v) = field.trim().parse::<f64>() {
            stats[i].update(v);
        }
    }
}

fn main() {
    let (dir, repeat) = parse_args();
    let entries = csv_entries(&dir);
    let headers = read_headers(&entries[0]);

    for _ in 0..repeat {
        // par_iter: each file processed independently on its own thread.
        let all_stats: Vec<Vec<Stats>> = entries
            .par_iter()
            .map(|p| process_file(p, &parse_csv_line))
            .collect();
        write_report(&all_stats, &headers);
    }
}
