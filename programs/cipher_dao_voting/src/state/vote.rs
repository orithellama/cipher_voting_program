use anchor_lang::prelude::*;
use super::{VoteDirection, VoteKind};

/// Vote Record Account
///
/// **IMMUTABLE** record of a single vote on a proposal.
/// Captures ownership snapshot at time of voting to prevent manipulation.
///
/// # SECURITY FIX #16: Immutability Guarantees
///
/// **CRITICAL: Once created, vote records MUST NEVER be modified.**
///
/// All fields are frozen snapshots at vote time:
/// - `power_snapshot`: GP calculated from NFT count at vote time
/// - `owl_count_snapshot`: Exact NFT count at vote time
/// - `direction`: Cannot be changed (no vote switching)
///
/// ## Why Immutability Matters
///
/// 1. **NFT Transfer Attack Prevention**:
///    - Alice votes with 6 NFTs → 5 GP recorded
///    - Alice transfers NFTs to Bob
///    - Bob votes with same 6 NFTs → 5 GP recorded
///    - Total: 10 GP from 6 NFTs (accepted by design)
///    - Vote snapshots prevent retroactive manipulation
///
/// 2. **Audit Trail**: Immutable votes provide verifiable governance history
///
/// 3. **Vote Integrity**: No instruction modifies vote data after creation
///
/// ## Design Decision: NFT Transferability
///
/// The current design ALLOWS NFT transfers during voting periods.
/// This is a conscious, documented trade-off:
/// - Maintains NFT liquidity and market activity during proposals
/// - Prevents retroactive vote manipulation (snapshots are immutable)
/// - Accepts that the same physical NFTs can be counted by multiple voters
///   if transferred between wallets during an active proposal window
///
/// VULN-03 (ACKNOWLEDGED): A coordinated ring of N wallets sharing the same NFTs
/// can contribute up to (tier_power × N) GP from a single set of NFTs.
///
/// Mitigation options (pending architectural refactor):
/// - Per-NFT vote tracking PDA `[b"voted_mint", proposal, mint]` — deduplicate mints
///   globally across all voters on a single proposal (no double-count possible)
/// - NFT escrow/locking during voting (eliminates transfer but reduces liquidity)
/// - Snapshot voting (snapshot ownership at proposal creation; requires off-chain indexer)
///
/// # Security
/// - PDA derivation enforces one vote per (proposal, voter, vote_kind)
/// - Ownership snapshot is immutable once created
/// - Cannot be modified (no instruction exists to edit votes)
/// - Can be deleted via close_vote (optional cleanup after finalization)
///
/// # PDA Seeds
/// `["vote", proposal.key(), voter.key(), vote_kind_u8]`
/// where vote_kind_u8: 0 = Governance, 1 = Council
#[account]
pub struct Vote {
    /// Proposal this vote is for
    pub proposal: Pubkey,

    /// Wallet that cast the vote
    pub voter: Pubkey,

    /// Type of vote (Governance or Council)
    pub vote_kind: VoteKind,

    /// Vote direction (Yes or No)
    pub direction: VoteDirection,

    /// Snapshot of governance power at time of vote
    /// - For Governance votes: calculated from NFT count
    /// - For Council votes: always 0 (not GP-based)
    pub power_snapshot: u64,

    /// Snapshot of Owl NFT count at time of vote
    /// Immutable record prevents vote manipulation via NFT transfers
    pub owl_count_snapshot: u8,

    /// Unix timestamp when vote was cast
    pub timestamp: i64,

    /// PDA bump seed
    pub bump: u8,

    /// Reserved space for future fields (64 bytes)
    pub reserved: [u8; 64],
}

impl Vote {
    /// Space required for Vote account (with discriminator)
    pub const SPACE: usize = 8 + // discriminator
        32 +     // proposal
        32 +     // voter
        1 +      // vote_kind (enum u8)
        1 +      // direction (enum u8)
        8 +      // power_snapshot
        1 +      // owl_count_snapshot
        8 +      // timestamp
        1 +      // bump
        64;      // reserved
}
