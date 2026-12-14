use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke};

declare_id!("Fg6PaFpoGXkYsidMpWxTWqkZqGfT5nUFeQXR5jFJwQdS");

#[program]
pub mod hello_solana {
    use super::*;

    pub fn hello(_ctx: Context<Hello>) -> Result<()> {
        invoke(
            &Instruction {
                program_id: pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"),
                accounts: vec![],
                data: b"Hello, Solana!".to_vec(),
            },
            &[],
        )?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Hello {}
