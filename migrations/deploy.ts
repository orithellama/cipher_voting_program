/**
 * balddev DAO Voting Program Deployment Script
 *
 * This script deploys and initializes the DAO with production configuration.
 * Run with: anchor run deploy
 */

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { BalddevDaoVoting } from "../target/types/balddev_dao_voting";
import { PublicKey, SystemProgram } from "@solana/web3.js";

// Production Configuration
const OWL_COLLECTION = new PublicKey("3Yqemc88mnNhQvUEW4NJMU7R93ap6ZCwLX5HzqJWZMJH");
const ADMIN_WALLET = new PublicKey("x9QDWHuHZFBfvna9hYKV2ax9j7M482muVvX14tfeNAn");

// Governance Power Tiers (from frontend config)
const TIER_1_THRESHOLD = 1;  // 1 Owl  = 1 GP
const TIER_1_POWER = 1;
const TIER_2_THRESHOLD = 3;  // 3 Owls = 2 GP
const TIER_2_POWER = 2;
const TIER_3_THRESHOLD = 6;  // 6+ Owls = 5 GP
const TIER_3_POWER = 5;

// Council voting quota
const COUNCIL_MONTHLY_QUOTA = 1;

export async function deploy(provider: anchor.AnchorProvider) {
  // Configure client to use the provider
  anchor.setProvider(provider);

  const program = anchor.workspace.BalddevDaoVoting as Program<BalddevDaoVoting>;
  const wallet = provider.wallet as anchor.Wallet;

  console.log("\nbalddev DAO Voting Program Deployment");
  console.log("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
  console.log(`Program ID: ${program.programId.toBase58()}`);
  console.log(`Deployer: ${wallet.publicKey.toBase58()}`);
  console.log(`Cluster: ${provider.connection.rpcEndpoint}`);
  console.log("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

  // Derive DAO config PDA
  const [daoConfigPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("dao_config")],
    program.programId
  );

  console.log(`DAO Config PDA: ${daoConfigPda.toBase58()}\n`);

  // Check if DAO is already initialized
  try {
    const existingConfig = await program.account.daoConfig.fetch(daoConfigPda);
    console.log("DAO already initialized!");
    console.log(`   Admin: ${existingConfig.admin.toBase58()}`);
    console.log(`   Collection: ${existingConfig.owlCollection.toBase58()}`);
    console.log(`   Proposals created: ${existingConfig.proposalCount}`);
    console.log("\nDeployment check complete - DAO is live\n");
    return;
  } catch (err) {
    // DAO not initialized yet, proceed with initialization
    console.log("Initializing new DAO configuration...\n");
  }

  try {
    // Initialize DAO
    const tx = await program.methods
      .initializeDao(
        TIER_1_THRESHOLD,
        TIER_1_POWER,
        TIER_2_THRESHOLD,
        TIER_2_POWER,
        TIER_3_THRESHOLD,
        TIER_3_POWER,
        COUNCIL_MONTHLY_QUOTA
      )
      .accounts({
        daoConfig: daoConfigPda,
        admin: wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("DAO Initialized Successfully!");
    console.log(`   Transaction: ${tx}\n`);

    // Fetch and display configuration
    const config = await program.account.daoConfig.fetch(daoConfigPda);

    console.log("Configuration:");
    console.log(`   Admin: ${config.admin.toBase58()}`);
    console.log(`   Owl Collection: ${config.owlCollection.toBase58()}`);
    console.log(`   Tier 1: ${config.tier1Threshold} Owls → ${config.tier1Power} GP`);
    console.log(`   Tier 2: ${config.tier2Threshold} Owls → ${config.tier2Power} GP`);
    console.log(`   Tier 3: ${config.tier3Threshold}+ Owls → ${config.tier3Power} GP`);
    console.log(`   Council Quota: ${config.councilMonthlyQuota} votes/month`);
    console.log(`   Proposals: ${config.proposalCount}\n`);

    console.log("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    console.log("Deployment Complete!");
    console.log("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    console.log("Next Steps:");
    console.log("   1. Update frontend with program ID");
    console.log("   2. Run tests: anchor test");
    console.log("   3. Create first proposal via frontend");
    console.log(`   4. Verify on explorer: https://explorer.solana.com/address/${program.programId.toBase58()}\n`);

  } catch (error) {
    console.error("Deployment failed:", error);
    throw error;
  }
}

// Auto-run if executed directly
if (require.main === module) {
  const provider = anchor.AnchorProvider.env();
  deploy(provider).then(
    () => process.exit(0),
    (err) => {
      console.error(err);
      process.exit(1);
    }
  );
}
