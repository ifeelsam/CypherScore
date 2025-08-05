use arcis_imports::*;

#[encrypted]
mod circuits {
    use arcis_imports::*;

    pub struct CreditScoreInput {
        transaction_count: u32,
        wallet_age_days: u16,
        total_loans_taken: u16,
        successful_repayments: u16,
    }

    #[instruction]
    pub fn compute_privacy_preserving_credit_score(
        input_ctxt: Enc<Shared, CreditScoreInput>
    ) -> Enc<Shared, [u8; 32]> {
        let input = input_ctxt.to_arcis();

        let transaction_score = if input.transaction_count > 50 { 100u16 } else { (input.transaction_count as u16) * 2 };
        let lending_score = if input.total_loans_taken > 0 {
            (input.successful_repayments as u32 * 100 / input.total_loans_taken as u32) as u16
        } else {
            50u16
        };
        
        let age_score = if input.wallet_age_days > 365 { 100u16 } else { input.wallet_age_days / 4 };
        let final_score = 300 + ((transaction_score + lending_score + age_score) / 3) * 5;
        
        let risk_category = if final_score >= 750 { 1u8 } else if final_score >= 650 { 2u8 } else { 3u8 };
        let confidence_level = if input.transaction_count > 10 { 90u8 } else { 60u8 };

        let mut result = [0u8; 32];
        
        result[16] = (final_score % 256) as u8;     // Low byte of credit score
        result[17] = (final_score / 256) as u8;     // High byte of credit score
        result[18] = risk_category;
        result[19] = confidence_level;
        input_ctxt.owner.from_arcis(result)
    }
}
