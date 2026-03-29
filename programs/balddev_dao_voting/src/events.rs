use anchor_lang::prelude::*;
use crate::state::{ProposalStatus, VoteDirection, VoteKind};

/// Emitted when DAO configuration is initialized
#[event]
pub struct DaoInitialized {
    pub dao_config: Pubkey,
    pub admin: Pubkey,
    pub owl_collection: Pubkey,
    pub timestamp: i64,
}

/// Emitted when a new proposal is created
#[event]
pub struct ProposalCreated {
    pub proposal: Pubkey,
    pub proposal_id: u64,
    pub proposer: Pubkey,
    pub title: String,
    pub starts_at: i64,
    pub ends_at: i64,
    pub min_quorum_gp: u64,
    pub pass_threshold: u8,
    pub timestamp: i64,
}

/// Emitted when a vote is cast
#[event]
pub struct VoteCast {
    pub proposal: Pubkey,
    pub proposal_id: u64,
    pub voter: Pubkey,
    pub vote_kind: VoteKind,
    pub direction: VoteDirection,
    pub power_snapshot: u64,
    pub owl_count_snapshot: u8,
    pub timestamp: i64,
}

/// Emitted when a proposal is finalized
#[event]
pub struct ProposalFinalized {
    pub proposal: Pubkey,
    pub proposal_id: u64,
    pub status: ProposalStatus,
    pub yes_votes_gp: u64,
    pub no_votes_gp: u64,
    pub yes_votes_council: u32,
    pub no_votes_council: u32,
    pub timestamp: i64,
}

/// Emitted when DAO config is updated
#[event]
pub struct ConfigUpdated {
    pub dao_config: Pubkey,
    pub admin: Pubkey,
    pub updated_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when a proposal is cancelled
#[event]
pub struct ProposalCancelled {
    pub proposal: Pubkey,
    pub proposal_id: u64,
    pub cancelled_by: Pubkey,
    pub timestamp: i64,
}

/// Emitted when a vote account is closed
#[event]
pub struct VoteClosed {
    pub vote: Pubkey,
    pub proposal: Pubkey,
    pub voter: Pubkey,
    pub rent_returned: u64,
    pub timestamp: i64,
}

/// Emitted when admin transfer is proposed (SECURITY FIX #4)
#[event]
pub struct AdminTransferProposed {
    pub dao_config: Pubkey,
    pub current_admin: Pubkey,
    pub proposed_admin: Pubkey,
    pub timestamp: i64,
}

/// Emitted when admin transfer is completed (SECURITY FIX #4)
#[event]
pub struct AdminTransferCompleted {
    pub dao_config: Pubkey,
    pub old_admin: Pubkey,
    pub new_admin: Pubkey,
    pub timestamp: i64,
}

/// Emitted when a council credits account is closed (SECURITY FIX VULN-05)
#[event]
pub struct CouncilCreditsClosed {
    pub wallet: Pubkey,
    pub year_month: u32,
    pub used_count: u8,
    pub rent_returned: u64,
    pub timestamp: i64,
}
