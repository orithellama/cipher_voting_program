use anchor_lang::prelude::*;

/// PDA seed constants for program-derived addresses.
/// All seed prefixes used throughout the program are centralized here
/// to ensure consistency and maintainability.

/// Seed for DAO config PDA: [DAO_CONFIG_SEED]
/// Singleton account storing global DAO parameters
pub const DAO_CONFIG_SEED: &[u8] = b"dao_config";

/// Seed for proposal PDA: [PROPOSAL_SEED, dao_config, proposal_id_le]
/// One proposal per ID, derived from DAO config + sequential ID
pub const PROPOSAL_SEED: &[u8] = b"proposal";

/// Seed for vote PDA: [VOTE_SEED, proposal, voter, vote_kind_u8]
/// Enforces one vote per (proposal, voter, kind) combination
/// vote_kind_u8: 0 = Governance, 1 = Council
pub const VOTE_SEED: &[u8] = b"vote";

/// Seed for council credit tracker PDA: [COUNCIL_CREDITS_SEED, voter, year_month_le]
/// Tracks monthly council vote usage per wallet
pub const COUNCIL_CREDITS_SEED: &[u8] = b"council_credits";

/// Derives the canonical PDA for the DAO config singleton
///
/// Seeds: [DAO_CONFIG_SEED]
#[inline]
pub fn derive_dao_config_pda(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[DAO_CONFIG_SEED], program_id)
}

/// Derives the canonical PDA for a Proposal
///
/// Seeds: [PROPOSAL_SEED, dao_config, proposal_id_le]
#[inline]
pub fn derive_proposal_pda(
    program_id: &Pubkey,
    dao_config: &Pubkey,
    proposal_id: u64,
) -> (Pubkey, u8) {
    let id_le = proposal_id.to_le_bytes();
    Pubkey::find_program_address(
        &[PROPOSAL_SEED, dao_config.as_ref(), &id_le],
        program_id,
    )
}

/// Derives the canonical PDA for a Vote
///
/// Seeds: [VOTE_SEED, proposal, voter, vote_kind_u8]
///
/// # vote_kind_u8 values:
/// - 0 = Governance (NFT-weighted)
/// - 1 = Council (credit-based)
#[inline]
pub fn derive_vote_pda(
    program_id: &Pubkey,
    proposal: &Pubkey,
    voter: &Pubkey,
    vote_kind_u8: u8,
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[VOTE_SEED, proposal.as_ref(), voter.as_ref(), &[vote_kind_u8]],
        program_id,
    )
}

/// Derives the canonical PDA for a CouncilCreditTracker
///
/// Seeds: [COUNCIL_CREDITS_SEED, voter, year_month_le]
///
/// # year_month format:
/// YYYYMM as u32 (e.g., 202602 for February 2026)
#[inline]
pub fn derive_council_credits_pda(
    program_id: &Pubkey,
    voter: &Pubkey,
    year_month: u32,
) -> (Pubkey, u8) {
    let ym_le = year_month.to_le_bytes();
    Pubkey::find_program_address(
        &[COUNCIL_CREDITS_SEED, voter.as_ref(), &ym_le],
        program_id,
    )
}

/// Converts VoteKind enum to u8 for PDA derivation
///
/// # Returns
/// - 0 for Governance
/// - 1 for Council
#[inline]
pub fn vote_kind_to_u8(vote_kind: &crate::state::VoteKind) -> u8 {
    match vote_kind {
        crate::state::VoteKind::Governance => 0,
        crate::state::VoteKind::Council => 1,
    }
}

/// Calculates current year-month as u32 (YYYYMM format)
///
/// # Arguments
/// * `clock` - Solana Clock sysvar
///
/// # Returns
/// YYYYMM as u32 (e.g., 202602)
///
/// # Example
/// ```
/// let ym = current_year_month(&clock);
/// // If current date is Feb 8, 2026 -> returns 202602
/// ```
#[inline]
pub fn current_year_month(clock: &Clock) -> u32 {
    let unix_ts = clock.unix_timestamp;
    let secs_per_day: i64 = 86400;
    let days_since_epoch = unix_ts / secs_per_day;

    // Approximate year and month from days since Unix epoch
    // Unix epoch: Jan 1, 1970
    let mut year = 1970;
    let mut remaining_days = days_since_epoch as u32;

    // Simple year calculation (ignoring leap seconds for simplicity)
    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if remaining_days >= days_in_year {
            remaining_days -= days_in_year;
            year += 1;
        } else {
            break;
        }
    }

    // Calculate month from remaining days
    let days_in_months = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    // SECURITY FIX #3: Corrected month calculation to prevent off-by-one error
    let mut month = 1u32;
    for &days in days_in_months.iter() {
        if remaining_days < days {
            break;
        }
        remaining_days -= days;
        month += 1;
    }

    // SECURITY FIX #3: Clamp month to valid range (1-12) as safety guarantee
    month = month.min(12).max(1);

    // Return YYYYMM format
    year as u32 * 100 + month
}

/// Checks if a year is a leap year
#[inline]
fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}
