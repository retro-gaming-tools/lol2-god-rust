#!/usr/bin/env bash
# Checks the published code against your own copy of the game: builds the
# recompiler in recompiler/, runs it on the game files you point it at with
# the settings in recomp.json, and compares what it writes with this
# repository.
# Usage: ./regenerate.sh /path/to/the/game [/another/folder ...]
# A game with several programs (a folder `programs/`, one crate for each) is
# found by checksum: every program listed in recomp.json that is anywhere in
# the folders you name is checked, and the ones you don't have are named as
# not checked. Needs nothing but Docker.
set -euo pipefail
cd "$(dirname "$0")"
[[ $# -ge 1 ]] || { echo "Usage: $0 /path/to/the/game [/another/folder ...]" >&2; exit 2; }
mounts=()
number=0
for folder in "$@"; do
    [[ -d $folder ]] || { echo "$folder isn't a folder." >&2; exit 2; }
    mounts+=(--volume "$(cd "$folder" && pwd):/games/$number:ro")
    number=$((number + 1))
done
image=$(sed -n 's/^name = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)-build
docker build -t "$image" build
# The recompiler writes to fixed paths (/recomp, /port, /generated, /out)
# inside the container, so this runs as root there, with the repository and
# the game mounted read-only. Nothing outside the container is written.
docker run --rm \
    --volume "$PWD:/src:ro" \
    --volume "$(cd "$1" && pwd):/game:ro" \
    "${mounts[@]}" \
    "$image" bash /src/build/regenerate.sh
