use anchor_lang::prelude::*;
use crate::{error::DaoError, events::AdminTransferProposed, state::DaoConfig};

/// SECURITY FIX #4: Two-step admin transfer — propose
///
/// Current admin proposes a new admin. The new admin must call accept_admin to complete transfer.
/// This prevents accidental admin lockout due to typos or wrong addresses.
#[derive(Accounts)]
pub struct TransferAdmin<'info> {
    /// DAO configuration account
    #[account(
        mut,
        constraint = dao_config.admin == current_admin.key() @ DaoError::Unauthorized
    )]
    pub dao_config: Account<'info, DaoConfig>,

    /// Current admin (must sign)
    pub current_admin: Signer<'info>,
}

pub fn handler(ctx: Context<TransferAdmin>, new_admin: Pubkey) -> Result<()> {
    let dao_config = &mut ctx.accounts.dao_config;
    let clock = Clock::get()?;

    // Validate new admin is not default/system address
    require!(new_admin != Pubkey::default(), DaoError::InvalidAdmin);
    require!(new_admin != System::id(), DaoError::InvalidAdmin);

    // Set pending admin
    dao_config.pending_admin = Some(new_admin);

    // Emit event
    emit!(AdminTransferProposed {
        dao_config: dao_config.key(),
        current_admin: ctx.accounts.current_admin.key(),
        proposed_admin: new_admin,
        timestamp: clock.unix_timestamp,
    });

    msg!("Admin transfer proposed");
    msg!("   Current: {}", ctx.accounts.current_admin.key());
    msg!("   Proposed: {}", new_admin);
    msg!("   New admin must call accept_admin to complete transfer");

    Ok(())
}
