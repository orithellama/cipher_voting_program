use anchor_lang::prelude::*;
use crate::{error::DaoError, events::AdminTransferCompleted, state::DaoConfig};

/// SECURITY FIX #4: Two-step admin transfer (Step 2)
///
/// Proposed admin accepts the transfer and becomes the new admin.
/// This ensures the new admin address is valid and accessible.
#[derive(Accounts)]
pub struct AcceptAdmin<'info> {
    /// DAO configuration account
    #[account(mut)]
    pub dao_config: Account<'info, DaoConfig>,

    /// New admin accepting the transfer (must sign)
    pub new_admin: Signer<'info>,
}

pub fn handler(ctx: Context<AcceptAdmin>) -> Result<()> {
    let dao_config = &mut ctx.accounts.dao_config;
    let clock = Clock::get()?;
    let old_admin = dao_config.admin;

    // Validate caller is the pending admin
    require!(
        dao_config.pending_admin == Some(ctx.accounts.new_admin.key()),
        DaoError::Unauthorized
    );

    // Transfer admin authority
    dao_config.admin = ctx.accounts.new_admin.key();
    dao_config.pending_admin = None;

    // Emit event
    emit!(AdminTransferCompleted {
        dao_config: dao_config.key(),
        old_admin,
        new_admin: ctx.accounts.new_admin.key(),
        timestamp: clock.unix_timestamp,
    });

    msg!("Admin transfer completed");
    msg!("   Old admin: {}", old_admin);
    msg!("   New admin: {}", ctx.accounts.new_admin.key());

    Ok(())
}
