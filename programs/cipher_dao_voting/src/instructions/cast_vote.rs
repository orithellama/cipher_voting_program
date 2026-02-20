use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;
use mpl_token_metadata::accounts::Metadata;
use std::collections::HashSet;
use crate::{
    error::DaoError,
    events::VoteCast,
    seeds::{vote_kind_to_u8, COUNCIL_CREDITS_SEED, VOTE_SEED},
    state::{CouncilCreditTracker, DaoConfig, Proposal, ProposalStatus, Vote, VoteDirection, VoteKind},
};

/// Designated council wallets with unlimited voting power
/// Production values from CipherDAO configuration
const COUNCIL_WALLET_1: &str = "x9QDWHuHZFBfvna9hYKV2ax9j7M482muVvX14tfeNAn";
const COUNCIL_WALLET_2: &str = "683YtLApWepio8Biaqkz2rQaewQp1Rm9Cbuh2vA5YtMS";

#[derive(Accounts)]
#[instruction(vote_kind: VoteKind, direction: VoteDirection)]
pub struct CastVote<'info> {
    /// Proposal being voted on (must be Active)
    #[account(mut)]
    pub proposal: Account<'info, Proposal>,

    /// Vote record PDA (enforces one vote per wallet per vote_kind)
    #[account(
        init,
        payer = voter,
        space = Vote::SPACE,
        seeds = [
            VOTE_SEED,
            proposal.key().as_ref(),
            voter.key().as_ref(),
            &[vote_kind_to_u8(&vote_kind)]
        ],
        bump
    )]
    pub vote: Account<'info, Vote>,

    /// DAO configuration (for tier/power lookup)
    pub dao_config: Account<'info, DaoConfig>,

    /// Council credit tracker (only for council votes)
    #[account(
        init_if_needed,
        payer = voter,
        space = CouncilCreditTracker::SPACE,
        seeds = [
            COUNCIL_CREDITS_SEED,
            voter.key().as_ref(),
            &crate::seeds::current_year_month(&*clock).to_le_bytes()
        ],
        bump
    )]
    pub council_credits: Account<'info, CouncilCreditTracker>,

    /// Wallet casting the vote
    #[account(mut)]
    pub voter: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub clock: Sysvar<'info, Clock>,

    // Remaining accounts (for Governance votes only):
    // [0..n]: Token accounts owned by voter (SPL Token accounts)
    // Each token account should contain 1 NFT from the Owl collection
}

pub fn handler(
    ctx: Context<CastVote>,
    vote_kind: VoteKind,
    direction: VoteDirection,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let vote = &mut ctx.accounts.vote;
    let dao_config = &ctx.accounts.dao_config;
    let council_credits = &mut ctx.accounts.council_credits;
    let clock = &ctx.accounts.clock;

    // Validate proposal is active and within voting window
    require!(
        proposal.status == ProposalStatus::Active,
        DaoError::ProposalNotActive
    );

    // SECURITY FIX #8: Add 60-second buffer to prevent stale clock exploitation
    let now = clock.unix_timestamp;
    let window_buffer = 60i64; // 60 second safety buffer
    require!(
        now >= proposal.starts_at &&
        now <= proposal.ends_at.saturating_sub(window_buffer),
        DaoError::OutsideVotingWindow
    );

    let mut owl_count: u8 = 0;
    let mut power_snapshot: u64 = 0;

    match vote_kind {
        VoteKind::Governance => {
            // Governance vote: Verify NFT ownership and calculate power
            let remaining_accounts = &ctx.remaining_accounts;
            require!(!remaining_accounts.is_empty(), DaoError::NoOwlNfts);

            // SECURITY FIX #5: Track seen mints to prevent duplicate counting
            let mut seen_mints = HashSet::new();

            // Iterate through NFT token accounts
            for token_account_info in remaining_accounts.iter() {
                // SECURITY FIX #6: Fail on invalid accounts instead of silently skipping
                require!(
                    token_account_info.owner == &anchor_spl::token::ID,
                    DaoError::InvalidTokenAccountOwner
                );

                // Deserialize token account
                let token_account = TokenAccount::try_deserialize(
                    &mut &token_account_info.data.borrow()[..]
                )?;

                // Verify token account is owned by voter
                require!(
                    token_account.owner == *ctx.accounts.voter.key,
                    DaoError::InvalidTokenAccountOwner
                );

                // Verify token amount is 1 (NFT)
                require!(
                    token_account.amount == 1,
                    DaoError::InvalidTokenAmount
                );

                // SECURITY FIX #5: Prevent duplicate NFT counting
                require!(
                    seen_mints.insert(token_account.mint),
                    DaoError::DuplicateNft
                );

                // Get metadata PDA for this mint
                let (metadata_pda, _) = Pubkey::find_program_address(
                    &[
                        b"metadata",
                        mpl_token_metadata::ID.as_ref(),
                        token_account.mint.as_ref(),
                    ],
                    &mpl_token_metadata::ID,
                );

                // Find metadata account in remaining accounts
                let metadata_account = remaining_accounts
                    .iter()
                    .find(|acc| acc.key() == metadata_pda)
                    .ok_or(DaoError::InvalidMetadata)?;

                // SECURITY FIX #2: Validate metadata account ownership BEFORE deserialization
                require!(
                    metadata_account.owner == &mpl_token_metadata::ID,
                    DaoError::InvalidMetadata
                );

                // SECURITY FIX #2: Validate account is initialized (not empty)
                require!(
                    !metadata_account.data_is_empty(),
                    DaoError::InvalidMetadata
                );

                // Deserialize metadata
                let metadata = Metadata::safe_deserialize(&metadata_account.data.borrow())?;

                // Verify collection
                if let Some(collection) = metadata.collection {
                    require!(
                        collection.verified && collection.key == dao_config.owl_collection,
                        DaoError::InvalidCollection
                    );
                } else {
                    return Err(DaoError::InvalidCollection.into());
                }

                // SECURITY FIX VULN-06: Use checked_add instead of saturating_add.
                // saturating_add silently capped at 255, corrupting owl_count_snapshot
                // for wallets with 256+ NFTs. checked_add returns an explicit error,
                // preventing snapshot misreports in the immutable vote record.
                // In practice, tier 3 is reached at tier_3_threshold owls (default 6),
                // so providing 256+ NFTs is nonsensical and should be rejected.
                owl_count = owl_count.checked_add(1).ok_or(DaoError::ArithmeticOverflow)?;
            }

            // Require at least 1 Owl NFT
            require!(owl_count > 0, DaoError::NoOwlNfts);

            // Calculate governance power from NFT count
            power_snapshot = dao_config.calculate_gp(owl_count);

            // Update proposal vote tallies
            match direction {
                VoteDirection::Yes => {
                    proposal.yes_votes_gp = proposal
                        .yes_votes_gp
                        .checked_add(power_snapshot)
                        .ok_or(DaoError::ArithmeticOverflow)?;
                }
                VoteDirection::No => {
                    proposal.no_votes_gp = proposal
                        .no_votes_gp
                        .checked_add(power_snapshot)
                        .ok_or(DaoError::ArithmeticOverflow)?;
                }
            }

            msg!("Governance vote cast: {} GP ({} Owls)", power_snapshot, owl_count);
        }

        VoteKind::Council => {
            // Council vote: Check quota or unlimited status
            let voter_key = ctx.accounts.voter.key();
            let is_admin = voter_key == dao_config.admin;

            // Parse hardcoded council wallets
            let council_1 = COUNCIL_WALLET_1.parse::<Pubkey>().unwrap();
            let council_2 = COUNCIL_WALLET_2.parse::<Pubkey>().unwrap();
            let is_council = voter_key == council_1 || voter_key == council_2;

            let has_unlimited = is_admin || is_council;

            // Initialize council_credits if first use this month
            if council_credits.wallet == Pubkey::default() {
                council_credits.wallet = *ctx.accounts.voter.key;
                council_credits.year_month = crate::seeds::current_year_month(clock);
                council_credits.used_count = 0;
                council_credits.unlimited = has_unlimited;
                council_credits.bump = ctx.bumps.council_credits;
                council_credits.reserved = [0; 32];
            }

            // Check if wallet has credits remaining
            if !council_credits.unlimited {
                require!(
                    council_credits.has_credits_remaining(dao_config.council_monthly_quota),
                    DaoError::CouncilQuotaExceeded
                );
            }

            // Update proposal vote tallies
            match direction {
                VoteDirection::Yes => {
                    proposal.yes_votes_council = proposal
                        .yes_votes_council
                        .checked_add(1)
                        .ok_or(DaoError::ArithmeticOverflow)?;
                }
                VoteDirection::No => {
                    proposal.no_votes_council = proposal
                        .no_votes_council
                        .checked_add(1)
                        .ok_or(DaoError::ArithmeticOverflow)?;
                }
            }

            // Increment used count (no-op if unlimited)
            council_credits.increment_used();

            let status = if council_credits.unlimited {
                "unlimited"
            } else {
                "quota"
            };
            msg!("Council vote cast ({} mode)", status);
        }
    }

    // Create vote record with immutable snapshot
    vote.proposal = proposal.key();
    vote.voter = *ctx.accounts.voter.key;
    vote.vote_kind = vote_kind;
    vote.direction = direction;
    vote.power_snapshot = power_snapshot;
    vote.owl_count_snapshot = owl_count;
    vote.timestamp = clock.unix_timestamp;
    vote.bump = ctx.bumps.vote;
    vote.reserved = [0; 64];

    // Emit event
    emit!(VoteCast {
        proposal: proposal.key(),
        proposal_id: proposal.id,
        voter: *ctx.accounts.voter.key,
        vote_kind,
        direction,
        power_snapshot,
        owl_count_snapshot: owl_count,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "   Proposal #{}: {:?} vote -> {:?}",
        proposal.id,
        vote_kind,
        direction
    );

    Ok(())
}
