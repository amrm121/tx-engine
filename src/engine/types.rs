use std::fmt;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize, ser::StdError};

fn de_trim<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    s.trim().parse::<T>().map_err(serde::de::Error::custom)
}

fn de_trim_optional<'de, D>(deserializer: D) -> Result<Option<Decimal>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(s) if !s.trim().is_empty() => {
            s.trim().parse::<Decimal>()
                .map(Some)
                .map_err(serde::de::Error::custom)
        }
        _ => Ok(None),
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Transaction {
    #[serde(deserialize_with = "de_trim")]
    pub r#type: String,
    #[serde(deserialize_with = "de_trim")]
    pub client: u16,
    #[serde(deserialize_with = "de_trim")]
    pub tx: u32,
    #[serde(default, deserialize_with = "de_trim_optional")]
    pub amount: Option<Decimal>,
}

#[derive(Debug, Serialize)]
pub struct Balance {
    pub client: u16,
    pub available: Decimal,
    pub held: Decimal,
    pub total: Decimal,
    pub locked: bool
}

impl Balance {
    pub fn format(&self) -> Balance {
        Balance {
            client: self.client,
            available: self.available.round_dp(4),
            held: self.held.round_dp(4),
            total: self.total.round_dp(4),
            locked: self.locked,
        }
    }
}

impl Default for Balance {
    fn default() -> Self {
        Balance {
            client: 0,
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: false,
        }
    }
}

#[derive(Debug)]
pub enum DisputeStatus {
    Dispute,
    Resolve,
    Chargeback
}

#[derive(Debug)]
pub enum TransactionError {
    // Account errors
    AccountNotFound { tx_id: u32 },
    AccountIsLocked { tx_id: u32 },
    InsufficientBalance { tx_id: u32 },
    
    // Transaction errors
    InvalidTransaction { tx_id: u32 },
    DuplicateTransactionId { tx_id: u32 },
    NegativeAmount { tx_id: u32 },

    // Dispute errors
    AlreadyInDispute { tx_id: u32 },
    AlreadyResolved { tx_id: u32 },
    NotInDispute { tx_id: u32 },
    ClientMismatch { tx_id: u32, expected: u16, found: u16 },
}

impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TransactionError::InsufficientBalance{tx_id} => 
                write!(f, "Transaction {}: Insufficient balance for withdraw", tx_id),            
            TransactionError::AccountNotFound{tx_id} => 
                write!(f, "Transaction {}: Account not found", tx_id),
            TransactionError::InvalidTransaction{tx_id} => 
                write!(f, "Transaction {}: Invalid transaction format", tx_id),
            TransactionError::NegativeAmount{tx_id} => 
                write!(f, "Transaction {}: Can't deposit a negative amount", tx_id),
            TransactionError::DuplicateTransactionId{tx_id} => 
                write!(f, "Transaction {}: Transaction is not unique", tx_id),
            TransactionError::AlreadyInDispute{tx_id} => 
                write!(f, "Transaction {}: Transaction is already being disputed", tx_id),
            TransactionError::AlreadyResolved{tx_id} => 
                write!(f, "Transaction {}: Transaction is already being resolved", tx_id),
            TransactionError::NotInDispute{tx_id} => 
                write!(f, "Transaction {}: Disputed transaction not found", tx_id),
            TransactionError::ClientMismatch{tx_id, expected, found} => 
                write!(f, "Transaction {}: Client mistmatch (expected {}, found {})", tx_id, expected, found),
            TransactionError::AccountIsLocked{tx_id} => 
                write!(f, "Transaction {}: Account is locked", tx_id),
        }
    }
}

impl StdError for TransactionError {}
