use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWxTWqkZqGfT5nUFeQXR5jFJwQdS");

#[program]
pub mod calculator {
    use super::*;

    pub fn add(_ctx: Context<Calculate>, a: u32, b: u32) -> Result<u64> {
        Ok(u64::from(a) + u64::from(b))
    }

    pub fn multiply(_ctx: Context<Calculate>, a: u32, b: u32) -> Result<u64> {
        Ok(u64::from(a) * u64::from(b))
    }
}

#[derive(Accounts)]
pub struct Calculate {}
