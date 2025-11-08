# SpiceBox Monorepo

SpiceBox is an open-source suite:
- SALT (Swift Access Low-latency Transport)
- PEPPER (HTTP control plane)
- ANIS (ANy Info Server)
- SUGAR (UI layer)
- THYM (scheduler)
- CINNAMON (observability)
- BASIL (config & secrets)
- CHILI (alerting)
- COCOA (replay)
- CHARCOAL (audit)
- MINT (design system)

## Dev quickstart
```bash
# build a sample service
cargo build --workspace
cd crates/cinnamon/server && cargo run
````
