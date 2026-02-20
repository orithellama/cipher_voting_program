use anchor_lang::prelude::*;
use crate::{error::DaoError, events::ConfigUpdated, state::DaoConfig};

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    /// DAO config to update (admin-only)
    #[account(
        mut,
        constraint = dao_config.admin == admin.key() @ DaoError::Unauthorized
    )]
    pub dao_config: Account<'info, DaoConfig>,

    /// Admin authority (must match dao_config.admin)
    pub admin: Signer<'info>,
}

pub fn handler(
    ctx: Context<UpdateConfig>,
    tier_1_threshold: Option<u8>,
    tier_2_threshold: Option<u8>,
    tier_3_threshold: Option<u8>,
    tier_1_power: Option<u8>,
    tier_2_power: Option<u8>,
    tier_3_power: Option<u8>,
    council_monthly_quota: Option<u8>,
    new_admin: Option<Pubkey>,
) -> Result<()> {
    let dao_config = &mut ctx.accounts.dao_config;
    let clock = Clock::get()?;

    // Update tier thresholds if provided
    if let Some(t1) = tier_1_threshold {
        dao_config.tier_1_threshold = t1;
    }
    if let Some(t2) = tier_2_threshold {
        dao_config.tier_2_threshold = t2;
    }
    if let Some(t3) = tier_3_threshold {
        dao_config.tier_3_threshold = t3;
    }

    // Validate tier thresholds are in ascending order
    require!(
        dao_config.validate_thresholds(),
        DaoError::InvalidTierThresholds
    );

    // Update tier powers if provided
    if let Some(p1) = tier_1_power {
        dao_config.tier_1_power = p1;
    }
    if let Some(p2) = tier_2_power {
        dao_config.tier_2_power = p2;
    }
    if let Some(p3) = tier_3_power {
        dao_config.tier_3_power = p3;
    }

    // Validate tier powers are in ascending order
    require!(
        dao_config.validate_powers(),
        DaoError::InvalidTierPowers
    );

    // SECURITY FIX #11: Validate tier powers don't exceed reasonable maximum
    require!(
        dao_config.tier_1_power <= 100 &&
        dao_config.tier_2_power <= 100 &&
        dao_config.tier_3_power <= 100,
        DaoError::TierPowerTooHigh
    );

    // Update council quota if provided
    if let Some(quota) = council_monthly_quota {
        dao_config.council_monthly_quota = quota;
    }

    // Update admin if provided (immediate single-step transfer)
    // SECURITY FIX VULN-04: Mirror the same guards used in transfer_admin.rs to
    // prevent permanent admin lockout via Pubkey::default() or the System program.
    if let Some(admin_key) = new_admin {
        require!(admin_key != Pubkey::default(), DaoError::InvalidAdmin);
        require!(admin_key != System::id(), DaoError::InvalidAdmin);
        msg!("Admin authority transferring from {} to {}", dao_config.admin, admin_key);
        dao_config.admin = admin_key;
    }

    // Emit event
    emit!(ConfigUpdated {
        dao_config: dao_config.key(),
        admin: dao_config.admin,
        updated_by: ctx.accounts.admin.key(),
        timestamp: clock.unix_timestamp,
    });

    msg!("DAO config updated successfully");
    msg!("   Tiers: [{}, {}, {}]", dao_config.tier_1_threshold, dao_config.tier_2_threshold, dao_config.tier_3_threshold);
    msg!("   Powers: [{}, {}, {}]", dao_config.tier_1_power, dao_config.tier_2_power, dao_config.tier_3_power);
    msg!("   Council Quota: {} votes/month", dao_config.council_monthly_quota);

    Ok(())
}
