# Solana Affiliate Program

An Anchor-based Solana affiliate and rewards program. It supports affiliate registration, referral commissions across three levels, rank-based monthly rewards, subscription plans, and owner administration.

## Features

- Affiliate registration with an optional referrer
- Direct and indirect referral commissions
- SOL or Token-2022 purchase payments
- Affiliate ranks: `unranked`, `degen`, `hodler`, and `whale`
- Monthly Hodler and Whale reward pools
- Commission and reward claims
- Affiliate activation, suspension, and pause controls
- Owner-only configuration and withdrawals

## Program

- Program ID: `5wim9LStNgXBSjf2Vh2U64d3jDcDVi9Nykrwfjoe9GB6`
- Framework: Anchor 0.29.0
- Runtime: Solana
- Token standard: SPL Token-2022

The program is implemented in [programs/hello-anchor/src/lib.rs](programs/hello-anchor/src/lib.rs).

## Program Accounts

| Account | PDA seed | Purpose |
| --- | --- | --- |
| `Config` | `b"sosana-affiliate-pda"` | Global configuration, totals, reward amounts, owner, and token settings |
| `AffiliateState` | `[b"affiliate", affiliate_user_pubkey]` | Affiliate profile, rank, referrals, subscription, and balances |
| `SuspendAuth` | `b"suspend-affiliate"` | Pubkey authorized to suspend affiliates |
| Affiliate token vault | `[b"affiliate_token_account", config_pubkey, mint_pubkey]` | PDA-owned Token-2022 vault |

The SOL wallet PDA uses seed `b"sol-wallet"` when SOL purchase mode is enabled.

## Rank Rules

Ranks are calculated with `syncRank`:

- `unranked`: default rank
- `degen`: at least 3 direct referrals
- `hodler`: at least 10 direct referrals
- `whale`: at least 10 direct referrals and at least 1 Hodler referral

Hodler and Whale ranks are eligible for monthly reward claims.

## Commission and Payment Modes

The owner can switch the payment mode with `updatePayType`.

- `false`: users pay with the configured Token-2022 mint
- `true`: users pay in SOL

When a new affiliate is registered, commissions may be allocated to:

- Level 1 referrer
- Level 2 referrer
- Level 3 referrer

Commission balances are tracked separately for token and SOL modes.

## Instructions

| Instruction | Access | Purpose |
| --- | --- | --- |
| `initialize` | Authorized initializer | Creates the global configuration and affiliate token vault |
| `pause` / `unpause` | Owner | Enables or disables contract operations |
| `updatePayType` | Owner | Switches between SOL and token payments |
| `updateRewardStatus` | Owner | Enables or disables reward claims |
| `updatePurchaseAmount` | Owner | Sets the minimum purchase amount |
| `updateSuspendAuth` | Owner | Sets the account allowed to suspend affiliates |
| `affiliateSuspend` | Suspension authority | Deactivates an affiliate |
| `registerAffiliate` | Affiliate | Creates an affiliate state and processes payment/referrals |
| `userUpdatePlan` | Affiliate owner | Updates subscription and plan details |
| `syncRank` | Affiliate owner | Recalculates the affiliate rank |
| `affiliateControl` | Owner | Activates or deactivates an affiliate |
| `userClaimCommission` | Affiliate owner | Claims earned commissions |
| `userClaimReward` | Hodler/Whale affiliate | Claims the monthly rank reward |
| `adminWithdraw` | Owner | Withdraws tokens from the affiliate vault |

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://solana.com/docs/intro/installation)
- [Anchor CLI 0.29.0](https://www.anchor-lang.com/docs/installation)
- Node.js and npm
- Yarn is optional for the Anchor scripts

Verify the tools:

```bash
solana --version
anchor --version
node --version
rustc --version
```

## Installation

```bash
npm install
```

## Local Development

Start a local Solana validator:

```bash
solana-test-validator
```

The validator should use localhost and the wallet configured in `Anchor.toml`:

```text
Cluster: http://127.0.0.1:8899
Wallet: ~/.config/solana/id.json
```

Create a local wallet if needed:

```bash
solana-keygen new --outfile ~/.config/solana/id.json
solana config set --url localhost
```

Build and deploy:

```bash
anchor build
anchor deploy
```

## Testing

Run the TypeScript test suite against a running local validator:

```bash
anchor test
```

Or run it directly:

```bash
npx ts-mocha -p ./tsconfig.json -t 1000000 "tests/**/*.ts"
```

Run the TypeScript formatter check:

```bash
npm run lint
```

Apply formatting:

```bash
npm run lint:fix
```

## Project Layout

```text
app/                     Application source placeholder
client/client.ts         Basic Anchor client balance example
migrations/deploy.ts     Anchor deployment migration
programs/hello-anchor/   Solana on-chain program
tests/                   Anchor and TypeScript integration tests
target/                  Generated IDs, artifacts, and deployment files
Anchor.toml              Cluster, wallet, program ID, and script configuration
Cargo.toml               Rust workspace configuration
package.json             Node dependencies and scripts
```

## Configuration Notes

- `Anchor.toml` is configured for localnet.
- The deploy and program keypair should remain separate and backed up securely.
- The initializer uses a fixed expected owner public key in `initialize`.
- Change the program ID and expected owner only when intentionally deploying under a new identity.
