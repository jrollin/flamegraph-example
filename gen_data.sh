#!/usr/bin/env bash
# Generate N CSV files with M rows each for profiling.
set -euo pipefail

N=${1:-50}
M=${2:-50000}
DIR="data"

mkdir -p "$DIR"

echo "Generating $N files × $M rows in $DIR/ ..."

for i in $(seq 1 "$N"); do
  FILE="$DIR/file_$(printf '%03d' "$i").csv"
  {
    echo "temperature,pressure,humidity,wind_speed"
    awk -v rows="$M" 'BEGIN {
      srand('$i')
      for (i = 0; i < rows; i++) {
        printf "%.4f,%.4f,%.4f,%.4f\n",
          rand()*40 - 5,
          rand()*50 + 980,
          rand()*100,
          rand()*120
      }
    }'
  } > "$FILE"
done

echo "Done. $(du -sh $DIR)"
