use anchor_lang::prelude::*;
use crate::{
    error::DaoError,
    events::ProposalCreated,
    seeds::PROPOSAL_SEED,
    state::{DaoConfig, Proposal, ProposalStatus},
};

#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateProposal<'info> {
    /// Proposal PDA (derived from dao_config + proposal_count)
    #[account(
        init,
        payer = proposer,
        space = Proposal::SPACE,
        seeds = [
            PROPOSAL_SEED,
            dao_config.key().as_ref(),
            &dao_config.proposal_count.to_le_bytes()
        ],
        bump
    )]
    pub proposal: Account<'info, Proposal>,

    /// DAO config (to get next proposal ID and increment counter)
    #[account(mut)]
    pub dao_config: Account<'info, DaoConfig>,

    /// Wallet creating the proposal (pays rent)
    #[account(mut)]
    pub proposer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateProposal>,
    title: String,
    min_quorum_gp: u64,
    pass_threshold: u8,
    starts_at: i64,
    ends_at: i64,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let dao_config = &mut ctx.accounts.dao_config;
    let clock = Clock::get()?;

    // Validate title length
    let title_bytes = title.as_bytes();
    require!(
        title_bytes.len() <= Proposal::MAX_TITLE_LEN,
        DaoError::TitleTooLong
    );

    // Validate pass threshold
    // SECURITY FIX VULN-01: Enforce pass_threshold > 0 to prevent a zero-threshold
    // proposal from passing with 0% yes votes when quorum is met.
    // In should_pass(): threshold_scaled = total_gp * 0 = 0, so yes_pct (0) >= 0 is
    // always TRUE, meaning a proposal with 100% NO votes would still pass.
    require!(pass_threshold > 0 && pass_threshold <= 100, DaoError::InvalidThreshold);

    // SECURITY FIX #13: Validate start time is not in the past
    require!(
        starts_at >= clock.unix_timestamp,
        DaoError::InvalidStartTime
    );

    // Validate time window
    require!(starts_at < ends_at, DaoError::InvalidTimeWindow);
    require!(
        ends_at > clock.unix_timestamp,
        DaoError::InvalidTimeWindow
    );

    // Validate minimum voting period (3 days)
    let voting_period = ends_at - starts_at;
    require!(
        voting_period >= Proposal::MIN_VOTING_PERIOD_SECS,
        DaoError::VotingPeriodTooShort
    );

    // SECURITY FIX #13: Validate maximum voting period (90 days)
    let max_voting_period = 90 * 24 * 60 * 60i64; // 90 days
    require!(
        voting_period <= max_voting_period,
        DaoError::ProposalDurationExceeded
    );

    // Copy title into fixed-size array
    let mut title_array = [0u8; Proposal::MAX_TITLE_LEN];
    let copy_len = title_bytes.len().min(Proposal::MAX_TITLE_LEN);
    title_array[..copy_len].copy_from_slice(&title_bytes[..copy_len]);

    // Initialize proposal
    proposal.id = dao_config.proposal_count;
    proposal.proposer = ctx.accounts.proposer.key();
    proposal.dao_config = dao_config.key();
    proposal.title = title_array;
    proposal.title_len = copy_len as u8;
    proposal.status = ProposalStatus::Active; // Start as Active (or Draft if you want staging)
    proposal.starts_at = starts_at;
    proposal.ends_at = ends_at;
    proposal.yes_votes_gp = 0;
    proposal.no_votes_gp = 0;
    proposal.yes_votes_council = 0;
    proposal.no_votes_council = 0;
    proposal.min_quorum_gp = min_quorum_gp;
    proposal.pass_threshold = pass_threshold;
    proposal.created_at = clock.unix_timestamp;
    proposal.bump = ctx.bumps.proposal;
    proposal.reserved = [0; 128];

    // Increment proposal counter
    dao_config.proposal_count = dao_config
        .proposal_count
        .checked_add(1)
        .ok_or(DaoError::ArithmeticOverflow)?;

    // Emit event
    emit!(ProposalCreated {
        proposal: proposal.key(),
        proposal_id: proposal.id,
        proposer: proposal.proposer,
        title,
        starts_at,
        ends_at,
        min_quorum_gp,
        pass_threshold,
        timestamp: clock.unix_timestamp,
    });

    msg!("Proposal #{} created by {}", proposal.id, proposal.proposer);
    msg!("   Title: {}", proposal.get_title()?);
    msg!("   Voting: {} to {}", starts_at, ends_at);
    msg!("   Quorum: {} GP, Threshold: {}%", min_quorum_gp, pass_threshold);

    Ok(())
}
