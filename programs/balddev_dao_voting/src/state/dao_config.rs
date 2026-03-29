use anchor_lang::prelude::*;

/// DAO Configuration (Singleton Account)
///
/// Stores global parameters for the balddev DAO governance system.
/// This account is initialized once and can only be modified by the admin.
///
/// # Security
/// - Only one instance exists (enforced by PDA derivation)
/// - Admin authority required for all modifications
/// - Tier thresholds and powers must be in ascending order
///
/// # PDA Seeds
/// `["dao_config"]`
#[account]
pub struct DaoConfig {
    /// Program upgrade authority (typically a Squads multisig)
    /// Has permission to update all DAO parameters
    pub admin: Pubkey,

    /// Metaplex NFT collection address for Owl NFTs
    /// Used to verify governance power via NFT ownership
    /// Production: 3Yqemc88mnNhQvUEW4NJMU7R93ap6ZCwLX5HzqJWZMJH
    pub owl_collection: Pubkey,

    /// Tier 1 threshold: Minimum number of Owl NFTs required
    /// Default: 1 (1 Owl = Tier 1)
    pub tier_1_threshold: u8,

    /// Tier 2 threshold: Minimum number of Owl NFTs required
    /// Default: 3 (3 Owls = Tier 2)
    pub tier_2_threshold: u8,

    /// Tier 3 threshold: Minimum number of Owl NFTs required
    /// Default: 6 (6+ Owls = Tier 3)
    pub tier_3_threshold: u8,

    /// Governance power for Tier 1 holders
    /// Default: 1 GP
    pub tier_1_power: u8,

    /// Governance power for Tier 2 holders
    /// Default: 2 GP
    pub tier_2_power: u8,

    /// Governance power for Tier 3 holders
    /// Default: 5 GP
    pub tier_3_power: u8,

    /// Number of council votes each wallet receives per month
    /// Non-stacking: unused votes do not carry over
    /// Default: 1 vote per month
    pub council_monthly_quota: u8,

    /// Total number of proposals created
    /// Used for sequential proposal ID generation
    pub proposal_count: u64,

    /// Pending admin for two-step admin transfer (SECURITY FIX #4)
    /// When Some(address), that address can call accept_admin to become new admin
    pub pending_admin: Option<Pubkey>,

    /// PDA bump seed for derivation
    pub bump: u8,

    /// Reserved space for future upgrades (95 bytes)
    /// Reduced from 128 to account for pending_admin field (33 bytes)
    pub reserved: [u8; 95],
}

impl DaoConfig {
    /// Space required for DaoConfig account (with discriminator)
    pub const SPACE: usize = 8 + // discriminator
        32 +     // admin
        32 +     // owl_collection
        1 +      // tier_1_threshold
        1 +      // tier_2_threshold
        1 +      // tier_3_threshold
        1 +      // tier_1_power
        1 +      // tier_2_power
        1 +      // tier_3_power
        1 +      // council_monthly_quota
        8 +      // proposal_count
        33 +     // pending_admin (Option<Pubkey> = 1 + 32)
        1 +      // bump
        95;      // reserved (reduced from 128)

    /// Calculates governance power based on Owl NFT count
    ///
    /// # Arguments
    /// * `owl_count` - Number of Owl NFTs owned by the wallet
    ///
    /// # Returns
    /// Governance power (GP) based on tier thresholds
    ///
    /// # Example
    /// ```
    /// // With default config: tier thresholds [1, 3, 6] -> powers [1, 2, 5]
    /// assert_eq!(config.calculate_gp(0), 0);  // No Owls = No GP
    /// assert_eq!(config.calculate_gp(2), 1);  // 2 Owls = Tier 1 = 1 GP
    /// assert_eq!(config.calculate_gp(4), 2);  // 4 Owls = Tier 2 = 2 GP
    /// assert_eq!(config.calculate_gp(8), 5);  // 8 Owls = Tier 3 = 5 GP
    /// ```
    pub fn calculate_gp(&self, owl_count: u8) -> u64 {
        if owl_count >= self.tier_3_threshold {
            return self.tier_3_power as u64;
        }
        if owl_count >= self.tier_2_threshold {
            return self.tier_2_power as u64;
        }
        if owl_count >= self.tier_1_threshold {
            return self.tier_1_power as u64;
        }
        0
    }

    /// Validates tier thresholds are in ascending order
    ///
    /// # Returns
    /// `true` if tier_1 < tier_2 < tier_3
    pub fn validate_thresholds(&self) -> bool {
        self.tier_1_threshold < self.tier_2_threshold
            && self.tier_2_threshold < self.tier_3_threshold
    }

    /// Validates tier powers are in ascending order
    ///
    /// # Returns
    /// `true` if tier_1 < tier_2 < tier_3
    pub fn validate_powers(&self) -> bool {
        self.tier_1_power < self.tier_2_power && self.tier_2_power < self.tier_3_power
    }
}
