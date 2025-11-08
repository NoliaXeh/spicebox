
# Pepper v0.1 (HTTP)

Base path: /pepper/v1

* Auth: Bearer / mTLS
* Idempotency-Key support
* 202 Accepted + /jobs/{id}
  EOF

heredoc docs/architecture.md EOF <<'EOF'

# Architecture

SALT (UDP data) + PEPPER (HTTP control) + ANIS (hub) + THYM (scheduler)
CINNAMON (obs), BASIL (config), CHILI (alerting), SUGAR (UI), COCOA (replay), CHARCOAL (audit), MINT (design).
