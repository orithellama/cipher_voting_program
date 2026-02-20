# CipherDAO Voting Program

[![Anchor](https://img.shields.io/badge/anchor-0.31.1-blue)](https://www.anchor-lang.com/)
[![Solana](https://img.shields.io/badge/solana-2.1.0-purple)](https://solana.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

On-chain governance for the Cipher Ecosystem. NFT-weighted votes from Owl holders, combined with a council veto layer for early-stage protection.

**Program ID:** `Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm`

---

## How it works

Governance power comes from Owl NFT holdings. The tiers are configurable at init but default to:

| Owls held | Governance Power |
|-----------|-----------------|
| 0         | 0               |
| 1–2       | 1               |
| 3–5       | 2               |
| 6+        | 5               |

A proposal passes when two conditions are both met:
1. Total GP across all yes+no votes reaches `min_quorum_gp`
2. YES votes represent at least `pass_threshold`% of total GP

Council votes act as a co-requirement. If any council votes exist on a proposal, the council must show a YES majority (strictly more yes than no) or the proposal is blocked regardless of GP outcome. When no council votes are cast, GP alone decides.

Each wallet gets one council vote per calendar month. The two hardcoded council wallets and the admin have unlimited council votes.

---

## Instructions

| Instruction | Who can call | What it does |
|-------------|-------------|--------------|
| `initialize_dao` | Admin (once) | Sets up DAO config — tiers, council quota, owl collection |
| `create_proposal` | Anyone | Creates a proposal with a voting window and pass threshold |
| `cast_vote` | Any voter | Casts a governance or council vote; snapshots NFT count at call time |
| `finalize_proposal` | Anyone | Closes voting after `ends_at` and records Passed/Rejected |
| `cancel_proposal` | Proposer or admin | Cancels an Active/Draft proposal before it ends |
| `update_config` | Admin | Updates tier config, quota, or admin key |
| `transfer_admin` | Admin | Proposes a new admin address (two-step transfer) |
| `accept_admin` | Pending admin | Completes the admin transfer |
| `close_vote` | Voter | Reclaims rent from a vote account after proposal is finalized |
| `close_council_credits` | Wallet owner | Reclaims rent from a council credits tracker account |

---

## Getting started

**Prerequisites:** Rust stable, Solana CLI 2.1.0, Anchor CLI 0.31.1, Node.js 20+

```bash
git clone <repo-url>
cd cipher-dao-voting-program
anchor build
anchor test
```

Or with Docker:

```bash
docker compose run --rm build
docker compose up localnet        # starts solana-test-validator
docker compose run --rm test      # runs tests against it
```

Common `make` shortcuts:

```bash
make build          # anchor build
make test           # anchor test
make fmt            # cargo fmt --all
make lint           # cargo clippy --all-targets -- -D warnings
make clean          # cargo clean (workspace + kani)
make deploy-devnet
make deploy-mainnet
```

---

## Project structure

```
programs/cipher_dao_voting/src/
├── lib.rs
├── error.rs
├── events.rs
├── seeds.rs
├── state/
│   ├── dao_config.rs       # DaoConfig account, calculate_gp(), tier validation
│   ├── proposal.rs         # Proposal account, should_pass()
│   ├── vote.rs             # Vote record (immutable after creation)
│   └── council_credits.rs  # Per-wallet monthly credit tracker
└── instructions/
    ├── initialize_dao.rs
    ├── create_proposal.rs
    ├── cast_vote.rs
    ├── finalize_proposal.rs
    ├── cancel_proposal.rs
    ├── update_config.rs
    ├── transfer_admin.rs
    ├── accept_admin.rs
    ├── close_vote.rs
    └── close_council_credits.rs

kani_verification/          # Formal verification (standalone crate)
├── src/dao_proofs.rs       # 34 Kani harnesses across 7 domains
└── verify.sh               # Runner script
```

---

## Formal verification

The `kani_verification/` crate contains 34 [Kani](https://model-checking.github.io/kani/) harnesses covering arithmetic safety, tier logic, voting window bounds, admin authority guards, and the council co-requirement. These are machine-checked proofs, not tests — they cover all possible symbolic inputs within the domain.

```bash
make verify              # full unbounded proof run (~5 min)
make verify-quick        # bounded run with --default-unwind 4
make verify-one HARNESS=prove_council_veto_blocks_passing_gp
```

The last full run is saved in `kani_verification/proofs/`.

---

## Security

A full CVSS audit was completed and all findings resolved. See [SECURITY_AUDIT.md](SECURITY_AUDIT.md) for the complete report. Summary:

| ID | Finding | Status |
|----|---------|--------|
| VULN-01 | `pass_threshold = 0` allowed proposals to pass with 0% YES | Fixed |
| VULN-02 | Council votes were collected but never checked at finalization | Fixed |
| VULN-03 | NFT transfer inflation — same NFTs votable by multiple wallets | Acknowledged |
| VULN-04 | `update_config` had no zero-address guard on admin key change | Fixed |
| VULN-05 | Governance voters charged rent for unused council credits PDA | Fixed |
| VULN-06 | `owl_count` used `saturating_add` — could silently cap at 255 | Fixed |

To report a vulnerability: security@cipherlabsx.com

---

## Deployment

```bash
# Devnet
solana config set --url devnet
anchor deploy --provider.cluster devnet

# Mainnet
./scripts/deploy-mainnet.sh
```

---

## License

MIT. See [LICENSE](./LICENSE).

---

[cipherlabsx.com](https://cipherlabsx.com) · [@cipherlabsx](https://twitter.com/cipherlabsx)
