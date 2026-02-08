use anchor_lang::prelude::*;
use crate::{
    error::DaoError,
    events::VoteClosed,
    state::{Proposal, ProposalStatus, Vote},
};

#[derive(Accounts)]
pub struct CloseVote<'info> {
    /// Vote account to close (returns rent to voter)
    #[account(
        mut,
        close = rent_receiver,
        constraint = vote.voter == voter.key() @ DaoError::VoterMismatch
    )]
    pub vote: Account<'info, Vote>,

    /// Proposal (must be finalized before closing votes)
    #[account(
        constraint =
            proposal.status == ProposalStatus::Passed ||
            proposal.status == ProposalStatus::Rejected
            @ DaoError::ProposalNotFinalized
    )]
    pub proposal: Account<'info, Proposal>,

    /// Voter who cast the vote (must match vote.voter)
    pub voter: Signer<'info>,

    /// Rent receiver (typically the voter)
    /// CHECK: Rent destination can be any account. No validation needed as this only receives lamports.
    #[account(mut)]
    pub rent_receiver: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<CloseVote>) -> Result<()> {
    let vote = &ctx.accounts.vote;
    let clock = Clock::get()?;

    // Get rent amount before closing (for event)
    let rent_returned = ctx.accounts.vote.to_account_info().lamports();

    // Emit event (vote account will be closed automatically by Anchor)
    emit!(VoteClosed {
        vote: vote.key(),
        proposal: vote.proposal,
        voter: vote.voter,
        rent_returned,
        timestamp: clock.unix_timestamp,
    });

    msg!("Vote account closed, {} lamports returned to {}", rent_returned, ctx.accounts.voter.key());

    Ok(())
}
