use anchor_lang::prelude::*;

pub mod council_credits;
pub mod dao_config;
pub mod proposal;
pub mod vote;

pub use council_credits::*;
pub use dao_config::*;
pub use proposal::*;
pub use vote::*;

/// Vote kind: Governance (NFT-weighted) or Council (credit-based)
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoteKind {
    Governance,
    Council,
}

/// Vote direction: Yes or No
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoteDirection {
    Yes,
    No,
}

/// Proposal status enum
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProposalStatus {
    Draft,      // Created but not yet active
    Active,     // Currently accepting votes
    Passed,     // Finalized and passed
    Rejected,   // Finalized and rejected
    Cancelled,  // Cancelled by proposer or admin
}

impl Default for ProposalStatus {
    fn default() -> Self {
        ProposalStatus::Draft
    }
}
