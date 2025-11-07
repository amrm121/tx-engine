use std::collections::BTreeMap;

use super::types::{Transaction, Balance, DisputeStatus, TransactionError};

pub fn process_transaction(
    transaction: Transaction, 
    balances: &mut BTreeMap<u16, Balance>, 
    deposit_transactions: &mut BTreeMap<u32, Transaction>,
    disputed_transactions: &mut BTreeMap<u32, DisputeStatus>,
) -> Result<(), TransactionError> {
    match &transaction.r#type[..] {
        "deposit" => process_deposit(transaction, balances, deposit_transactions),
        "withdrawal" => process_withdrawal(transaction, balances),
        "dispute" => process_dispute(transaction, balances, deposit_transactions, disputed_transactions),
        "resolve" => process_resolve(transaction, balances, deposit_transactions, disputed_transactions),
        "chargeback" => process_chargeback(transaction, balances, deposit_transactions, disputed_transactions),
        _ => {
            Err(TransactionError::InvalidTransaction {tx_id: transaction.tx})
        }
    }
}


fn process_deposit(
    transaction: Transaction,
    balances: &mut BTreeMap<u16, Balance>, 
    deposit_transactions: &mut BTreeMap<u32, Transaction>,
) -> Result<(), TransactionError> {
    if let Some(amount) = transaction.amount {
        if amount.is_sign_negative() { 
            return Err(TransactionError::NegativeAmount { tx_id: transaction.tx })
        }
        if deposit_transactions.contains_key(&transaction.tx) { 
            return Err(TransactionError::DuplicateTransactionId { tx_id: transaction.tx })
        }
        deposit_transactions.insert(transaction.tx, transaction.clone());

        match balances.get_mut(&transaction.client) {
            Some(client_balance) => {
                if client_balance.locked {
                    Err(TransactionError::AccountIsLocked { tx_id: transaction.tx })
                } else {
                    client_balance.available = client_balance.available.saturating_add(amount);
                    client_balance.total = client_balance.total.saturating_add(amount);

                    Ok(())
                }
            },
            None => {
                balances.insert(transaction.client, Balance {
                    client: transaction.client,
                    available: amount,
                    total: amount,
                    ..Default::default()
                });
                Ok(())
            }
        }

    } else {
        Err(TransactionError::InvalidTransaction { tx_id: transaction.tx })
    }
}

fn process_withdrawal(
    transaction: Transaction, 
    balances: &mut BTreeMap<u16, Balance>,
) -> Result<(), TransactionError> {
    if let Some(amount) = transaction.amount {
        if amount.is_sign_negative() { 
            return Err(TransactionError::NegativeAmount { tx_id: transaction.tx })
        }
        match balances.get_mut(&transaction.client) {
            Some(client_balance) => {
                if client_balance.locked {
                    return Err(TransactionError::AccountIsLocked { tx_id: transaction.tx })
                }
                if client_balance.available >= amount {
                    client_balance.available = client_balance.available.saturating_sub(amount);
                    client_balance.total = client_balance.total.saturating_sub(amount);

                    Ok(())
                } else {
                    Err(TransactionError::InsufficientBalance {tx_id: transaction.tx})
                }
            },
            None => {
                Err(TransactionError::AccountNotFound {tx_id: transaction.tx})
            }
        }
    } else {
        Err(TransactionError::InvalidTransaction {tx_id: transaction.tx})
    }
}

fn process_dispute(
    transaction: Transaction, 
    balances: &mut BTreeMap<u16, Balance>, 
    deposit_transactions: &mut BTreeMap<u32, Transaction>,
    disputed_transactions: &mut BTreeMap<u32, DisputeStatus>,
) -> Result<(), TransactionError> {
    if disputed_transactions.contains_key(&transaction.tx) {
        Err(TransactionError::AlreadyInDispute { tx_id: transaction.tx })
    } else {
        if let Some(disputed_tx) = deposit_transactions.get_mut(&transaction.tx) {
            //what if transaction client is different from transaction in storage?
            if disputed_tx.client != transaction.client {
                Err(TransactionError::ClientMismatch { 
                    tx_id: transaction.tx, 
                    expected: disputed_tx.client, 
                    found: transaction.client 
                })
            } else {
                balances.entry(transaction.client).and_modify(|client_balance|{
                    if let Some(amount) = disputed_tx.amount {
                        client_balance.available = client_balance.available.saturating_sub(amount); 
                        client_balance.held = client_balance.held.saturating_add(amount);
                    }
                });
                disputed_transactions.insert(transaction.tx, DisputeStatus::Dispute);
                Ok(())
            }
        } else {
            // err tx not found for dispute
            Err(TransactionError::NotInDispute { tx_id: transaction.tx })
        }
    }
}

fn process_resolve(
    transaction: Transaction, 
    balances: &mut BTreeMap<u16, Balance>, 
    deposit_transactions: &mut BTreeMap<u32, Transaction>,
    disputed_transactions: &mut BTreeMap<u32, DisputeStatus>,
) -> Result<(), TransactionError> {
    if let Some(dispute_status) = disputed_transactions.get(&transaction.tx) {
        match dispute_status {
            DisputeStatus::Dispute => {
                //resolve
                if let Some(disputed_tx) = deposit_transactions.get_mut(&transaction.tx) {
                    if disputed_tx.client != transaction.client {
                        Err(TransactionError::ClientMismatch { 
                            tx_id: transaction.tx, 
                            expected: disputed_tx.client, 
                            found: transaction.client 
                        })
                    } else {
                        balances.entry(transaction.client).and_modify(|client_balance|{
                        if let Some(amount) = disputed_tx.amount {
                            client_balance.available = client_balance.available.saturating_add(amount); 
                            client_balance.held = client_balance.held.saturating_sub(amount);
                        }
                        });
                        disputed_transactions.insert(transaction.tx, DisputeStatus::Resolve);
                        Ok(())
                    }
                } else {
                    Err(TransactionError::NotInDispute { tx_id: transaction.tx })
                }
            },
            DisputeStatus::Resolve => {
                Err(TransactionError::AlreadyResolved { tx_id: transaction.tx })
            },
            DisputeStatus::Chargeback => {
                Err(TransactionError::NotInDispute { tx_id: transaction.tx })
            }
        }
    } else {
        Err(TransactionError::NotInDispute { tx_id: transaction.tx })
    }
}

fn process_chargeback(
    transaction: Transaction, 
    balances: &mut BTreeMap<u16, Balance>, 
    deposit_transactions: &mut BTreeMap<u32, Transaction>,
    disputed_transactions: &mut BTreeMap<u32, DisputeStatus>,
) -> Result<(), TransactionError> {
    if let Some(dispute_status) = disputed_transactions.get(&transaction.tx) {
        match dispute_status {
            DisputeStatus::Dispute => {
                if let Some(disputed_tx) = deposit_transactions.get_mut(&transaction.tx) {
                    if disputed_tx.client != transaction.client {
                        Err(TransactionError::ClientMismatch { 
                            tx_id: transaction.tx, 
                            expected: disputed_tx.client, 
                            found: transaction.client 
                        })
                    } else {
                        balances.entry(transaction.client).and_modify(|client_balance|{
                        if let Some(amount) = disputed_tx.amount {                                    
                            client_balance.held = client_balance.held.saturating_sub(amount);
                            client_balance.total = client_balance.total.saturating_sub(amount);
                            client_balance.locked = true;
                        }
                        });
                        disputed_transactions.insert(transaction.tx, DisputeStatus::Chargeback);
                        Ok(())
                    }
                } else {
                    Err(TransactionError::NotInDispute { tx_id: transaction.tx })
                }
            },
            DisputeStatus::Resolve => {
                Err(TransactionError::AlreadyResolved { tx_id: transaction.tx })
            },
            DisputeStatus::Chargeback => {
                Err(TransactionError::NotInDispute { tx_id: transaction.tx })
            }
        }
    } else {
        Err(TransactionError::NotInDispute { tx_id: transaction.tx })
    }
}