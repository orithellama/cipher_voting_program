use anchor_lang::prelude::*;

/// Program-wide error codes for balddev DAO Voting
#[error_code]
pub enum DaoError {
    /// Tier thresholds are not in ascending order
    #[msg("Tier thresholds must be in ascending order (tier_1 < tier_2 < tier_3).")]
    InvalidTierThresholds,

    /// Tier powers are not in ascending order
    #[msg("Tier powers must be in ascending order (tier_1 < tier_2 < tier_3).")]
    InvalidTierPowers,

    /// Proposal title exceeds 200 bytes
    #[msg("Proposal title must not exceed 200 bytes.")]
    TitleTooLong,

    /// Invalid time window for proposal
    #[msg("Invalid time window: starts_at must be before ends_at, and ends_at must be in the future.")]
    InvalidTimeWindow,

    /// Pass threshold exceeds 100%
    #[msg("Pass threshold must be between 0 and 100.")]
    InvalidThreshold,

    /// Proposal is not in Active status
    #[msg("Proposal is not active.")]
    ProposalNotActive,

    /// Current time is outside voting window
    #[msg("Current time is outside the voting window [starts_at, ends_at].")]
    OutsideVotingWindow,

    /// Voter already voted on this proposal with this vote kind
    #[msg("You have already voted on this proposal.")]
    AlreadyVoted,

    /// No Owl NFTs found for governance vote
    #[msg("No Owl NFTs found in your wallet. You need at least 1 Owl NFT to vote.")]
    NoOwlNfts,

    /// Invalid NFT metadata account
    #[msg("Invalid NFT metadata account provided.")]
    InvalidMetadata,

    /// NFT is not part of the Owl collection
    #[msg("NFT is not part of the verified Owl collection.")]
    InvalidCollection,

    /// Council vote quota exceeded for this month
    #[msg("You have used all your council vote credits for this month.")]
    CouncilQuotaExceeded,

    /// Caller is not authorized for this action
    #[msg("Unauthorized: You do not have permission to perform this action.")]
    Unauthorized,

    /// Proposal has not ended yet
    #[msg("Proposal voting period has not ended yet.")]
    ProposalNotEnded,

    /// Proposal is not finalized
    #[msg("Proposal must be finalized (Passed or Rejected) before closing votes.")]
    ProposalNotFinalized,

    /// Arithmetic overflow occurred
    #[msg("Arithmetic overflow occurred during calculation.")]
    ArithmeticOverflow,

    /// Voter does not match the vote account
    #[msg("Voter does not match the vote account owner.")]
    VoterMismatch,

    /// Invalid authority for cancellation
    #[msg("Only the proposer or admin can cancel this proposal.")]
    InvalidCancelAuthority,

    /// Proposal cannot be cancelled in current status
    #[msg("Proposal can only be cancelled if it is Active or Draft.")]
    CannotCancel,

    /// Invalid token account owner
    #[msg("Token account is not owned by the voter.")]
    InvalidTokenAccountOwner,

    /// Token account mint mismatch
    #[msg("Token account mint does not match expected NFT mint.")]
    MintMismatch,

    /// Invalid token amount (expected 1 for NFT)
    #[msg("Invalid token amount: expected 1 for NFT.")]
    InvalidTokenAmount,

    /// Voting period too short
    #[msg("Voting period must be at least 3 days.")]
    VotingPeriodTooShort,

    /// Generic calculation error
    #[msg("Calculation error occurred.")]
    CalculationError,

    /// Unknown or unexpected error
    #[msg("An unknown error has occurred.")]
    UnknownError,

    /// Duplicate NFT mint provided
    #[msg("Duplicate NFT detected: the same NFT mint was provided multiple times.")]
    DuplicateNft,

    /// Invalid admin address
    #[msg("Invalid admin address: cannot be default/system address.")]
    InvalidAdmin,

    /// Proposal duration exceeds maximum
    #[msg("Proposal duration exceeds maximum allowed (90 days).")]
    ProposalDurationExceeded,

    /// Tier power values exceed maximum
    #[msg("Tier power values must not exceed 100.")]
    TierPowerTooHigh,

    /// Proposal start time invalid
    #[msg("Proposal start time must be in the future or current time.")]
    InvalidStartTime,
}
