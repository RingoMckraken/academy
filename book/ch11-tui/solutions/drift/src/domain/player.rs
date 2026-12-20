use super::Credits;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WalletError {
    #[error("not enough credits: need {needed}, have {available}")]
    InsufficientFunds { needed: Credits, available: Credits },
    /// The balance would exceed `u64::MAX`. Unlikely, but a wrapped balance
    /// would be a silent, game-breaking bug, so it's an error.
    #[error("balance would overflow")]
    Overflow,
}

/// The player: a name and a wallet.
///
/// The balance is private. It changes only through `spend` and `earn`, which
/// check before they change anything, so a failed call leaves it untouched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    name: String,
    credits: Credits,
}

impl Player {
    pub fn new(name: impl Into<String>, credits: Credits) -> Player {
        Player {
            name: name.into(),
            credits,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn credits(&self) -> Credits {
        self.credits
    }

    /// Would `spend(amount)` succeed? Lets `World::buy` check before it
    /// moves any goods.
    pub fn check_can_spend(&self, amount: Credits) -> Result<(), WalletError> {
        if amount > self.credits {
            return Err(WalletError::InsufficientFunds {
                needed: amount,
                available: self.credits,
            });
        }
        Ok(())
    }

    pub fn check_can_earn(&self, amount: Credits) -> Result<(), WalletError> {
        self.credits
            .checked_add(amount)
            .map(|_| ())
            .ok_or(WalletError::Overflow)
    }

    pub fn spend(&mut self, amount: Credits) -> Result<(), WalletError> {
        self.check_can_spend(amount)?;
        self.credits = self
            .credits
            .checked_sub(amount)
            .expect("checked above: amount <= credits");
        Ok(())
    }

    pub fn earn(&mut self, amount: Credits) -> Result<(), WalletError> {
        self.credits = self
            .credits
            .checked_add(amount)
            .ok_or(WalletError::Overflow)?;
        Ok(())
    }
}

/// A fresh world's player: "Captain", with no money.
impl Default for Player {
    fn default() -> Player {
        Player::new("Captain", Credits::ZERO)
    }
}
