#!/bin/bash

# CipherDAO Mainnet Deployment Script
# Usage: ./scripts/deploy-mainnet.sh

set -e

echo "🚀 CipherDAO Mainnet Deployment Script"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Program ID
PROGRAM_ID="Cz7vK7QDJ8MYVUsgYxvEudXEZbAFqGYfzPuhUS5RWKjm"
ADMIN_WALLET="x9QDWHuHZFBfvna9hYKV2ax9j7M482muVvX14tfeNAn"
OWL_COLLECTION="3Yqemc88mnNhQvUEW4NJMU7R93ap6ZCwLX5HzqJWZMJH"

# Pre-flight checks
echo "${YELLOW}[1/7] Pre-flight Checks${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

# Check Solana CLI
if ! command -v solana &> /dev/null; then
    echo "${RED}❌ Solana CLI not found. Install from https://docs.solana.com/cli/install-solana-cli-tools${NC}"
    exit 1
fi

# Check Anchor CLI
if ! command -v anchor &> /dev/null; then
    echo "${RED}❌ Anchor CLI not found. Install with: cargo install --git https://github.com/coral-xyz/anchor anchor-cli${NC}"
    exit 1
fi

echo "${GREEN}✅ Solana CLI: $(solana --version)${NC}"
echo "${GREEN}✅ Anchor CLI: $(anchor --version)${NC}"
echo ""

# Check cluster
echo "${YELLOW}[2/7] Checking Solana Configuration${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

CURRENT_CLUSTER=$(solana config get | grep "RPC URL" | awk '{print $3}')
echo "Current cluster: $CURRENT_CLUSTER"

if [[ ! "$CURRENT_CLUSTER" == *"mainnet"* ]]; then
    echo "${RED}❌ Not connected to mainnet-beta${NC}"
    echo "Run: solana config set --url mainnet-beta"
    exit 1
fi

echo "${GREEN}✅ Connected to mainnet-beta${NC}"
echo ""

# Check wallet balance
echo "${YELLOW}[3/7] Checking Wallet Balance${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

WALLET_ADDRESS=$(solana address)
BALANCE=$(solana balance | awk '{print $1}')

echo "Deployment Wallet: $WALLET_ADDRESS"
echo "Balance: $BALANCE SOL"

# Check if balance is sufficient (need ~3 SOL)
if (( $(echo "$BALANCE < 3.0" | bc -l) )); then
    echo "${RED}❌ Insufficient balance. Need at least 3 SOL for deployment.${NC}"
    echo "Current balance: $BALANCE SOL"
    exit 1
fi

echo "${GREEN}✅ Sufficient balance for deployment${NC}"
echo ""

# Confirm deployment
echo "${YELLOW}[4/7] Deployment Confirmation${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "Program ID: $PROGRAM_ID"
echo "Admin Wallet: $ADMIN_WALLET"
echo "Owl Collection: $OWL_COLLECTION"
echo "Deployment Cost: ~2.5 SOL"
echo ""

read -p "${YELLOW}⚠️  Deploy to MAINNET? This is IRREVERSIBLE. (yes/no): ${NC}" -r
echo ""
if [[ ! $REPLY =~ ^[Yy][Ee][Ss]$ ]]; then
    echo "${RED}Deployment cancelled.${NC}"
    exit 0
fi

# Build
echo "${YELLOW}[5/7] Building Program${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

anchor build

if [ ! -f "target/deploy/cipher_dao_voting.so" ]; then
    echo "${RED}❌ Build failed. Binary not found.${NC}"
    exit 1
fi

BINARY_SIZE=$(ls -lh target/deploy/cipher_dao_voting.so | awk '{print $5}')
echo "${GREEN}✅ Build successful (Binary size: $BINARY_SIZE)${NC}"
echo ""

# Deploy
echo "${YELLOW}[6/7] Deploying to Mainnet${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "This will take 1-2 minutes..."
echo ""

anchor deploy --provider.cluster mainnet-beta

if [ $? -ne 0 ]; then
    echo "${RED}❌ Deployment failed.${NC}"
    exit 1
fi

echo ""
echo "${GREEN}✅ Program deployed successfully!${NC}"
echo ""

# Verify deployment
echo "${YELLOW}[7/7] Verifying Deployment${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

solana program show $PROGRAM_ID

echo ""
echo "${GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
echo "${GREEN}✅ MAINNET DEPLOYMENT COMPLETE!${NC}"
echo "${GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${NC}"
echo ""
echo "Program ID: $PROGRAM_ID"
echo "Explorer: https://explorer.solana.com/address/$PROGRAM_ID?cluster=mainnet-beta"
echo ""
echo "${YELLOW}⚠️  NEXT STEPS:${NC}"
echo "1. Switch to admin wallet:"
echo "   solana config set --keypair /path/to/admin-wallet.json"
echo ""
echo "2. Initialize the DAO:"
echo "   anchor run deploy --provider.cluster mainnet-beta"
echo ""
echo "3. Update frontend .env:"
echo "   NEXT_PUBLIC_VOTING_PROGRAM_ID=$PROGRAM_ID"
echo "   NEXT_PUBLIC_SOLANA_NETWORK=mainnet-beta"
echo ""
echo "4. Consider transferring upgrade authority to Squads multisig"
echo ""
echo "${GREEN}Deployment completed at: $(date)${NC}"
