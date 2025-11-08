
# Contributing

* Use Rust 1.78+ (stable)
* Run `cargo fmt && cargo clippy` before PR
* One feature per PR
  EOF

heredoc .gitignore EOF <<'EOF'
/target
**/target
**/.DS_Store
**/node_modules
/.idea
/.vscode
**/include/salt.h
**/dist
**/*.log
