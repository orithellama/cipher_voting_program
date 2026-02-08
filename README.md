# CipherDAO Voting Program

**Secure on-chain governance for the Cipher Ecosystem**

[![Anchor Version](https://img.shields.io/badge/anchor-0.31.1-blue)](https://www.anchor-lang.com/)
[![Solana Version](https://img.shields.io/badge/solana-2.1.0-purple)](https://solana.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

---

## Overview

CipherDAO Voting Program is a fully decentralized, on-chain governance system built with Anchor for the Cipher Ecosystem. It enables **NFT-weighted governance** combined with a **council-based protection mechanism** for early-stage decision-making.

### Key Features

**NFT-Based Voting Power** - Tiered governance power based on Owl NFT ownership
**Council Voting System** - Monthly council credits with unlimited votes for designated wallets
**Ownership Snapshots** - Immutable voting power captured at first vote per proposal
**On-Chain Proposal Storage** - Fully decentralized proposal lifecycle management
**Secure Vote Recording** - One vote per wallet per proposal with cryptographic guarantees
**Configurable Quorum & Thresholds** - Flexible governance parameters per proposal
**Admin Controls** - Update governance parameters and emergency pause mechanisms

---

## Architecture

### Governance Model

**Governance Votes (GP-based):**
- **Tier 1**: 1 Owl = 1 Governance Power (GP)
- **Tier 2**: 3 Owls = 2 GP
- **Tier 3**: 6+ Owls = 5 GP

**Council Votes:**
- Every wallet receives **1 council vote per month** (non-stacking)
- Official council wallets have **unlimited council votes**
- Admin wallet has **unlimited votes + admin privileges**

### Security Features

**PDA-Based Account Security** - All accounts use canonical PDAs
**Ownership Snapshots** - Prevents vote manipulation via NFT transfers
**One Vote Constraint** - Enforced via PDA uniqueness constraints
**Timestamp Validation** - Clock-based proposal lifecycle enforcement
**Admin Authority Checks** - Critical operations require admin signature
**Overflow Protection** - Safe math operations throughout

---

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools) 2.1.0+
- [Anchor](https://www.anchor-lang.com/docs/installation) 0.31.1+
- [Node.js](https://nodejs.org/) 18+

### Installation

```bash
# Clone the repository
git clone <your-repo-url>
cd cipher-dao-voting-program

# Install dependencies
npm install

# Build the program
anchor build

# Run tests
anchor test
```

### Deployment

#### Program ID
- **All Environments**: `Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm`

#### Devnet Deployment
```bash
# Set cluster to devnet
solana config set --url devnet

# Deploy program
anchor deploy --provider.cluster devnet

# Initialize DAO (switch to admin wallet first)
anchor run deploy --provider.cluster devnet
```

#### Mainnet Deployment
```bash
# Quick deployment (automated script)
./scripts/deploy-mainnet.sh

# OR manual deployment
solana config set --url mainnet-beta
anchor deploy --provider.cluster mainnet-beta

# Initialize DAO (switch to admin wallet first)
anchor run deploy --provider.cluster mainnet-beta
```

**⚠️ Important**: Read [MAINNET_DEPLOYMENT.md](./MAINNET_DEPLOYMENT.md) before deploying to mainnet!

#### Post-Deployment
- **Explorer**: https://explorer.solana.com/address/Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm?cluster=mainnet-beta
- **Update Frontend**: Set `NEXT_PUBLIC_VOTING_PROGRAM_ID=Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm`

---

## Program Structure

```
cipher-dao-voting-program/
├── programs/
│   └── cipher_dao_voting/
│       └── src/
│           ├── lib.rs                 # Program entry point
│           ├── error.rs               # Error definitions
│           ├── events.rs              # Event logs
│           ├── seeds.rs               # PDA seed constants
│           ├── state/                 # Account state definitions
│           │   ├── mod.rs
│           │   ├── dao_config.rs
│           │   ├── proposal.rs
│           │   ├── vote.rs
│           │   └── council_credits.rs
│           └── instructions/          # Instruction handlers
│               ├── mod.rs
│               ├── initialize_dao.rs
│               ├── create_proposal.rs
│               ├── cast_vote.rs
│               ├── finalize_proposal.rs
│               └── update_config.rs
├── tests/                             # Integration tests
├── migrations/                        # Deployment scripts
└── target/                            # Build artifacts
```

---

## Usage

### Initialize DAO

```typescript
import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { CipherDaoVoting } from './target/types/cipher_dao_voting';

const program = anchor.workspace.CipherDaoVoting as Program<CipherDaoVoting>;

await program.methods
  .initializeDao(
    adminWallet,
    owlCollectionAddress,
    1, 3, 6,  // tier thresholds
    1, 2, 5,  // tier powers
    1         // council monthly quota
  )
  .accounts({
    daoConfig: daoConfigPda,
    admin: adminWallet.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

### Create Proposal

```typescript
await program.methods
  .createProposal(
    proposalId,
    "Allocate treasury funds to LP incentives",
    1000,    // min quorum (e.g., 1000 GP)
    50,      // pass threshold (50%)
    startsAt,
    endsAt
  )
  .accounts({
    proposal: proposalPda,
    proposer: wallet.publicKey,
    daoConfig: daoConfigPda,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

### Cast Vote

```typescript
await program.methods
  .castVote(
    { governance: {} },  // vote kind: governance or council
    { yes: {} }          // direction: yes or no
  )
  .accounts({
    proposal: proposalPda,
    vote: votePda,
    voter: wallet.publicKey,
    daoConfig: daoConfigPda,
    // ... NFT verification accounts
  })
  .rpc();
```

---

## Integration with Frontend

The program is designed to integrate seamlessly with your existing CipherDAO Next.js frontend:

1. **Replace Supabase vote API** with on-chain transactions
2. **Keep Supabase for indexing** (read-only) to maintain fast queries
3. **Use existing wallet authentication** - no changes needed
4. **Maintain UX patterns** - transaction signing replaces API calls

See [cipher_dao.MD](./cipher_dao.MD) for detailed integration guide.

---

## Testing

```bash
# Run all tests
anchor test

# Run specific test file
anchor test tests/voting.ts

# Run with verbose output
anchor test -- --verbose
```

---

## Security Considerations

### Auditing Status

**This program has not been audited.** Use at your own risk.

### Known Considerations

- **NFT Verification**: Uses Metaplex Token Metadata for ownership verification
- **Snapshot Timing**: Ownership snapshot taken at first vote, not at proposal creation
- **Council Credits**: Monthly quota resets based on UTC month boundaries
- **Clock Dependency**: Proposal timing relies on Solana's Clock sysvar

### Recommended Pre-Launch Actions

1. Complete professional security audit
2. Deploy to devnet and run comprehensive tests
3. Bug bounty program on mainnet deployment
4. Gradual rollout with low-stakes proposals first
5. Multi-sig control for program upgrades

---

## Documentation

- [Technical Architecture](./cipher_dao.MD) - Detailed design document
- [API Reference](./docs/api.md) - Instruction and account reference
- [Integration Guide](./docs/integration.md) - Frontend integration walkthrough
- [Security Best Practices](./docs/security.md) - Deployment and operational security

---

## Contributing

We welcome contributions! Please see [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines.

### Development Workflow

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Run tests (`anchor test`)
4. Commit your changes (`git commit -m 'Add amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

---

## License

This project is licensed under the MIT License - see [LICENSE](./LICENSE) file for details.

---

## Support

- **Documentation**: [docs.cipherlabsx.com](https://docs.cipherlabsx.com)
- **Discord**: [Join our community](https://discord.gg/cipher)
- **Twitter**: [@cipherlabsx](https://twitter.com/cipherlabsx)
- **Security**: security@cipherlabsx.com