use anchor_lang::prelude::*;
use crate::{error::DaoError, events::DaoInitialized, seeds::DAO_CONFIG_SEED, state::DaoConfig};

#[derive(Accounts)]
pub struct InitializeDao<'info> {
    /// DAO configuration singleton PDA
    #[account(
        init,
        payer = admin,
        space = DaoConfig::SPACE,
        seeds = [DAO_CONFIG_SEED],
        bump
    )]
    pub dao_config: Account<'info, DaoConfig>,

    /// Admin authority 
    /// This wallet will have admin privileges for all DAO operations
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeDao>,
    owl_collection: Pubkey,
    tier_1_threshold: u8,
    tier_2_threshold: u8,
    tier_3_threshold: u8,
    tier_1_power: u8,
    tier_2_power: u8,
    tier_3_power: u8,
    council_monthly_quota: u8,
) -> Result<()> {
    let dao_config = &mut ctx.accounts.dao_config;
    let clock = Clock::get()?;

    // Validate tier thresholds are in ascending order
    require!(
        tier_1_threshold < tier_2_threshold && tier_2_threshold < tier_3_threshold,
        DaoError::InvalidTierThresholds
    );

    // Validate tier powers are in ascending order
    require!(
        tier_1_power < tier_2_power && tier_2_power < tier_3_power,
        DaoError::InvalidTierPowers
    );

    // SECURITY FIX #11: Validate tier powers don't exceed reasonable maximum
    require!(
        tier_1_power <= 100 && tier_2_power <= 100 && tier_3_power <= 100,
        DaoError::TierPowerTooHigh
    );

    // Initialize DAO config
    dao_config.admin = ctx.accounts.admin.key();
    dao_config.owl_collection = owl_collection;
    dao_config.tier_1_threshold = tier_1_threshold;
    dao_config.tier_2_threshold = tier_2_threshold;
    dao_config.tier_3_threshold = tier_3_threshold;
    dao_config.tier_1_power = tier_1_power;
    dao_config.tier_2_power = tier_2_power;
    dao_config.tier_3_power = tier_3_power;
    dao_config.council_monthly_quota = council_monthly_quota;
    dao_config.proposal_count = 0;
    dao_config.pending_admin = None; // SECURITY FIX #4: Initialize pending admin
    dao_config.bump = ctx.bumps.dao_config;
    dao_config.reserved = [0; 95];

    // Emit initialization event
    emit!(DaoInitialized {
        dao_config: dao_config.key(),
        admin: ctx.accounts.admin.key(),
        owl_collection,
        timestamp: clock.unix_timestamp,
    });

    msg!("balddev DAO initialized successfully");
    msg!("   Admin: {}", dao_config.admin);
    msg!("   Owl Collection: {}", dao_config.owl_collection);
    msg!("   Tiers: [{}, {}, {}]", tier_1_threshold, tier_2_threshold, tier_3_threshold);
    msg!("   Powers: [{}, {}, {}]", tier_1_power, tier_2_power, tier_3_power);
    msg!("   Council Quota: {} votes/month", council_monthly_quota);

    Ok(())
}
