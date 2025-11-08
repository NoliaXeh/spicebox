#!/usr/bin/env bash
set -e
echo "Starting cinnamon..."
(cd crates/cinnamon/server && RUST_LOG=info cargo run) &
wait
