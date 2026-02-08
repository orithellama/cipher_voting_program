use anchor_lang::prelude::*;
use crate::{
    error::DaoError,
    events::ProposalCancelled,
    state::{DaoConfig, Proposal, ProposalStatus},
};

#[derive(Accounts)]
pub struct CancelProposal<'info> {
    /// Proposal to cancel (must be Active or Draft)
    #[account(
        mut,
        constraint =
            proposal.proposer == authority.key() ||
            dao_config.admin == authority.key()
            @ DaoError::InvalidCancelAuthority
    )]
    pub proposal: Account<'info, Proposal>,

    /// DAO config (to verify admin authority)
    pub dao_config: Account<'info, DaoConfig>,

    /// Authority cancelling the proposal (proposer or admin)
    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<CancelProposal>) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let clock = Clock::get()?;

    // Validate proposal can be cancelled
    require!(
        proposal.status == ProposalStatus::Active || proposal.status == ProposalStatus::Draft,
        DaoError::CannotCancel
    );

    // Set status to Cancelled
    proposal.status = ProposalStatus::Cancelled;

    // Emit event
    emit!(ProposalCancelled {
        proposal: proposal.key(),
        proposal_id: proposal.id,
        cancelled_by: ctx.accounts.authority.key(),
        timestamp: clock.unix_timestamp,
    });

    msg!("Proposal #{} cancelled by {}", proposal.id, ctx.accounts.authority.key());

    Ok(())
}
