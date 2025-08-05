use anchor_lang::prelude::*;
use arcium_anchor::{
    comp_def_offset, derive_cluster_pda, derive_comp_def_pda, derive_comp_pda, derive_execpool_pda,
    derive_mempool_pda, derive_mxe_pda, init_comp_def, queue_computation, ComputationOutputs,
    ARCIUM_CLOCK_ACCOUNT_ADDRESS, ARCIUM_STAKING_POOL_ACCOUNT_ADDRESS,
    CLUSTER_PDA_SEED, COMP_DEF_PDA_SEED, COMP_PDA_SEED, EXECPOOL_PDA_SEED, 
    MEMPOOL_PDA_SEED, MXE_PDA_SEED,
};
use arcium_client::idl::arcium::{
    types::Argument,
    accounts::{PersistentMXEAccount, ComputationDefinitionAccount, Cluster, StakingPoolAccount, ClockAccount},
    program::Arcium,
    ID as ARCIUM_PROG_ID,
};
use arcium_macros::{
    arcium_callback, arcium_program, callback_accounts, init_computation_definition_accounts,
    queue_computation_accounts,
};

const COMP_DEF_OFFSET_CREDIT_SCORE: u32 = comp_def_offset("compute_privacy_preserving_credit_score");

declare_id!("58bLnHQiY17kMicwQZsiofdJNPsjuwAgJcRDZ68iLRXP");

#[arcium_program]
pub mod cipher_score {
    use super::*;

    pub fn init_credit_score_comp_def(
        ctx: Context<InitCreditScoreCompDef>,
    ) -> Result<()> {
        init_comp_def(ctx.accounts, true, None, None)?;
        Ok(())
    }

    pub fn compute_credit_score(
        ctx: Context<ComputeCreditScore>,
        computation_offset: u64,
        transaction_count: [u8; 32],
        avg_transaction_value: [u8; 32],
        wallet_age_days: [u8; 32],
        total_loans_taken: [u8; 32],
        successful_repayments: [u8; 32],
        liquidation_events: [u8; 32],
        avg_balance_last_30_days: [u8; 32],
        balance_volatility_score: [u8; 32],
        unique_protocols_used: [u8; 32],
        governance_participation: [u8; 32],
        pub_key: [u8; 32],
        nonce: u128,
    ) -> Result<()> {
        let args = vec![
            Argument::EncryptedU32(transaction_count),
            Argument::EncryptedU64(avg_transaction_value),
            Argument::EncryptedU16(wallet_age_days),
            Argument::EncryptedU16(total_loans_taken),
            Argument::EncryptedU16(successful_repayments),
            Argument::EncryptedU8(liquidation_events),
            Argument::EncryptedU64(avg_balance_last_30_days),
            Argument::EncryptedU16(balance_volatility_score),
            Argument::EncryptedU8(unique_protocols_used),
            Argument::EncryptedU8(governance_participation),
            Argument::ArcisPubkey(pub_key),
            Argument::PlaintextU128(nonce),
        ];

        queue_computation(ctx.accounts, computation_offset, args, vec![], None)?;
        Ok(())
    }

    #[arcium_callback(encrypted_ix = "compute_privacy_preserving_credit_score")]
    pub fn compute_privacy_preserving_credit_score_callback(
        ctx: Context<ComputeCreditScoreCallback>,
        output: ComputationOutputs,
    ) -> Result<()> {
        // Handle ComputationOutputs correctly based on the working medical records example
        let bytes = if let ComputationOutputs::Bytes(bytes) = output {
            bytes
        } else {
            return Err(ErrorCode::AbortedComputation.into());
        };

        // Skip the first 32 bytes (following the medical records pattern)
        let bytes = bytes.iter().skip(32).cloned().collect::<Vec<_>>();

        // Parse the credit score output from bytes
        // Assuming the output structure: nonce(16) + credit_score(2) + risk_category(1) + confidence_level(1)
        let nonce: [u8; 16] = bytes[0..16].try_into().unwrap();
        let credit_score = u16::from_le_bytes([bytes[16], bytes[17]]);
        let risk_category = bytes[18];
        let confidence_level = bytes[19];

        emit!(CreditScoreEvent {
            score: credit_score,
            risk_category,
            confidence_level,
            nonce,
        });

        Ok(())
    }
}

#[init_computation_definition_accounts("compute_privacy_preserving_credit_score", payer)]
#[derive(Accounts)]
pub struct InitCreditScoreCompDef<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, address = derive_mxe_pda!())]
    pub mxe_account: Box<Account<'info, PersistentMXEAccount>>,
    #[account(mut)]
    /// CHECK: comp_def_account, checked by Arcium program
    pub comp_def_account: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub arcium_program: Program<'info, Arcium>,
}

#[queue_computation_accounts("compute_privacy_preserving_credit_score", payer)]
#[derive(Accounts)]
#[instruction(computation_offset: u64)]
pub struct ComputeCreditScore<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(address = derive_mxe_pda!())]
    pub mxe_account: Account<'info, PersistentMXEAccount>,
    #[account(mut, address = derive_mempool_pda!())]
    /// CHECK: mempool_account, checked by Arcium program
    pub mempool_account: UncheckedAccount<'info>,
    #[account(mut, address = derive_execpool_pda!())]
    /// CHECK: executing_pool, checked by Arcium program
    pub executing_pool: UncheckedAccount<'info>,
    #[account(mut, address = derive_comp_pda!(computation_offset))]
    /// CHECK: computation_account, checked by Arcium program
    pub computation_account: UncheckedAccount<'info>,
    #[account(address = derive_comp_def_pda!(COMP_DEF_OFFSET_CREDIT_SCORE))]
    pub comp_def_account: Account<'info, ComputationDefinitionAccount>,
    #[account(mut, address = derive_cluster_pda!(mxe_account))]
    pub cluster_account: Account<'info, Cluster>,
    #[account(mut, address = ARCIUM_STAKING_POOL_ACCOUNT_ADDRESS)]
    pub pool_account: Account<'info, StakingPoolAccount>,
    #[account(address = ARCIUM_CLOCK_ACCOUNT_ADDRESS)]
    pub clock_account: Account<'info, ClockAccount>,
    pub system_program: Program<'info, System>,
    pub arcium_program: Program<'info, Arcium>,
}

#[callback_accounts("compute_privacy_preserving_credit_score", payer)]
#[derive(Accounts)]
pub struct ComputeCreditScoreCallback<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub arcium_program: Program<'info, Arcium>,
    #[account(address = derive_comp_def_pda!(COMP_DEF_OFFSET_CREDIT_SCORE))]
    pub comp_def_account: Account<'info, ComputationDefinitionAccount>,
    #[account(address = ::anchor_lang::solana_program::sysvar::instructions::ID)]
    /// CHECK: instructions_sysvar
    pub instructions_sysvar: AccountInfo<'info>,
}

#[event]
pub struct CreditScoreEvent {
    pub score: u16,
    pub risk_category: u8, 
    pub confidence_level: u8,
    pub nonce: [u8; 16],
}

#[error_code]
pub enum ErrorCode {
    #[msg("The computation was aborted")]
    AbortedComputation,
}