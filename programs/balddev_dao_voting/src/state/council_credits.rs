use anchor_lang::prelude::*;

/// Council Credit Tracker Account
///
/// Tracks monthly council vote usage per wallet.
/// Resets each month (different PDA per year-month).
///
/// # Security
/// - PDA derivation ensures one tracker per (wallet, year_month)
/// - Year-month calculated from Clock sysvar (not user input)
/// - Admin and designated council wallets can have unlimited votes
///
/// # PDA Seeds
/// `["council_credits", wallet.key(), year_month.to_le_bytes()]`
/// where year_month is u32 in YYYYMM format (e.g., 202602)
#[account]
pub struct CouncilCreditTracker {
    /// Wallet being tracked
    pub wallet: Pubkey,

    /// Year-month in YYYYMM format (e.g., 202602 for Feb 2026)
    /// Used in PDA derivation to create separate tracker per month
    pub year_month: u32,

    /// Number of council votes used this month
    pub used_count: u8,

    /// Whether this wallet has unlimited council votes
    /// Set to `true` for:
    /// - Admin wallet (from dao_config.admin)
    /// - Designated council wallets:
    ///   - x9QDWHuHZFBfvna9hYKV2ax9j7M482muVvX14tfeNAn
    ///   - 683YtLApWepio8Biaqkz2rQaewQp1Rm9Cbuh2vA5YtMS
    pub unlimited: bool,

    /// PDA bump seed
    pub bump: u8,

    /// Reserved space for future fields (32 bytes)
    pub reserved: [u8; 32],
}

impl CouncilCreditTracker {
    /// Space required for CouncilCreditTracker account (with discriminator)
    pub const SPACE: usize = 8 + // discriminator
        32 +     // wallet
        4 +      // year_month
        1 +      // used_count
        1 +      // unlimited
        1 +      // bump
        32;      // reserved

    /// Checks if wallet has council credits remaining
    ///
    /// # Arguments
    /// * `quota` - Monthly quota from DAO config
    ///
    /// # Returns
    /// `true` if wallet can cast another council vote
    pub fn has_credits_remaining(&self, quota: u8) -> bool {
        self.unlimited || self.used_count < quota
    }

    /// Increments used count (for non-unlimited wallets)
    ///
    /// # Security
    /// Should be called AFTER vote is successfully cast
    pub fn increment_used(&mut self) {
        if !self.unlimited {
            self.used_count = self.used_count.saturating_add(1);
        }
    }
}
