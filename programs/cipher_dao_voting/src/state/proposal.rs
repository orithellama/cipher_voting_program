use anchor_lang::prelude::*;
use super::ProposalStatus;

/// Proposal Account
///
/// Represents a governance proposal with all voting data and metadata.
/// Each proposal has a unique sequential ID and tracks both governance
/// and council votes separately.
///
/// # Security
/// - PDA derivation prevents proposal ID conflicts
/// - Status transitions are enforced (can't vote after finalization)
/// - Time windows validated via Clock sysvar
///
/// # PDA Seeds
/// `["proposal", dao_config.key(), proposal_id.to_le_bytes()]`
#[account]
pub struct Proposal {
    /// Unique sequential proposal ID (auto-incremented)
    pub id: u64,

    /// Wallet that created this proposal
    pub proposer: Pubkey,

    /// Reference to DAO config (for tier/power lookup)
    pub dao_config: Pubkey,

    /// Proposal title (UTF-8 string, max 200 bytes)
    /// Stored as fixed-size array for constant account size
    pub title: [u8; 200],

    /// Actual length of title in bytes (for trimming)
    pub title_len: u8,

    /// Current proposal status
    pub status: ProposalStatus,

    /// Voting period start (Unix timestamp)
    /// Votes are only accepted when: starts_at <= now <= ends_at
    pub starts_at: i64,

    /// Voting period end (Unix timestamp)
    pub ends_at: i64,

    /// Total YES votes (governance power)
    pub yes_votes_gp: u64,

    /// Total NO votes (governance power)
    pub no_votes_gp: u64,

    /// Total YES votes (council)
    pub yes_votes_council: u32,

    /// Total NO votes (council)
    pub no_votes_council: u32,

    /// Minimum total governance power required to pass
    /// Example: 1000 GP means at least 1000 GP must vote (either direction)
    pub min_quorum_gp: u64,

    /// Percentage of YES votes required to pass (0-100)
    /// Example: 50 means >50% of votes must be YES
    pub pass_threshold: u8,

    /// Proposal creation timestamp
    pub created_at: i64,

    /// PDA bump seed
    pub bump: u8,

    /// Reserved space for future fields (128 bytes)
    pub reserved: [u8; 128],
}

impl Proposal {
    /// Space required for Proposal account (with discriminator)
    pub const SPACE: usize = 8 + // discriminator
        8 +      // id
        32 +     // proposer
        32 +     // dao_config
        200 +    // title
        1 +      // title_len
        1 +      // status (enum u8)
        8 +      // starts_at
        8 +      // ends_at
        8 +      // yes_votes_gp
        8 +      // no_votes_gp
        4 +      // yes_votes_council
        4 +      // no_votes_council
        8 +      // min_quorum_gp
        1 +      // pass_threshold
        8 +      // created_at
        1 +      // bump
        128;     // reserved

    /// Maximum allowed title length in bytes
    pub const MAX_TITLE_LEN: usize = 200;

    /// Minimum voting period (3 days in seconds)
    pub const MIN_VOTING_PERIOD_SECS: i64 = 3 * 24 * 60 * 60;

    /// Returns the proposal title as a UTF-8 string
    ///
    /// # Returns
    /// Trimmed title string (removes trailing zeros)
    pub fn get_title(&self) -> Result<String> {
        let len = self.title_len as usize;
        let bytes = &self.title[..len.min(Self::MAX_TITLE_LEN)];
        String::from_utf8(bytes.to_vec())
            .map_err(|_| error!(crate::error::DaoError::TitleTooLong))
    }

    /// Checks if proposal is currently accepting votes
    ///
    /// # Arguments
    /// * `clock` - Solana Clock sysvar
    ///
    /// # Returns
    /// `true` if status is Active and current time is within [starts_at, ends_at]
    pub fn is_voting_active(&self, clock: &Clock) -> bool {
        let now = clock.unix_timestamp;
        self.status == ProposalStatus::Active && now >= self.starts_at && now <= self.ends_at
    }

    /// Checks if voting period has ended
    ///
    /// # Arguments
    /// * `clock` - Solana Clock sysvar
    ///
    /// # Returns
    /// `true` if current time > ends_at
    pub fn has_ended(&self, clock: &Clock) -> bool {
        clock.unix_timestamp > self.ends_at
    }

    /// Calculates whether proposal should pass based on current votes
    ///
    /// # Logic
    /// 1. GP quorum must be met: total_gp >= min_quorum_gp
    /// 2. GP threshold must be met: (yes_gp / total_gp) >= pass_threshold
    /// 3. SECURITY FIX VULN-02: If any council votes exist, council must also agree
    ///    (simple majority: yes_council > no_council). A council majority-no or tie
    ///    vetoes the proposal even when GP conditions are satisfied.
    ///
    /// # Returns
    /// `true` if all three conditions are satisfied
    ///
    /// # Errors
    /// Returns ArithmeticOverflow if vote totals overflow during calculation
    pub fn should_pass(&self) -> Result<bool> {
        // SECURITY FIX #7: Explicit overflow checking instead of silent failure
        let total_gp = self
            .yes_votes_gp
            .checked_add(self.no_votes_gp)
            .ok_or(error!(crate::error::DaoError::ArithmeticOverflow))?;

        if total_gp == 0 {
            return Ok(false); // No governance votes cast
        }

        // Check GP quorum
        if total_gp < self.min_quorum_gp {
            return Ok(false);
        }

        // Check GP threshold (yes_gp / total_gp) >= (pass_threshold / 100)
        // Avoid division: yes_gp * 100 >= total_gp * pass_threshold
        let yes_pct = self
            .yes_votes_gp
            .checked_mul(100)
            .ok_or(error!(crate::error::DaoError::ArithmeticOverflow))?;

        let threshold_scaled = total_gp
            .checked_mul(self.pass_threshold as u64)
            .ok_or(error!(crate::error::DaoError::ArithmeticOverflow))?;

        if yes_pct < threshold_scaled {
            return Ok(false);
        }

        // SECURITY FIX VULN-02: Council votes are now a real co-requirement.
        // If any council votes were cast, they must also show a simple majority (yes > no).
        // A tie or majority-no acts as a council veto blocking the proposal.
        // If no council votes were cast at all, the GP result stands alone.
        let total_council = self
            .yes_votes_council
            .checked_add(self.no_votes_council)
            .ok_or(error!(crate::error::DaoError::ArithmeticOverflow))?;

        if total_council > 0 {
            // Use multiplication to avoid integer-division truncation:
            // yes_council > no_council  ⟺  yes_council * 2 > total_council
            let yes_council_double = (self.yes_votes_council as u64)
                .checked_mul(2)
                .ok_or(error!(crate::error::DaoError::ArithmeticOverflow))?;

            if yes_council_double <= total_council as u64 {
                return Ok(false); // Council veto: tie or majority no
            }
        }

        Ok(true)
    }
}
