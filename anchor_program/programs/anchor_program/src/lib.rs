use anchor_lang::prelude::*;

declare_id!("3quDafxhnzuB3YUCngpJYqNwo6pgb5MM1get52dUQ669");

#[program]
pub mod anchor_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
