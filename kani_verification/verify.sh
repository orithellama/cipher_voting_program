#!/usr/bin/env bash
# balddev DAO Voting — Kani Verification Runner
# Usage:
#   ./verify.sh               — run all 34 harnesses (full proof)
#   ./verify.sh --quick       — run all with bounds for speed
#   ./verify.sh --list        — list harness names
#   ./verify.sh --harness NAME — run a single named harness

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROOFS_DIR="$SCRIPT_DIR/proofs"
TIMESTAMP="$(date +%Y%m%d_%H%M%S)"

mkdir -p "$PROOFS_DIR"

# All 34 harnesses (post-fix suite)
ALL_HARNESSES=(
  # Domain A — calculate_gp() tier logic
  prove_calculate_gp_below_tier1
  prove_calculate_gp_tier1_band
  prove_calculate_gp_tier2_band
  prove_calculate_gp_tier3_and_above
  prove_calculate_gp_monotone_non_decreasing
  # Domain B — Arithmetic safety (B8 = FIX-06)
  prove_yes_votes_gp_increment_safe
  prove_no_votes_gp_increment_safe
  prove_yes_votes_council_increment_safe
  prove_no_votes_council_increment_safe
  prove_proposal_count_increment_safe
  prove_yes_pct_scaled_overflow_safe
  prove_threshold_scaled_overflow_safe
  prove_owl_count_checked_add_safe
  # Domain C — should_pass() (C3 = FIX-01)
  prove_zero_total_gp_never_passes
  prove_quorum_not_met_never_passes
  prove_threshold_zero_now_rejected
  prove_threshold_100_requires_unanimous_yes
  prove_threshold_51_enforces_majority
  # Domain D — Council credits
  prove_unlimited_wallet_always_has_credits
  prove_normal_wallet_limited_by_quota
  prove_increment_used_saturating_never_panics
  prove_increment_used_no_op_for_unlimited
  # Domain E — Voting window
  prove_vote_rejected_before_starts_at
  prove_vote_rejected_in_last_60_seconds
  prove_vote_accepted_in_valid_window
  prove_ends_at_buffer_saturating_never_underflows
  # Domain F — Admin authority (F3 = FIX-04)
  prove_transfer_admin_rejects_default_pubkey
  prove_transfer_admin_rejects_system_program
  prove_update_config_now_guards_zero_pubkey
  # Domain G — Tier validation + FIX-02 council co-req
  prove_tier_thresholds_ascending_validation
  prove_tier_powers_ascending_validation
  prove_tier_powers_capped_at_100
  prove_council_veto_blocks_passing_gp
  prove_no_council_votes_gp_alone_decides
)

cd "$SCRIPT_DIR"

# ── --list ──────────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--list" ]]; then
  echo "balddev DAO Voting — Kani Harnesses (${#ALL_HARNESSES[@]} total)"
  echo "─────────────────────────────────────────────────────────"
  for h in "${ALL_HARNESSES[@]}"; do
    echo "  $h"
  done
  exit 0
fi

# ── --harness NAME ──────────────────────────────────────────────────────────
if [[ "${1:-}" == "--harness" ]]; then
  HARNESS_NAME="${2:?Usage: ./verify.sh --harness HARNESS_NAME}"
  echo "Running single harness: $HARNESS_NAME"
  cargo kani --harness "$HARNESS_NAME"
  exit 0
fi

# ── --quick ─────────────────────────────────────────────────────────────────
if [[ "${1:-}" == "--quick" ]]; then
  OUT="$PROOFS_DIR/kani_quick_proof_${TIMESTAMP}.txt"
  echo "Running quick verification (bounded) — saving to $OUT"
  {
    echo "balddev DAO Voting — Kani Quick Proof"
    echo "Generated: $(date)"
    echo "Harnesses: ${#ALL_HARNESSES[@]}"
    echo "══════════════════════════════════════════════════════"
    for h in "${ALL_HARNESSES[@]}"; do
      echo ""
      echo "── $h ──"
      cargo kani --harness "$h" --default-unwind 4 2>&1 || true
    done
  } | tee "$OUT"
  echo ""
  echo "Quick proof saved to: $OUT"
  exit 0
fi

# ── Full run (default) ───────────────────────────────────────────────────────
OUT="$PROOFS_DIR/kani_full_proof_${TIMESTAMP}.txt"
echo "Running full Kani verification (${#ALL_HARNESSES[@]} harnesses) — saving to $OUT"
{
  echo "balddev DAO Voting — Kani Full Proof"
  echo "Generated: $(date)"
  echo "Harnesses: ${#ALL_HARNESSES[@]}"
  echo "══════════════════════════════════════════════════════"
  for h in "${ALL_HARNESSES[@]}"; do
    echo ""
    echo "── $h ──"
    cargo kani --harness "$h" 2>&1 || true
  done
  echo ""
  echo "══════════════════════════════════════════════════════"
  echo "Full proof complete: $(date)"
} | tee "$OUT"

echo ""
echo "Full proof saved to: $OUT"
