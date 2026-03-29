use anchor_lang::prelude::*;
use crate::{
    error::DaoError,
    events::ProposalFinalized,
    state::{DaoConfig, Proposal, ProposalStatus},
};

#[derive(Accounts)]
pub struct FinalizeProposal<'info> {
    /// Proposal to finalize (must have ended)
    #[account(mut)]
    pub proposal: Account<'info, Proposal>,

    /// DAO config (read-only, for reference)
    pub dao_config: Account<'info, DaoConfig>,

    pub clock: Sysvar<'info, Clock>,
}

pub fn handler(ctx: Context<FinalizeProposal>) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let clock = &ctx.accounts.clock;

    // Validate proposal has ended
    require!(
        proposal.has_ended(clock),
        DaoError::ProposalNotEnded
    );

    // Validate proposal is in Active status
    require!(
        proposal.status == ProposalStatus::Active,
        DaoError::ProposalNotActive
    );

    // Determine outcome based on votes (SECURITY FIX #7: handle Result)
    let new_status = if proposal.should_pass()? {
        ProposalStatus::Passed
    } else {
        ProposalStatus::Rejected
    };

    proposal.status = new_status;

    // Emit event
    emit!(ProposalFinalized {
        proposal: proposal.key(),
        proposal_id: proposal.id,
        status: new_status,
        yes_votes_gp: proposal.yes_votes_gp,
        no_votes_gp: proposal.no_votes_gp,
        yes_votes_council: proposal.yes_votes_council,
        no_votes_council: proposal.no_votes_council,
        timestamp: clock.unix_timestamp,
    });

    msg!("Proposal #{} finalized: {:?}", proposal.id, new_status);
    msg!("   Governance: {} YES, {} NO GP", proposal.yes_votes_gp, proposal.no_votes_gp);
    msg!("   Council: {} YES, {} NO votes", proposal.yes_votes_council, proposal.no_votes_council);

    Ok(())
}
