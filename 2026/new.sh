#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

[ $# -eq 1 ] || {
  echo "usage: $0 <day>" >&2
  exit 1
}
d=$(printf "%02d" "$((10#$1))")

if [ -e "src/bin/$d.rs" ]; then
  echo "src/bin/$d.rs already exists" >&2
  exit 1
fi

mkdir -p src/bin inputs
cp template.rs "src/bin/$d.rs"
touch "inputs/$d.txt"
echo "created src/bin/$d.rs and inputs/$d.txt"
