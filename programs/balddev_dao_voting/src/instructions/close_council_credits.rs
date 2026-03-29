use anchor_lang::prelude::*;
use crate::{
    error::DaoError,
    events::CouncilCreditsClosed,
    state::CouncilCreditTracker,
};

/// Close a CouncilCreditTracker account and reclaim its rent.
///
/// # Security Fix: VULN-05
///
/// The CastVote instruction always creates a `council_credits` account via
/// `init_if_needed`, even for `VoteKind::Governance` votes where the account
/// is never used. This locks approximately 0.00111 SOL per (wallet, month) pair
/// with no recovery path.
///
/// This instruction allows the wallet that owns a CouncilCreditTracker to close it
/// and recover the rent. It can be called once the account is no longer needed
/// (e.g., after the month has passed). There is no restriction on timing —
/// a wallet may reclaim rent at any point, since the PDA seeds include the
/// year-month, making each month's tracker a separate account.
///
/// # Security
/// - Only the wallet recorded in `council_credits.wallet` can close the account
/// - Closing does not affect any proposal votes already cast (tallies are stored
///   on the Proposal account, not here)
/// - Unlimited wallets (admin / council) can also close their trackers; a new
///   one will be created automatically on next council vote
#[derive(Accounts)]
pub struct CloseCouncilCredits<'info> {
    /// Council credit tracker to close — must belong to the signer
    #[account(
        mut,
        close = rent_receiver,
        constraint = council_credits.wallet == wallet.key() @ DaoError::Unauthorized
    )]
    pub council_credits: Account<'info, CouncilCreditTracker>,

    /// Wallet that owns this tracker (must sign)
    pub wallet: Signer<'info>,

    /// Account to receive the reclaimed rent (typically the wallet itself)
    /// CHECK: Rent destination is freely chosen by the wallet owner. No validation needed.
    #[account(mut)]
    pub rent_receiver: UncheckedAccount<'info>,
}

pub fn handler(ctx: Context<CloseCouncilCredits>) -> Result<()> {
    let credits = &ctx.accounts.council_credits;
    let clock = Clock::get()?;
    let rent_returned = credits.to_account_info().lamports();

    emit!(CouncilCreditsClosed {
        wallet: credits.wallet,
        year_month: credits.year_month,
        used_count: credits.used_count,
        rent_returned,
        timestamp: clock.unix_timestamp,
    });

    msg!(
        "Council credits account closed: wallet={}, month={}, used={}, rent={}",
        credits.wallet,
        credits.year_month,
        credits.used_count,
        rent_returned,
    );

    Ok(())
}
