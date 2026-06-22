# flamegraph-example

Example code for the article [Flamegraph : trouver où le CPU brûle](https://www.julienrollin.com/posts/flamegraph-profiling/).

Three binaries that process a folder of CSV files and report per-column stats:

- `slow` — recompiles a `Regex` on every line (intentional bottleneck)
- `mid` — uses `str::split`, still single-threaded (isolates the parsing fix)
- `fast` — uses `str::split` + `rayon::par_iter`

Shared logic (`Stats`, file processing, reporting) lives in `src/lib.rs`; each binary
differs only in its `parse_csv_line` and the iterator (`iter` vs `par_iter`).

Parsing is naive comma splitting, not RFC 4180: quoted fields and embedded commas
are not handled. Fine for the generated data; do not reuse on arbitrary CSV.

All three take an optional repeat count as a second arg (default `1`), so the
benchmark loop is identical across versions:

## Usage

```bash
# Generate test data (50 files × 100 000 rows)
bash gen_data.sh 50 100000

# Run and time all versions (optional 2nd arg repeats the run, default 1)
cargo build --profile bench
time ./target/release/slow ./data/
time ./target/release/mid ./data/
time ./target/release/fast ./data/

# Profile slow with cargo-flamegraph (requires sudo on macOS)
cargo flamegraph --profile bench --bin slow -- ./data/

# Or without sudo, using macOS sample + inferno
./target/release/slow ./data/ &
sample $! 20 -f sample.txt
inferno-collapse-sample sample.txt | inferno-flamegraph > flamegraph.svg
```

## Results (50 files × 100 000 rows, Apple M-series)

| Binary | Wall time | CPU   | vs previous   |
|--------|-----------|-------|---------------|
| slow   | ~101.8 s  | 99 %  |               |
| mid    | ~0.6 s    | 93 %  | ~155× (split) |
| fast   | ~0.1 s    | 655 % | ~6× (rayon)   |

## Flamegraphs

`slow` — almost all time in `Regex::new` (recompiled per line):

![slow flamegraph](docs/flamegraph-slow.svg)

`mid` — regex gone, time now spread across `read_to_string` and parsing:

![mid flamegraph](docs/flamegraph-mid.svg)

`fast` — work fanned out across threads via `rayon`:

![fast flamegraph](docs/flamegraph-fast.svg)
