#![recursion_limit = "1024"]
// Anchor 0.31.1's #[program] macro calls AccountInfo::realloc internally,
// which rustc flags as deprecated (superseded by AccountInfo::resize).
// This is an upstream issue — nothing in our code uses the deprecated API.
#![allow(deprecated)]

use anchor_lang::prelude::*;

declare_id!("Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm");

pub mod error;
pub mod events;
pub mod instructions;
pub mod seeds;
pub mod state;

pub use crate::instructions::*;

#[program]
pub mod balddev_dao_voting {
    use super::*;

    /// Initializes the DAO configuration singleton
    ///
    /// # Security
    /// - One-time initialization only
    /// - Sets admin authority for all privileged operations
    /// - Validates tier thresholds and powers are in ascending order
    ///
    /// # Arguments
    /// * `owl_collection` - Metaplex collection address for governance NFTs
    /// * `tier_1_threshold` - Minimum NFTs for tier 1 (e.g., 1)
    /// * `tier_2_threshold` - Minimum NFTs for tier 2 (e.g., 3)
    /// * `tier_3_threshold` - Minimum NFTs for tier 3 (e.g., 6)
    /// * `tier_1_power` - Governance power for tier 1 (e.g., 1)
    /// * `tier_2_power` - Governance power for tier 2 (e.g., 2)
    /// * `tier_3_power` - Governance power for tier 3 (e.g., 5)
    /// * `council_monthly_quota` - Council votes per month per wallet (e.g., 1)
    pub fn initialize_dao(
        ctx: Context<InitializeDao>,
        owl_collection: Pubkey,
        tier_1_threshold: u8,
        tier_2_threshold: u8,
        tier_3_threshold: u8,
        tier_1_power: u8,
        tier_2_power: u8,
        tier_3_power: u8,
        council_monthly_quota: u8,
    ) -> Result<()> {
        instructions::initialize_dao::handler(
            ctx,
            owl_collection,
            tier_1_threshold,
            tier_2_threshold,
            tier_3_threshold,
            tier_1_power,
            tier_2_power,
            tier_3_power,
            council_monthly_quota,
        )
    }

    /// Creates a new governance proposal
    ///
    /// # Security
    /// - Anyone can create proposals (open governance)
    /// - Proposal ID is auto-incremented from DAO config
    /// - Validates time windows and quorum parameters
    ///
    /// # Arguments
    /// * `title` - Proposal title (max 200 bytes UTF-8)
    /// * `min_quorum_gp` - Minimum total governance power to pass
    /// * `pass_threshold` - Percentage of YES votes needed (0-100)
    /// * `starts_at` - Voting period start (Unix timestamp)
    /// * `ends_at` - Voting period end (Unix timestamp)
    pub fn create_proposal(
        ctx: Context<CreateProposal>,
        title: String,
        min_quorum_gp: u64,
        pass_threshold: u8,
        starts_at: i64,
        ends_at: i64,
    ) -> Result<()> {
        instructions::create_proposal::handler(
            ctx,
            title,
            min_quorum_gp,
            pass_threshold,
            starts_at,
            ends_at,
        )
    }

    /// Casts a vote on an active proposal
    ///
    /// # Security
    /// - Enforces one vote per (wallet, proposal, vote_kind) via PDA uniqueness
    /// - Snapshots NFT ownership at vote time (immutable)
    /// - Validates proposal is active and within voting window
    /// - For governance votes: verifies NFT ownership via Metaplex
    /// - For council votes: checks monthly quota or unlimited status
    ///
    /// # Arguments
    /// * `vote_kind` - Governance (NFT-weighted) or Council (credit-based)
    /// * `direction` - Yes or No
    pub fn cast_vote(
        ctx: Context<CastVote>,
        vote_kind: state::VoteKind,
        direction: state::VoteDirection,
    ) -> Result<()> {
        instructions::cast_vote::handler(ctx, vote_kind, direction)
    }

    /// Finalizes a proposal after voting period ends
    ///
    /// # Security
    /// - Permissionless (anyone can call after voting ends)
    /// - Checks quorum and pass threshold
    /// - Updates proposal status to Passed or Rejected
    ///
    /// # Logic
    /// - Passes if: total_gp >= min_quorum AND (yes_gp / total_gp) >= pass_threshold
    /// - Otherwise: Rejected
    pub fn finalize_proposal(ctx: Context<FinalizeProposal>) -> Result<()> {
        instructions::finalize_proposal::handler(ctx)
    }

    /// Updates DAO configuration parameters
    ///
    /// # Security
    /// - Admin-only instruction
    /// - Validates tier ordering if updated
    /// - Emits ConfigUpdated event for transparency
    ///
    /// # Arguments
    /// All arguments are optional (only update provided fields)
    pub fn update_config(
        ctx: Context<UpdateConfig>,
        tier_1_threshold: Option<u8>,
        tier_2_threshold: Option<u8>,
        tier_3_threshold: Option<u8>,
        tier_1_power: Option<u8>,
        tier_2_power: Option<u8>,
        tier_3_power: Option<u8>,
        council_monthly_quota: Option<u8>,
        new_admin: Option<Pubkey>,
    ) -> Result<()> {
        instructions::update_config::handler(
            ctx,
            tier_1_threshold,
            tier_2_threshold,
            tier_3_threshold,
            tier_1_power,
            tier_2_power,
            tier_3_power,
            council_monthly_quota,
            new_admin,
        )
    }

    /// Proposes admin authority transfer (SECURITY FIX #4)
    ///
    /// # Security
    /// - Current admin only
    /// - Two-step process prevents accidental admin lockout
    /// - Validates new admin address is not system/default
    ///
    /// # Arguments
    /// * `new_admin` - Proposed new admin address
    pub fn transfer_admin(ctx: Context<TransferAdmin>, new_admin: Pubkey) -> Result<()> {
        instructions::transfer_admin::handler(ctx, new_admin)
    }

    /// Accepts admin authority transfer (SECURITY FIX #4)
    ///
    /// # Security
    /// - Only pending admin can accept
    /// - Completes the two-step admin transfer
    /// - Clears pending_admin after successful transfer
    pub fn accept_admin(ctx: Context<AcceptAdmin>) -> Result<()> {
        instructions::accept_admin::handler(ctx)
    }

    /// Cancels an active proposal before it ends
    ///
    /// # Security
    /// - Only proposer or admin can cancel
    /// - Can only cancel Active or Draft proposals
    ///
    /// # Use Cases
    /// - Proposer made a mistake
    /// - Admin emergency intervention
    pub fn cancel_proposal(ctx: Context<CancelProposal>) -> Result<()> {
        instructions::cancel_proposal::handler(ctx)
    }

    /// Closes a vote account to reclaim rent (optional cleanup)
    ///
    /// # Security
    /// - Only voter who cast the vote can close
    /// - Proposal must be finalized (Passed or Rejected)
    /// - Rent returned to voter
    ///
    /// # Note
    /// This is optional - votes can stay on-chain indefinitely as historical record
    pub fn close_vote(ctx: Context<CloseVote>) -> Result<()> {
        instructions::close_vote::handler(ctx)
    }

    /// Closes a council credits account to reclaim rent (SECURITY FIX VULN-05)
    ///
    /// # Motivation
    /// The `cast_vote` instruction always creates a `council_credits` PDA via
    /// `init_if_needed`, even for governance votes where it is never used. This
    /// instruction lets the wallet owner recover that locked rent at any time.
    ///
    /// # Security
    /// - Only the wallet recorded in council_credits.wallet can close it
    /// - Closing does not affect any on-chain vote tallies (stored on Proposal)
    /// - A new tracker is created automatically on the next council vote
    pub fn close_council_credits(ctx: Context<CloseCouncilCredits>) -> Result<()> {
        instructions::close_council_credits::handler(ctx)
    }
}
