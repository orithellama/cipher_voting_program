use anchor_lang::prelude::*;
use std::collections::HashSet;
use crate::{
    error::DaoError,
    events::VoteCast,
    seeds::{vote_kind_to_u8, COUNCIL_CREDITS_SEED, VOTE_SEED},
    state::{CouncilCreditTracker, DaoConfig, Proposal, ProposalStatus, Vote, VoteDirection, VoteKind},
};

/// Metaplex Core program — owns all MPL Core asset accounts on-chain
const MPL_CORE_PROGRAM_ID: Pubkey = pubkey!("CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d");

/// MPL Core BaseAssetV1 key discriminant (first byte of account data)
const ASSET_V1_KEY: u8 = 1;

/// UpdateAuthority::Collection discriminant in MPL Core borsh layout
const UPDATE_AUTHORITY_COLLECTION: u8 = 2;

/// MPL Core asset account binary layout (no Anchor 8-byte prefix — raw borsh):
///   [0]      key        (1 byte)   — must be ASSET_V1_KEY (1)
///   [1..33]  owner      (32 bytes) — wallet that owns this asset
///   [33]     ua_variant (1 byte)   — UpdateAuthority enum discriminant
///   [34..66] ua_pubkey  (32 bytes) — collection pubkey when ua_variant == 2
const ASSET_OWNER_OFFSET: usize = 1;
const ASSET_UA_VARIANT_OFFSET: usize = 33;
const ASSET_UA_PUBKEY_OFFSET: usize = 34;
const ASSET_MIN_LEN: usize = 66; // 1 + 32 + 1 + 32

/// Designated council wallets with unlimited voting power
/// Production values from balddev DAO configuration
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
    // [0..n]: MPL Core asset accounts (one per Owl NFT owned by voter)
    //         Each account must be owned by MPL_CORE_PROGRAM_ID,
    //         have owner == voter, and collection == dao_config.owl_collection.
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
            // Governance vote: Verify MPL Core Owl NFT ownership and calculate power.
            // Each remaining_account is an MPL Core asset account (BaseAssetV1).
            // We read the account bytes directly — no token accounts or metadata PDAs needed.
            let remaining_accounts = &ctx.remaining_accounts;
            require!(!remaining_accounts.is_empty(), DaoError::NoOwlNfts);

            // Prevent the same asset being counted twice
            let mut seen_assets: HashSet<Pubkey> = HashSet::new();

            for asset_info in remaining_accounts.iter() {
                // Account must be owned by the MPL Core program
                require!(
                    asset_info.owner == &MPL_CORE_PROGRAM_ID,
                    DaoError::InvalidTokenAccountOwner
                );

                // Prevent duplicate asset counting
                require!(
                    seen_assets.insert(asset_info.key()),
                    DaoError::DuplicateNft
                );

                let data = asset_info.data.borrow();
                require!(data.len() >= ASSET_MIN_LEN, DaoError::InvalidMetadata);

                // First byte must be AssetV1 key discriminant
                require!(data[0] == ASSET_V1_KEY, DaoError::InvalidMetadata);

                // Read owner field (bytes 1..33) and verify it is the voter
                let asset_owner = Pubkey::try_from(&data[ASSET_OWNER_OFFSET..ASSET_OWNER_OFFSET + 32])
                    .map_err(|_| DaoError::InvalidMetadata)?;
                require!(
                    asset_owner == *ctx.accounts.voter.key,
                    DaoError::InvalidTokenAccountOwner
                );

                // UpdateAuthority must be Collection variant (discriminant == 2)
                require!(
                    data[ASSET_UA_VARIANT_OFFSET] == UPDATE_AUTHORITY_COLLECTION,
                    DaoError::InvalidCollection
                );

                // Read collection pubkey (bytes 34..66) and verify against DAO config
                let collection_key = Pubkey::try_from(&data[ASSET_UA_PUBKEY_OFFSET..ASSET_UA_PUBKEY_OFFSET + 32])
                    .map_err(|_| DaoError::InvalidCollection)?;
                require!(
                    collection_key == dao_config.owl_collection,
                    DaoError::InvalidCollection
                );

                // SECURITY: Use checked_add to catch arithmetic overflow
                owl_count = owl_count.checked_add(1).ok_or(DaoError::ArithmeticOverflow)?;
            }

            // Require at least 1 verified Owl NFT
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
