use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_2022::{transfer_checked, Token2022};
use anchor_spl::token_interface::{Mint, TokenAccount, TransferChecked};
use std::str::FromStr;

declare_id!("5wim9LStNgXBSjf2Vh2U64d3jDcDVi9Nykrwfjoe9GB6");

#[program]
mod hello_anchor {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>, mint_key: Pubkey) -> Result<()> {
        let expected_owner =
            Pubkey::from_str("Hpf3FwvdWvawe2FqjbBfhFPHS31T1gKCdrU64EoKEqQP").unwrap();
        require_keys_eq!(
            ctx.accounts.signer.key(),
            expected_owner,
            CustomError::UnauthorizedInit
        );
        require_keys_eq!(
            ctx.accounts.token_mint.key(),
            mint_key,
            CustomError::TokenMisMatched
        );

        let config = &mut ctx.accounts.config;
        config.owner = ctx.accounts.signer.key();
        config.affiliate_token_account = ctx.accounts.affiliate_token_account.key();
        config.token_mint = ctx.accounts.token_mint.key();
        config.total = 0;
        config.last_month_total = 0;
        config.cur_month_total = 0;
        config.num_of_unranked = 0;
        config.num_of_degen = 0;
        config.num_of_hodler = 0;
        config.num_of_whale = 0;
        config.claim_commission = 0;
        config.is_paused = false;
        config.txn_count = 0;
        config.purchase_amount = 0;
        config.created_at = Clock::get()?.unix_timestamp;
        config.updated_at = Clock::get()?.unix_timestamp;
        config.reward_claim = false;

        Ok(())
    }
    pub fn pause(ctx: Context<OwnerOnly>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.is_paused = true;
        Ok(())
    }

    /// Owner can unpause
    pub fn unpause(ctx: Context<OwnerOnly>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.is_paused = false;
        Ok(())
    }
    pub fn update_pay_type(ctx: Context<OwnerOnly>, types: bool) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.type_sol = types;
        Ok(())
    }
    pub fn update_reward_status(ctx: Context<OwnerOnly>, status: bool) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.reward_claim = status;
        Ok(())
    }
    pub fn update_purchase_amount(ctx: Context<OwnerOnly>, amount: u64) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.purchase_amount = amount;
        Ok(())
    }
    pub fn update_suspend_auth(ctx: Context<OwnerUpdateAuth>, user: Pubkey) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let suspend_auth = &mut ctx.accounts.suspend_auth;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        suspend_auth.user = user;
        Ok(())
    }
    pub fn affiliate_suspend(ctx: Context<AffiliateSuspend>) -> Result<()> {
        let suspend_auth = &mut ctx.accounts.suspend_auth;
        require_keys_eq!(
            ctx.accounts.user.key(),
            suspend_auth.user,
            CustomError::UnauthorizedOwner
        );
        let affiliate_state = &mut ctx.accounts.affiliate_state;
        affiliate_state.is_active = false;
        Ok(())
    }
    pub fn register_affiliate(
        ctx: Context<RegisterAffiliate>,
        amount: u64,
        start_at: i64,
        end_at: i64,
        plan_id: String,
        referrer: Option<Pubkey>,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(!config.is_paused, CustomError::ContractPaused);
        require!(
            amount > config.purchase_amount,
            CustomError::InvalidPurchaseAmount
        );
        let affiliate_state = &mut ctx.accounts.affiliate_state;
        affiliate_state.user = ctx.accounts.signer.key();
        let now = Clock::get()?.unix_timestamp;
        require!(start_at >= now - 300, CustomError::InvalidStartTime);
        require!(end_at > start_at, CustomError::InvalidTimeRange);
        require!(end_at > now, CustomError::SubscriptionExpired);

        if let Some(refr) = referrer {
            // whale upgrade needs one holder, just a check
            let mut hodler = 0;
            if let Some(direct_ref_acc) = &mut ctx.accounts.direct_ref {
                require_keys_eq!(direct_ref_acc.key(), refr, CustomError::MisMatchReferrel);
                let percent: u64 = match direct_ref_acc.rank.as_str() {
                    "unranked" => 20,
                    "degen" | "hodler" | "whale" => 25,
                    _ => 0,
                };
                if direct_ref_acc.rank.as_str() == "hodler" {
                    hodler = 1
                }

                let d_ref_comm = amount
                    .checked_mul(percent)
                    .and_then(|v| v.checked_div(100))
                    .ok_or(CustomError::ArithmeticOverflow)?;

                if config.type_sol {
                    direct_ref_acc.total_commissions_sol = direct_ref_acc
                        .total_commissions_sol
                        .checked_add(d_ref_comm)
                        .ok_or(CustomError::ArithmeticOverflow)?;

                    direct_ref_acc.remain_commissions_sol = direct_ref_acc
                        .remain_commissions_sol
                        .checked_add(d_ref_comm)
                        .ok_or(CustomError::ArithmeticOverflow)?;
                } else {
                    direct_ref_acc.total_commissions = direct_ref_acc
                        .total_commissions
                        .checked_add(d_ref_comm)
                        .ok_or(CustomError::ArithmeticOverflow)?;

                    direct_ref_acc.remain_commissions = direct_ref_acc
                        .remain_commissions
                        .checked_add(d_ref_comm)
                        .ok_or(CustomError::ArithmeticOverflow)?;
                }

                direct_ref_acc.total_referrals = direct_ref_acc
                    .total_referrals
                    .checked_add(1)
                    .ok_or(CustomError::ArithmeticOverflow)?;

                direct_ref_acc.direct_referrals = direct_ref_acc
                    .direct_referrals
                    .checked_add(1)
                    .ok_or(CustomError::ArithmeticOverflow)?;

                // Level 2 implement
                if let Some(l2) = direct_ref_acc.referrel {
                    if let Some(level2_ref) = &mut ctx.accounts.level_2_ref {
                        require_keys_eq!(l2, level2_ref.key(), CustomError::MisMatchReferrel);

                        let percent_l2: u64 = match level2_ref.rank.as_str() {
                            "unranked" => 15,
                            "degen" => 15,
                            "hodler" => 15,
                            "whale" => 20,
                            _ => 0,
                        };
                        if level2_ref.rank.as_str() == "hodler" {
                            level2_ref.num_of_hodler = level2_ref
                                .num_of_hodler
                                .checked_add(hodler)
                                .ok_or(CustomError::ArithmeticOverflow)?;
                            hodler += 1
                        }
                        let l2_ref_comm = amount
                            .checked_mul(percent_l2)
                            .and_then(|v| v.checked_div(100))
                            .ok_or(CustomError::ArithmeticOverflow)?;
                         if config.type_sol {
                             level2_ref.total_commissions_sol = level2_ref
                                .total_commissions_sol
                                .checked_add(l2_ref_comm)
                                .ok_or(CustomError::ArithmeticOverflow)?;

                            level2_ref.remain_commissions_sol = level2_ref
                                .remain_commissions_sol
                                .checked_add(l2_ref_comm)
                                .ok_or(CustomError::ArithmeticOverflow)?; 

                         }else{
                             level2_ref.total_commissions = level2_ref
                            .total_commissions
                            .checked_add(l2_ref_comm)
                            .ok_or(CustomError::ArithmeticOverflow)?;

                            level2_ref.remain_commissions = level2_ref
                                .remain_commissions
                                .checked_add(l2_ref_comm)
                                .ok_or(CustomError::ArithmeticOverflow)?;
                         }

                       
                        level2_ref.total_referrals = level2_ref
                            .total_referrals
                            .checked_add(1)
                            .ok_or(CustomError::ArithmeticOverflow)?;

                        // Level 3 implement
                        if let Some(l3) = level2_ref.referrel {
                            if let Some(level3_ref) = &mut ctx.accounts.level_3_ref {
                                require_keys_eq!(
                                    l3,
                                    level3_ref.key(),
                                    CustomError::MisMatchReferrel
                                );

                                let percent_l3: u64 = match level3_ref.rank.as_str() {
                                    "unranked" => 15,
                                    "degen" => 25,
                                    "hodler" => 30,
                                    "whale" => 35,
                                    _ => 0,
                                };
                                if level3_ref.rank.as_str() == "hodler" {
                                    level3_ref.num_of_hodler = level3_ref
                                        .num_of_hodler
                                        .checked_add(hodler)
                                        .ok_or(CustomError::ArithmeticOverflow)?;
                                }
                                let l3_ref_comm = amount
                                    .checked_mul(percent_l3)
                                    .and_then(|v| v.checked_div(100))
                                    .ok_or(CustomError::ArithmeticOverflow)?;
                                if config.type_sol {
                                         level3_ref.total_commissions_sol = level3_ref
                                        .total_commissions_sol
                                        .checked_add(l3_ref_comm)
                                        .ok_or(CustomError::ArithmeticOverflow)?;

                                    level3_ref.remain_commissions_sol = level3_ref
                                        .remain_commissions_sol
                                        .checked_add(l3_ref_comm)
                                        .ok_or(CustomError::ArithmeticOverflow)?;

                                }else{
                                    level3_ref.total_commissions = level3_ref
                                        .total_commissions
                                        .checked_add(l3_ref_comm)
                                        .ok_or(CustomError::ArithmeticOverflow)?;

                                    level3_ref.remain_commissions = level3_ref
                                        .remain_commissions
                                        .checked_add(l3_ref_comm)
                                        .ok_or(CustomError::ArithmeticOverflow)?;
                                }
                                level3_ref.total_referrals = level3_ref
                                    .total_referrals
                                    .checked_add(1)
                                    .ok_or(CustomError::ArithmeticOverflow)?;
                            }
                        }
                    }
                }
            }
            affiliate_state.referrel = referrer;
        }

        affiliate_state.rank = "unranked".to_string();
        affiliate_state.is_active = true;
        affiliate_state.total_referrals = 0;
        affiliate_state.direct_referrals = 0;
        affiliate_state.num_of_hodler = 0;
        affiliate_state.total_commissions = 0;
        affiliate_state.claim_commissions = 0;
        affiliate_state.remain_commissions = 0;
        affiliate_state.sub_start_at = start_at;
        affiliate_state.sub_end_at = end_at;
        affiliate_state.plan_id = plan_id.clone();
        affiliate_state.sub_amount = amount;
        affiliate_state.created_at = Clock::get()?.unix_timestamp;
        affiliate_state.updated_at = Clock::get()?.unix_timestamp;

        config.num_of_unranked = config
            .num_of_unranked
            .checked_add(1)
            .ok_or(CustomError::ArithmeticOverflow)?;

        if config.type_sol {
            transfer(
                CpiContext::new(
                    ctx.accounts.system_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.signer.to_account_info(),
                        to: ctx.accounts.sol_wallet_account.to_account_info(),
                    },
                ),
                amount,
            )?;
        } else {
            let mint_decimals = ctx.accounts.token_mint.decimals;
            let cpi_accounts = TransferChecked {
                from: ctx.accounts.user_token_account.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.affiliate_token_account.to_account_info(),
                authority: ctx.accounts.signer.to_account_info(),
            };
            let cpi_ctx =
                CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
            transfer_checked(cpi_ctx, amount, mint_decimals)?;

            config.total = config
                .total
                .checked_add(amount)
                .ok_or(CustomError::ArithmeticOverflow)?;
            config.cur_month_total = config
                .cur_month_total
                .checked_add(amount)
                .ok_or(CustomError::ArithmeticOverflow)?;
        }

        let now = Clock::get()?.unix_timestamp;
        let date = timestamp_to_date(now);
        let last = timestamp_to_date(config.updated_at);

        let is_first_call_this_month = date.year != last.year || date.month != last.month;

        if is_first_call_this_month && date.day >= 1 {
            //Monthly rollover logic
            config.last_month_total = config.cur_month_total;

            // Create reward pools (1% each)
            let hodler_and_whale_pool = config.cur_month_total / 100;
            let whale_only_pool = config.cur_month_total / 100;

            // Count groups
            let hodler_whale_count = (config.num_of_hodler + config.num_of_whale) as u64;
            let whale_count = config.num_of_whale as u64;

            // Default rewards to 0 (avoid division by zero)
            let mut hodler_reward: u64 = 0;
            let mut whale_reward: u64 = 0;

            // Calculate hodler reward if any exist
            if hodler_whale_count > 0 {
                hodler_reward = hodler_and_whale_pool / hodler_whale_count;
            }

            // Calculate whale reward if any whales exist
            if whale_count > 0 {
                whale_reward = whale_only_pool / whale_count;
            }

            // Save reward values to config
            config.hodler_reward = hodler_reward;
            config.whale_reward = whale_reward + hodler_reward;

            // Reset monthly total and update timestamp
            config.cur_month_total = 0;
            config.updated_at = now;

            msg!(
                "Monthly payout for {}/{} executed successfully.",
                date.month,
                date.year
            );
        }

        Ok(())
    }
    pub fn sync_rank(ctx: Context<SyncRank>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let affiliate = &mut ctx.accounts.affiliate_state;

        require!(!config.is_paused, CustomError::ContractPaused);
        require_keys_eq!(
            ctx.accounts.signer.key(),
            affiliate.user,
            CustomError::UnauthorizedOwner
        );
        if !affiliate.is_active {
            return Err(CustomError::AffiliateInactive.into());
        }
        let direct = affiliate.direct_referrals;
        let hodler = affiliate.num_of_hodler;
        let mut new_rank = affiliate.rank.clone();

        if direct >= 3 {
            new_rank = "degen".to_string();
        }

        if direct >= 10 {
            new_rank = "hodler".to_string();
        }
        if direct >= 10 && hodler >= 1 {
            new_rank = "whale".to_string();
        }

        if new_rank != affiliate.rank {
            match affiliate.rank.as_str() {
                "unranked" => {
                    config.num_of_unranked = config.num_of_unranked.saturating_sub(1);
                }
                "degen" => {
                    config.num_of_degen = config.num_of_degen.saturating_sub(1);
                }
                "hodler" => {
                    config.num_of_hodler = config.num_of_hodler.saturating_sub(1);
                }
                _ => {}
            }
            affiliate.rank = new_rank.to_string();
            match new_rank.as_str() {
                "degen" => {
                    config.num_of_degen = config.num_of_degen.saturating_add(1);
                }
                "hodler" => {
                    config.num_of_hodler = config.num_of_hodler.saturating_add(1);
                }
                "whale" => {
                    config.num_of_whale = config.num_of_whale.saturating_add(1);
                }
                _ => {}
            }
            affiliate.updated_at = Clock::get()?.unix_timestamp;
        }
        Ok(())
    }
    pub fn affiliate_control(ctx: Context<AffiliateControl>, status: bool) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        let affiliate_state = &mut ctx.accounts.affiliate_state;
        affiliate_state.is_active = status;
        Ok(())
    }
    pub fn user_update_plan(
        ctx: Context<UserUpdatePlan>,
        amount: u64,
        start_at: i64,
        end_at: i64,
        plan_id: String,
        referrer: Option<Pubkey>,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(!config.is_paused, CustomError::ContractPaused);
        require!(amount > 0, CustomError::InvalidPurchaseAmount);
        require_keys_eq!(
            ctx.accounts.token_mint.key(),
            config.token_mint,
            CustomError::TokenMisMatched
        );
        let affiliate_state = &mut ctx.accounts.affiliate_state;
        require_keys_eq!(
            ctx.accounts.signer.key(),
            affiliate_state.user,
            CustomError::UnauthorizedOwner
        );
        let now = Clock::get()?.unix_timestamp;
        let current_at = Clock::get()?.unix_timestamp;

        require!(start_at >= now - 300, CustomError::InvalidStartTime);
        require!(end_at > start_at, CustomError::InvalidTimeRange);
        require!(end_at > now, CustomError::SubscriptionExpired);

        //Start update commission
        let mut exist = false;
        if let Some(saved) = affiliate_state.referrel {
            exist = true;
            if let Some(new_ref) = referrer {
                require_keys_eq!(saved, new_ref, CustomError::MisMatchReferrel);
            }
        }

        if let Some(refr) = referrer {
            // whale upgrade needs one holder, just a check
            let mut hodler = 0;
            if let Some(direct_ref_acc) = &mut ctx.accounts.direct_ref {
                require_keys_eq!(direct_ref_acc.key(), refr, CustomError::MisMatchReferrel);
                let percent: u64 = match direct_ref_acc.rank.as_str() {
                    "unranked" => 20,
                    "degen" | "hodler" | "whale" => 25,
                    _ => 0,
                };
                if direct_ref_acc.rank.as_str() == "hodler" {
                    hodler = 1
                }
                let d_ref_comm = amount
                    .checked_mul(percent)
                    .and_then(|v| v.checked_div(100))
                    .ok_or(CustomError::ArithmeticOverflow)?;

                direct_ref_acc.total_commissions = direct_ref_acc
                    .total_commissions
                    .checked_add(d_ref_comm)
                    .ok_or(CustomError::ArithmeticOverflow)?;

                direct_ref_acc.remain_commissions = direct_ref_acc
                    .remain_commissions
                    .checked_add(d_ref_comm)
                    .ok_or(CustomError::ArithmeticOverflow)?;

                if !exist {
                    direct_ref_acc.total_referrals = direct_ref_acc
                        .total_referrals
                        .checked_add(1)
                        .ok_or(CustomError::ArithmeticOverflow)?;
                    direct_ref_acc.direct_referrals = direct_ref_acc
                        .direct_referrals
                        .checked_add(1)
                        .ok_or(CustomError::ArithmeticOverflow)?;
                }

                // Level 2 implement
                if let Some(l2) = direct_ref_acc.referrel {
                    if let Some(level2_ref) = &mut ctx.accounts.level_2_ref {
                        require_keys_eq!(l2, level2_ref.key(), CustomError::MisMatchReferrel);

                        let percent_l2: u64 = match level2_ref.rank.as_str() {
                            "unranked" => 15,
                            "degen" => 15,
                            "hodler" => 15,
                            "whale" => 20,
                            _ => 0,
                        };
                        if level2_ref.rank.as_str() == "hodler" {
                            level2_ref.num_of_hodler = level2_ref
                                .num_of_hodler
                                .checked_add(hodler)
                                .ok_or(CustomError::ArithmeticOverflow)?;
                            hodler += 1
                        }
                        let l2_ref_comm = amount
                            .checked_mul(percent_l2)
                            .and_then(|v| v.checked_div(100))
                            .ok_or(CustomError::ArithmeticOverflow)?;

                        level2_ref.total_commissions = level2_ref
                            .total_commissions
                            .checked_add(l2_ref_comm)
                            .ok_or(CustomError::ArithmeticOverflow)?;

                        level2_ref.remain_commissions = level2_ref
                            .remain_commissions
                            .checked_add(l2_ref_comm)
                            .ok_or(CustomError::ArithmeticOverflow)?;
                        if !exist {
                            level2_ref.total_referrals = level2_ref
                                .total_referrals
                                .checked_add(1)
                                .ok_or(CustomError::ArithmeticOverflow)?;
                        }
                        // Level 3 implement
                        if let Some(l3) = level2_ref.referrel {
                            if let Some(level3_ref) = &mut ctx.accounts.level_3_ref {
                                require_keys_eq!(
                                    l3,
                                    level3_ref.key(),
                                    CustomError::MisMatchReferrel
                                );

                                let percent_l3: u64 = match level3_ref.rank.as_str() {
                                    "unranked" => 15,
                                    "degen" => 25,
                                    "hodler" => 30,
                                    "whale" => 35,
                                    _ => 0,
                                };
                                if level3_ref.rank.as_str() == "hodler" {
                                    level3_ref.num_of_hodler = level3_ref
                                        .num_of_hodler
                                        .checked_add(hodler)
                                        .ok_or(CustomError::ArithmeticOverflow)?;
                                }
                                let l3_ref_comm = amount
                                    .checked_mul(percent_l3)
                                    .and_then(|v| v.checked_div(100))
                                    .ok_or(CustomError::ArithmeticOverflow)?;

                                level3_ref.total_commissions = level3_ref
                                    .total_commissions
                                    .checked_add(l3_ref_comm)
                                    .ok_or(CustomError::ArithmeticOverflow)?;

                                level3_ref.remain_commissions = level3_ref
                                    .remain_commissions
                                    .checked_add(l3_ref_comm)
                                    .ok_or(CustomError::ArithmeticOverflow)?;
                                if !exist {
                                    level3_ref.total_referrals = level3_ref
                                        .total_referrals
                                        .checked_add(1)
                                        .ok_or(CustomError::ArithmeticOverflow)?;
                                }
                            }
                        }
                    }
                }
            }
            affiliate_state.referrel = referrer;
        }
        //Over update commission

        let date = timestamp_to_date(current_at);
        let last = timestamp_to_date(config.updated_at);

        // Condition: New month + time >= 1st 00:01
        let is_first_call_this_month = date.year != last.year || date.month != last.month;

        if is_first_call_this_month && date.day >= 1 {
            config.last_month_total = config.cur_month_total;

            // Create reward pools (1% each)
            let hodler_and_whale_pool = config.cur_month_total / 100;
            let whale_only_pool = config.cur_month_total / 100;

            // Count groups
            let hodler_whale_count = (config.num_of_hodler + config.num_of_whale) as u64;
            let whale_count = config.num_of_whale as u64;

            let mut hodler_reward: u64 = 0;
            let mut whale_reward: u64 = 0;

            // Calculate hodler reward if any exist
            if hodler_whale_count > 0 {
                hodler_reward = hodler_and_whale_pool / hodler_whale_count;
            }

            // Calculate whale reward if any whales exist
            if whale_count > 0 {
                whale_reward = whale_only_pool / whale_count;
            }

            // Save reward values to config
            config.hodler_reward = hodler_reward;
            config.whale_reward = whale_reward + hodler_reward;

            // Reset monthly total and update timestamp
            config.cur_month_total = 0;
            config.updated_at = current_at;

            msg!(
                "Monthly payout for {}/{} executed successfully.",
                date.month,
                date.year
            );
        }

        let mint_decimals = ctx.accounts.token_mint.decimals;

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.user_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.affiliate_token_account.to_account_info(),
            authority: ctx.accounts.signer.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);

        transfer_checked(cpi_ctx, amount, mint_decimals)?;
        affiliate_state.sub_start_at = start_at;
        affiliate_state.sub_end_at = end_at;
        affiliate_state.plan_id = plan_id.clone();
        affiliate_state.sub_amount = amount;
        config.total = config
            .total
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        config.cur_month_total = config
            .cur_month_total
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        Ok(())
    }
    pub fn user_claim_commission(ctx: Context<UserClaimCommission>) -> Result<()> {
        let config = &ctx.accounts.config;
        let affiliate_state = &mut ctx.accounts.affiliate_state;
        require!(!config.is_paused, CustomError::ContractPaused);
        require_keys_eq!(
            ctx.accounts.signer.key(),
            affiliate_state.user,
            CustomError::UnauthorizedOwner
        );
        if !affiliate_state.is_active {
            return Err(CustomError::AffiliateInactive.into());
        }

        require_keys_eq!(
            ctx.accounts.user_token_account.owner,
            ctx.accounts.signer.key(),
            CustomError::MisMatchAccount
        );

        require!(
            affiliate_state.remain_commissions > 0,
            CustomError::InsufficientCommissionBalance
        );
        let amount = affiliate_state.remain_commissions;

        let mint_decimals = ctx.accounts.token_mint.decimals;
        let cpi_accounts = TransferChecked {
            from: ctx.accounts.affiliate_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        };

        // PDA signer seeds (must match how vesting authority PDA was derived)
        let bump = ctx.bumps.config;
        let seeds = &[b"sosana-affiliate-pda".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );
        transfer_checked(cpi_ctx, amount, mint_decimals)?;

        let account_info = ctx.accounts.affiliate_token_account.to_account_info();
        let min_rent = Rent::get()?.minimum_balance(account_info.data_len());

        msg!("Minimum Rent : {}", min_rent);
        require!(
            account_info.lamports() >= min_rent,
            CustomError::AffiliateAccountNotRentExempt
        );

        ctx.accounts.config.total = ctx
            .accounts
            .config
            .total
            .checked_sub(amount)
            .ok_or(CustomError::ArithmeticUnderflow)?;
        ctx.accounts.config.claim_commission = ctx
            .accounts
            .config
            .claim_commission
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        affiliate_state.claim_commissions = affiliate_state
            .claim_commissions
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        affiliate_state.remain_commissions = affiliate_state
            .remain_commissions
            .checked_sub(amount)
            .ok_or(CustomError::ArithmeticUnderflow)?;
        affiliate_state.last_claim_at = Clock::get()?.unix_timestamp;
        ctx.accounts.config.txn_count = ctx
            .accounts
            .config
            .txn_count
            .checked_add(1)
            .ok_or(CustomError::ArithmeticOverflow)?;
        Ok(())
    }

    pub fn user_claim_reward(ctx: Context<UserClaimReward>) -> Result<()> {
        let config = &ctx.accounts.config;
        if !config.reward_claim {
            return Err(CustomError::RewardClaimDisabled.into());
        }
        let affiliate_state = &mut ctx.accounts.affiliate_state;

        // Contract must not be paused
        require!(!config.is_paused, CustomError::ContractPaused);

        // Only this affiliate user can claim their reward
        require_keys_eq!(
            ctx.accounts.signer.key(),
            affiliate_state.user,
            CustomError::UnauthorizedOwner
        );

        // Affiliate must be active
        if !affiliate_state.is_active {
            return Err(CustomError::AffiliateInactive.into());
        }

        let now = Clock::get()?.unix_timestamp;
        let date = timestamp_to_date(now);
        let last = timestamp_to_date(ctx.accounts.config.updated_at);

        let is_first_call_this_month = date.year != last.year || date.month != last.month;

        if is_first_call_this_month && date.day >= 1 {
            //Monthly rollover logic
            ctx.accounts.config.last_month_total = ctx.accounts.config.cur_month_total;

            // Create reward pools (1% each)
            let hodler_and_whale_pool = ctx.accounts.config.cur_month_total / 100;
            let whale_only_pool = ctx.accounts.config.cur_month_total / 100;

            // Count groups
            let hodler_whale_count =
                (ctx.accounts.config.num_of_hodler + ctx.accounts.config.num_of_whale) as u64;
            let whale_count = ctx.accounts.config.num_of_whale as u64;

            // Default rewards to 0 (avoid division by zero)
            let mut hodler_reward: u64 = 0;
            let mut whale_reward: u64 = 0;

            // Calculate hodler reward if any exist
            if hodler_whale_count > 0 {
                hodler_reward = hodler_and_whale_pool / hodler_whale_count;
            }

            // Calculate whale reward if any whales exist
            if whale_count > 0 {
                whale_reward = whale_only_pool / whale_count;
            }

            // Save reward values to config
            ctx.accounts.config.hodler_reward = hodler_reward;
            ctx.accounts.config.whale_reward = whale_reward + hodler_reward;

            // Reset monthly total and update timestamp
            ctx.accounts.config.cur_month_total = 0;
            ctx.accounts.config.updated_at = now;

            msg!(
                "Monthly payout for {}/{} executed successfully.",
                date.month,
                date.year
            );
        }

        // Determine reward based on rank
        let reward_amount: u64 = if affiliate_state.rank == "whale" {
            ctx.accounts.config.whale_reward
        } else if affiliate_state.rank == "hodler" {
            ctx.accounts.config.hodler_reward
        } else {
            return Err(CustomError::NotEligibleForReward.into());
        };

        // Must actually have some reward to claim
        require!(reward_amount > 0, CustomError::NoRewardAvailable);

        let now_date = timestamp_to_date(now);

        if affiliate_state.claim_reward_at != 0 {
            let last_claim = timestamp_to_date(affiliate_state.claim_reward_at);

            let already_claimed_this_month =
                now_date.year == last_claim.year && now_date.month == last_claim.month;

            require!(
                !already_claimed_this_month,
                CustomError::RewardAlreadyClaimedThisMonth
            );
        }

        // ---- Transfer reward from affiliate pool PDA to user ----
        let mint_decimals = ctx.accounts.token_mint.decimals;

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.affiliate_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        };

        // PDA signer seeds (must match how vesting authority PDA was derived)
        let bump = ctx.bumps.config;
        let seeds = &[b"sosana-affiliate-pda".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );

        transfer_checked(cpi_ctx, reward_amount, mint_decimals)?;

        let account_info = ctx.accounts.affiliate_token_account.to_account_info();
        let min_rent = Rent::get()?.minimum_balance(account_info.data_len());

        require!(
            account_info.lamports() >= min_rent,
            CustomError::AffiliateAccountNotRentExempt
        );

        ctx.accounts.config.total = ctx
            .accounts
            .config
            .total
            .checked_sub(reward_amount)
            .ok_or(CustomError::ArithmeticUnderflow)?;

        //last reward claim timestamp
        affiliate_state.claim_reward_at = now;

        ctx.accounts.config.txn_count = ctx
            .accounts
            .config
            .txn_count
            .checked_add(1)
            .ok_or(CustomError::ArithmeticOverflow)?;

        Ok(())
    }
    pub fn admin_withdraw(ctx: Context<AdminWithdraw>, amount: u64) -> Result<()> {
        let config = &ctx.accounts.config;
        // --- Security Checks ---
        require!(!config.is_paused, CustomError::ContractPaused);
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );

        // --- Ensure enough balance tracked in config.total (optional safeguard) ---
        require!(config.total >= amount, CustomError::InsufficientBalance);

        let mint_decimals = ctx.accounts.token_mint.decimals;

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.affiliate_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        };

        // PDA signer seeds (must match how vesting authority PDA was derived)
        let bump = ctx.bumps.config;
        let seeds = &[b"sosana-affiliate-pda".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );

        // --- Execute transfer ---
        transfer_checked(cpi_ctx, amount, mint_decimals)?;

        let account_info = ctx.accounts.affiliate_token_account.to_account_info();
        let min_rent = Rent::get()?.minimum_balance(account_info.data_len());

        require!(
            account_info.lamports() >= min_rent,
            CustomError::AffiliateAccountNotRentExempt
        );

        ctx.accounts.config.total = ctx
            .accounts
            .config
            .total
            .checked_sub(amount)
            .ok_or(CustomError::ArithmeticUnderflow)?;

        ctx.accounts.config.txn_count = ctx
            .accounts
            .config
            .txn_count
            .checked_add(1)
            .ok_or(CustomError::ArithmeticOverflow)?;

        msg!(
            "Admin withdrew {} tokens from affiliate pool successfully.",
            amount
        );

        Ok(())
    }

}

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// Config PDA. seed: b"sosana-affiliate-pda"
    #[account(init,
        payer = signer,
        seeds = [b"sosana-affiliate-pda"],
        bump,
        space = 8 + std::mem::size_of::<Config>() + 8)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = signer,
        seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = config,
    )]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[account]
pub struct Config {
    pub owner: Pubkey,
    pub affiliate_token_account: Pubkey,
    pub token_mint: Pubkey,
    pub total: u64,
    pub last_month_total: u64,
    pub cur_month_total: u64,
    pub claim_commission: u64,
    pub is_paused: bool,
    pub txn_count: u64,
    pub hodler_reward: u64,
    pub whale_reward: u64,
    pub num_of_unranked: u32,
    pub num_of_degen: u32,
    pub num_of_hodler: u32,
    pub num_of_whale: u32,
    pub updated_at: i64,
    pub created_at: i64,
    pub purchase_amount: u64,
    pub reward_claim: bool,
    pub type_sol: bool,
}

#[derive(Accounts)]
pub struct OwnerOnly<'info> {
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
}
#[derive(Accounts)]
pub struct OwnerUpdateAuth<'info> {
    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + std::mem::size_of::<SuspendAuth>() + 32,
        seeds = [b"suspend-affiliate"],
        bump
    )]
    pub suspend_auth: Account<'info, SuspendAuth>,
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
#[account]
pub struct SuspendAuth {
    pub user: Pubkey,
}
#[derive(Accounts)]
pub struct RegisterAffiliate<'info> {
    #[account(
        init,
        payer = signer,
        space =8 + std::mem::size_of::<AffiliateState>() + 8,
        seeds = [b"affiliate", signer.key().as_ref()],
        bump
    )]
    pub affiliate_state: Account<'info, AffiliateState>,
    #[account(mut)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config)]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub direct_ref: Option<Account<'info, AffiliateState>>,
    #[account(mut)]
    pub level_2_ref: Option<Account<'info, AffiliateState>>,
    #[account(mut)]
    pub level_3_ref: Option<Account<'info, AffiliateState>>,
    #[account(
        mut,
        seeds = [b"sol-wallet".as_ref()],
        bump,
        
    )]
    pub sol_wallet_account: SystemAccount<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
#[account]
pub struct AffiliateState {
    pub user: Pubkey,             // 32 bytes
    pub referrel: Option<Pubkey>, // 32 bytes
    pub rank: String,             // 32 bytes (max length)
    pub is_active: bool,          // 1 byte
    pub total_referrals: u32,     // 4 bytes
    pub direct_referrals: u32,    // 4 bytes
    pub num_of_hodler: u32,       // 4 bytes
    pub total_commissions: u64,   // 8 bytes
    pub claim_commissions: u64,   // 8 bytes
    pub remain_commissions: u64,  // 8 bytes
    pub last_claim_at: i64,       // 8 bytes
    pub sub_start_at: i64,
    pub sub_end_at: i64,
    pub plan_id: String,
    pub sub_amount: u64,
    pub claim_reward_at: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub total_commissions_sol: u64,  // 8 bytes
    pub claim_commissions_sol: u64,  // 8 bytes
    pub remain_commissions_sol: u64, // 8 bytes
}

#[derive(Accounts)]
pub struct SyncRank<'info> {
    #[account(mut)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
}
#[derive(Accounts)]
pub struct AffiliateControl<'info> {
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
}

#[derive(Accounts)]
pub struct AffiliateSuspend<'info> {
    #[account(mut, has_one = user)]
    pub suspend_auth: Account<'info, SuspendAuth>,
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
}

#[derive(Accounts)]
pub struct UserUpdatePlan<'info> {
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
    #[account(mut)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config)]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub direct_ref: Option<Account<'info, AffiliateState>>,
    #[account(mut)]
    pub level_2_ref: Option<Account<'info, AffiliateState>>,
    #[account(mut)]
    pub level_3_ref: Option<Account<'info, AffiliateState>>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
#[derive(Accounts)]
pub struct UserClaimCommission<'info> {
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
    #[account(mut, seeds = [b"sosana-affiliate-pda"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config)]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct UserClaimReward<'info> {
    #[account(mut)]
    pub affiliate_state: Account<'info, AffiliateState>,
    #[account(mut, seeds = [b"sosana-affiliate-pda"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config)]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AdminWithdraw<'info> {
    #[account(mut, seeds = [b"sosana-affiliate-pda"], bump)]
    pub config: Account<'info, Config>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"affiliate_token_account", config.key().as_ref(), token_mint.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = config
    )]
    pub affiliate_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>, // Admin's wallet token account

    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Debug)]
pub struct DateTimeParts {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}
#[error_code]
pub enum CustomError {
    #[msg("Unauthorized initializer")]
    UnauthorizedInit,
    #[msg("The token address does not match")]
    TokenMisMatched,
    #[msg("Unauthorized owner action")]
    UnauthorizedOwner,
    #[msg("Contract is paused")]
    ContractPaused,
    #[msg("Start time is invalid or too old.")]
    InvalidStartTime,
    #[msg("End time must be greater than start time.")]
    InvalidTimeRange,
    #[msg("Subscription already expired.")]
    SubscriptionExpired,
    #[msg("Referral mismatch: Provided referral does not match expected AffiliateState.")]
    MisMatchReferrel,
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,
    #[msg("Your Affiliate State is inactive currently")]
    AffiliateInactive,
    #[msg("You are not eligible for this reward tier.")]
    NotEligibleForReward,
    #[msg("No reward available to claim currently.")]
    NoRewardAvailable,
    #[msg("Reward already claimed for this month.")]
    RewardAlreadyClaimedThisMonth,
    #[msg("Affiliate token account not rent-exempt after transfer")]
    AffiliateAccountNotRentExempt,
    #[msg("Insufficient affiliate balance")]
    InsufficientBalance,
    #[msg("Signer Account and Wallet Account Mismatch")]
    MisMatchAccount,
    #[msg("You do not have enough commission balance to claim the requested amount.")]
    InsufficientCommissionBalance,
    #[msg("Reward claiming is disabled")]
    RewardClaimDisabled,
    #[msg("Amount must be greater than minimum purchase amount")]
    InvalidPurchaseAmount,
}

pub fn timestamp_to_date(timestamp: i64) -> DateTimeParts {
    const SECS_PER_MIN: i64 = 60;
    const SECS_PER_HOUR: i64 = 3600;
    const SECS_PER_DAY: i64 = 86400;

    let mut days = timestamp / SECS_PER_DAY;
    let mut secs_of_day = timestamp % SECS_PER_DAY;
    if secs_of_day < 0 {
        secs_of_day += SECS_PER_DAY;
        days -= 1;
    }

    let hour = (secs_of_day / SECS_PER_HOUR) as u8;
    let minute = ((secs_of_day % SECS_PER_HOUR) / SECS_PER_MIN) as u8;
    let second = (secs_of_day % SECS_PER_MIN) as u8;

    let mut year = 1970;
    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if days >= days_in_year {
            days -= days_in_year;
            year += 1;
        } else {
            break;
        }
    }

    let mut day_of_year = days;
    let month_days = [
        31,
        if is_leap_year(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];

    let mut month = 0;
    while day_of_year >= month_days[month] {
        day_of_year -= month_days[month];
        month += 1;
    }

    DateTimeParts {
        year,
        month: (month + 1) as u8,
        day: (day_of_year + 1) as u8,
        hour,
        minute,
        second,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}
