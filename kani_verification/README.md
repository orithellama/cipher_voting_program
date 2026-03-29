# balddev DAO Voting — Kani Formal Verification Suite

Standalone Kani harness crate for `balddev_dao_voting`.

## Quick Start

```bash
cd kani_verification
./verify.sh --list
./verify.sh --quick
./verify.sh --harness prove_threshold_zero_exposes_vuln01
./verify.sh
```

## What Gets Verified

27 harnesses across 7 domains:

| Domain | Focus | Harnesses |
|--------|-------|-----------|
| A | `DaoConfig.calculate_gp()` tier logic | 5 |
| B | Arithmetic safety (checked_add/mul) | 7 |
| C | `should_pass()` correctness + VULN-01 | 5 |
| D | Council credit tracking | 4 |
| E | Voting window + 60s buffer (VULN-03) | 4 |
| F | Admin authority safety (VULN-04) | 3 |
| G | Tier ordering validation | 3 |

### Vulnerability Harnesses

| Harness | Finding | CVSS |
|---------|---------|------|
| `prove_threshold_zero_exposes_vuln01` | Zero pass_threshold bypasses vote outcome | 6.5 |
| `prove_update_config_bypasses_two_step_exposes_vuln04` | update_config missing zero-address guard | 6.7 |
| `prove_vote_rejected_in_last_60_seconds` | 60s buffer zone documented behavior | n/a |

## Installation

```bash
cargo install --locked kani-verifier
cargo kani setup
```

## Usage

```bash
# List all harnesses
./verify.sh --list

# Run all proofs (saves output to proofs/)
./verify.sh

# Run a specific harness
./verify.sh --harness prove_calculate_gp_tier1_band

# Quick run (bounded, faster)
./verify.sh --quick
```

## Proof Output

Saved to `proofs/` with timestamps:
- `kani_full_proof_YYYYMMDD_HHMMSS.txt`
- `kani_quick_proof_YYYYMMDD_HHMMSS.txt`

## Notes

- All harnesses are pure-Rust (no Anchor/Solana deps) for fast compilation
- Symbolic inputs (`any()`) + constraints (`assume()`) cover full input space
- Two harnesses assert vulnerabilities exist (VULN-01, VULN-04) — they pass
- See `../SECURITY_AUDIT.md` for full CVSS findings and remediation
