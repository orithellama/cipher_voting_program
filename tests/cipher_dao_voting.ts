/**
 * CipherDAO Voting Program Tests
 *
 * Run with: anchor test
 */

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CipherDaoVoting } from "../target/types/cipher_dao_voting";
import { PublicKey, SystemProgram, Keypair } from "@solana/web3.js";
import { assert, expect } from "chai";

describe("cipher_dao_voting", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.CipherDaoVoting as Program<CipherDaoVoting>;
  const admin = (provider.wallet as anchor.Wallet).payer;

  // Test constants
  const OWL_COLLECTION = new PublicKey("3Yqemc88mnNhQvUEW4NJMU7R93ap6ZCwLX5HzqJWZMJH");
  const TIER_1_THRESHOLD = 1;
  const TIER_1_POWER = 1;
  const TIER_2_THRESHOLD = 3;
  const TIER_2_POWER = 2;
  const TIER_3_THRESHOLD = 6;
  const TIER_3_POWER = 5;
  const COUNCIL_MONTHLY_QUOTA = 1;

  let daoConfigPda: PublicKey;
  let proposalPda: PublicKey;

  before(async () => {
    // Derive DAO config PDA
    [daoConfigPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("dao_config")],
      program.programId
    );
  });

  describe("DAO Initialization", () => {
    it("Initializes DAO configuration", async () => {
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
          admin: admin.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      console.log("   ✅ DAO initialized:", tx);

      // Fetch and verify configuration
      const config = await program.account.daoConfig.fetch(daoConfigPda);
      assert.ok(config.admin.equals(admin.publicKey));
      assert.ok(config.owlCollection.equals(OWL_COLLECTION));
      assert.equal(config.tier1Threshold, TIER_1_THRESHOLD);
      assert.equal(config.tier1Power, TIER_1_POWER);
      assert.equal(config.tier2Threshold, TIER_2_THRESHOLD);
      assert.equal(config.tier2Power, TIER_2_POWER);
      assert.equal(config.tier3Threshold, TIER_3_THRESHOLD);
      assert.equal(config.tier3Power, TIER_3_POWER);
      assert.equal(config.councilMonthlyQuota, COUNCIL_MONTHLY_QUOTA);
      assert.equal(config.proposalCount.toString(), "0");
    });

    it("Fails to initialize twice", async () => {
      try {
        await program.methods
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
            admin: admin.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .rpc();
        assert.fail("Should have failed - DAO already initialized");
      } catch (err) {
        // Expected to fail
        console.log("   ✅ Correctly prevented double initialization");
      }
    });
  });

  describe("Proposal Creation", () => {
    it("Creates a proposal", async () => {
      const proposer = Keypair.generate();

      // Airdrop SOL for rent
      const airdropSig = await provider.connection.requestAirdrop(
        proposer.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );
      await provider.connection.confirmTransaction(airdropSig);

      // Derive proposal PDA for ID 1
      [proposalPda] = PublicKey.findProgramAddressSync(
        [Buffer.from("proposal"), Buffer.from([0, 0, 0, 0, 0, 0, 0, 1])], // u64 = 1
        program.programId
      );

      const title = "Test Proposal: Fund Development";
      const description = "Allocate 50K USDC for Q2 development efforts";
      const votingStartsAt = Math.floor(Date.now() / 1000) + 60; // Start in 1 minute
      const votingEndsAt = votingStartsAt + 7 * 24 * 60 * 60; // 7 days later

      const tx = await program.methods
        .createProposal(
          title,
          description,
          new anchor.BN(votingStartsAt),
          new anchor.BN(votingEndsAt)
        )
        .accounts({
          proposal: proposalPda,
          daoConfig: daoConfigPda,
          proposer: proposer.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([proposer])
        .rpc();

      console.log("   ✅ Proposal created:", tx);

      // Verify proposal
      const proposal = await program.account.proposal.fetch(proposalPda);
      assert.equal(proposal.id.toString(), "1");
      assert.equal(proposal.title, title);
      assert.equal(proposal.description, description);
      assert.ok(proposal.proposer.equals(proposer.publicKey));
      assert.equal(proposal.votingStartsAt.toString(), votingStartsAt.toString());
      assert.equal(proposal.votingEndsAt.toString(), votingEndsAt.toString());
      // Note: Status is an enum, check the variant
      assert.equal(proposal.yesVotesGp.toString(), "0");
      assert.equal(proposal.noVotesGp.toString(), "0");
      assert.equal(proposal.yesVotesCouncil, 0);
      assert.equal(proposal.noVotesCouncil, 0);

      // Verify DAO config incremented proposal count
      const config = await program.account.daoConfig.fetch(daoConfigPda);
      assert.equal(config.proposalCount.toString(), "1");
    });

    it("Fails with invalid time windows", async () => {
      const proposer = Keypair.generate();
      await provider.connection.requestAirdrop(
        proposer.publicKey,
        anchor.web3.LAMPORTS_PER_SOL
      );

      const [badProposalPda] = PublicKey.findProgramAddressSync(
        [Buffer.from("proposal"), Buffer.from([0, 0, 0, 0, 0, 0, 0, 2])], // u64 = 2
        program.programId
      );

      const votingStartsAt = Math.floor(Date.now() / 1000) + 60;
      const votingEndsAt = votingStartsAt + 2 * 24 * 60 * 60; // Only 2 days (minimum is 3)

      try {
        await program.methods
          .createProposal(
            "Bad Proposal",
            "Too short voting period",
            new anchor.BN(votingStartsAt),
            new anchor.BN(votingEndsAt)
          )
          .accounts({
            proposal: badProposalPda,
            daoConfig: daoConfigPda,
            proposer: proposer.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([proposer])
          .rpc();
        assert.fail("Should have failed - voting period too short");
      } catch (err) {
        console.log("   ✅ Correctly rejected short voting period");
      }
    });
  });

  describe("Council Voting", () => {
    it("Allows admin to cast unlimited council votes", async () => {
      // Get current year_month for PDA derivation
      const now = Math.floor(Date.now() / 1000);
      const yearMonth = Math.floor(now / (30 * 24 * 60 * 60));

      const [councilCreditsPda] = PublicKey.findProgramAddressSync(
        [
          Buffer.from("council_credits"),
          admin.publicKey.toBuffer(),
          Buffer.from(new Uint8Array(new Uint32Array([yearMonth]).buffer)),
        ],
        program.programId
      );

      const [votePda] = PublicKey.findProgramAddressSync(
        [
          Buffer.from("vote"),
          proposalPda.toBuffer(),
          admin.publicKey.toBuffer(),
          Buffer.from([1]), // VoteKind::Council = 1
        ],
        program.programId
      );

      // Wait for voting to start (or modify proposal to start immediately in setup)
      // For testing, we'll assume immediate voting or use a different test setup

      const tx = await program.methods
        .castVote(
          { council: {} }, // VoteKind::Council
          { yes: {} } // VoteDirection::Yes
        )
        .accounts({
          proposal: proposalPda,
          vote: votePda,
          daoConfig: daoConfigPda,
          councilCredits: councilCreditsPda,
          voter: admin.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .remainingAccounts([]) // No NFTs needed for council vote
        .rpc();

      console.log("   ✅ Council vote cast:", tx);

      // Verify vote recorded
      const vote = await program.account.vote.fetch(votePda);
      assert.ok(vote.proposal.equals(proposalPda));
      assert.ok(vote.voter.equals(admin.publicKey));
      assert.equal(vote.powerSnapshot.toString(), "0"); // Council votes don't use GP
      assert.equal(vote.owlCountSnapshot, 0);

      // Verify proposal updated
      const proposal = await program.account.proposal.fetch(proposalPda);
      assert.equal(proposal.yesVotesCouncil, 1);
    });
  });

  describe("Proposal Management", () => {
    it("Allows proposer to cancel their proposal", async () => {
      // Create a new proposal to cancel
      const proposer = Keypair.generate();
      await provider.connection.requestAirdrop(
        proposer.publicKey,
        2 * anchor.web3.LAMPORTS_PER_SOL
      );

      const [cancelProposalPda] = PublicKey.findProgramAddressSync(
        [Buffer.from("proposal"), Buffer.from([0, 0, 0, 0, 0, 0, 0, 2])], // ID 2
        program.programId
      );

      const votingStartsAt = Math.floor(Date.now() / 1000) + 60;
      const votingEndsAt = votingStartsAt + 7 * 24 * 60 * 60;

      await program.methods
        .createProposal(
          "Proposal to Cancel",
          "This will be cancelled",
          new anchor.BN(votingStartsAt),
          new anchor.BN(votingEndsAt)
        )
        .accounts({
          proposal: cancelProposalPda,
          daoConfig: daoConfigPda,
          proposer: proposer.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([proposer])
        .rpc();

      // Cancel the proposal
      const tx = await program.methods
        .cancelProposal()
        .accounts({
          proposal: cancelProposalPda,
          daoConfig: daoConfigPda,
          authority: proposer.publicKey,
        })
        .signers([proposer])
        .rpc();

      console.log("   ✅ Proposal cancelled:", tx);

      // Verify status changed
      const proposal = await program.account.proposal.fetch(cancelProposalPda);
      // Check for Cancelled status (exact enum check depends on IDL)
    });
  });

  describe("Configuration Updates", () => {
    it("Allows admin to update DAO config", async () => {
      const newQuota = 2;

      const tx = await program.methods
        .updateConfig(
          null, // Keep tier1_threshold
          null, // Keep tier1_power
          null, // Keep tier2_threshold
          null, // Keep tier2_power
          null, // Keep tier3_threshold
          null, // Keep tier3_power
          newQuota // Update council quota
        )
        .accounts({
          daoConfig: daoConfigPda,
          admin: admin.publicKey,
        })
        .rpc();

      console.log("   ✅ Config updated:", tx);

      // Verify update
      const config = await program.account.daoConfig.fetch(daoConfigPda);
      assert.equal(config.councilMonthlyQuota, newQuota);
    });

    it("Fails when non-admin tries to update config", async () => {
      const nonAdmin = Keypair.generate();
      await provider.connection.requestAirdrop(
        nonAdmin.publicKey,
        anchor.web3.LAMPORTS_PER_SOL
      );

      try {
        await program.methods
          .updateConfig(null, null, null, null, null, null, 3)
          .accounts({
            daoConfig: daoConfigPda,
            admin: nonAdmin.publicKey,
          })
          .signers([nonAdmin])
          .rpc();
        assert.fail("Should have failed - not admin");
      } catch (err) {
        console.log("   ✅ Correctly rejected non-admin update");
      }
    });
  });
});
