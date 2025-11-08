
# ADR-0001: Single C ABI for SALT

* Provide libsalt.* and salt.h generated via cbindgen.
* Bindings (C/C++/Python/Zig/Go/C#) consume the C ABI.
  EOF

echo "==> CI, Docker, Scripts"
mkdir -p ci/workflows docker scripts
heredoc ci/workflows/build.yml EOF <<'EOF'
name: build
on: [push, pull_request]
jobs:
build:
runs-on: ubuntu-22.04
steps:
- uses: actions/checkout@v4
- uses: dtolnay/rust-toolchain@stable
with:
components: rustfmt, clippy
- name: Cargo build (workspace)
run: cargo build --workspace
- name: Cargo fmt & clippy
run: |
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
