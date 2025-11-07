#[cfg(test)]
mod tests {
    use rust_decimal_macros::dec;
    use rust_decimal::Decimal;
    use crate::*;

    fn create_balance(client: u16, available: Decimal, held: Decimal, total: Decimal, locked: bool) -> Balance {
        Balance { client, available, held, total, locked }
    }

    fn create_transaction(tx_type: &str, client: u16, tx: u32, amount: Option<Decimal>) -> Transaction {
        Transaction {
            r#type: tx_type.to_string(),
            client,
            tx,
            amount,
        }
    }

    #[test]
    fn test_deposit_success() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let tx = create_transaction("deposit", 1, 1, Some(dec!(100.0)));
        let result = process_transaction(tx, &mut balances, &mut deposits, &mut disputes);

        assert!(result.is_ok());
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(100.0));
        assert_eq!(balance.total, dec!(100.0));
        assert_eq!(balance.held, dec!(0.0));
    }

    #[test]
    fn test_deposit_multiple_clients() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("deposit", 2, 2, Some(dec!(200.0))), &mut balances, &mut deposits, &mut disputes).unwrap();

        assert_eq!(balances.get(&1).unwrap().total, dec!(100.0));
        assert_eq!(balances.get(&2).unwrap().total, dec!(200.0));
    }

    #[test]
    fn test_deposit_negative_amount() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let tx = create_transaction("deposit", 1, 1, Some(dec!(-50.0)));
        let result = process_transaction(tx, &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NegativeAmount { tx_id: 1 })));
    }

    #[test]
    fn test_deposit_duplicate_tx_id() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("deposit", 1, 1, Some(dec!(50.0))), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::DuplicateTransactionId { tx_id: 1 })));
        assert_eq!(balances.get(&1).unwrap().total, dec!(100.0)); // Should remain unchanged
    }

    #[test]
    fn test_deposit_no_amount() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let tx = create_transaction("deposit", 1, 1, None);
        let result = process_transaction(tx, &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::InvalidTransaction { tx_id: 1 })));
    }

    #[test]
    fn test_withdrawal_success() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("withdrawal", 1, 2, Some(dec!(30.0))), &mut balances, &mut deposits, &mut disputes);

        assert!(result.is_ok());
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(70.0));
        assert_eq!(balance.total, dec!(70.0));
    }

    #[test]
    fn test_withdrawal_insufficient_balance() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("withdrawal", 1, 2, Some(dec!(150.0))), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::InsufficientBalance { tx_id: 2 })));
        assert_eq!(balances.get(&1).unwrap().total, dec!(100.0)); // Should remain unchanged
    }

    #[test]
    fn test_withdrawal_account_not_found() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let result = process_transaction(create_transaction("withdrawal", 1, 1, Some(dec!(50.0))), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::AccountNotFound { tx_id: 1 })));
    }

    #[test]
    fn test_withdrawal_negative_amount() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("withdrawal", 1, 2, Some(dec!(-50.0))), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NegativeAmount { tx_id: 2 })));
    }

    #[test]
    fn test_withdrawal_no_amount() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("withdrawal", 1, 2, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::InvalidTransaction { tx_id: 2 })));
    }

    #[test]
    fn test_dispute_success() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(result.is_ok());
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(0.0));
        assert_eq!(balance.held, dec!(100.0));
        assert_eq!(balance.total, dec!(100.0));
    }

    #[test]
    fn test_dispute_already_disputed() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::AlreadyInDispute { tx_id: 1 })));
    }

    #[test]
    fn test_dispute_transaction_not_found() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let result = process_transaction(create_transaction("dispute", 1, 99, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NotInDispute { tx_id: 99 })));
    }

    #[test]
    fn test_dispute_client_mismatch() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("dispute", 2, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::ClientMismatch { tx_id: 1, expected: 1, found: 2 })));
    }

    #[test]
    fn test_resolve_success() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(result.is_ok());
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(100.0));
        assert_eq!(balance.held, dec!(0.0));
        assert_eq!(balance.total, dec!(100.0));
    }

    #[test]
    fn test_resolve_not_disputed() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NotInDispute { tx_id: 1 })));
    }

    #[test]
    fn test_resolve_already_resolved() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::AlreadyResolved { tx_id: 1 })));
    }

    #[test]
    fn test_resolve_after_chargeback() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("chargeback", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NotInDispute { tx_id: 1 })));
    }

    #[test]
    fn test_resolve_client_mismatch() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("resolve", 2, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::ClientMismatch { tx_id: 1, expected: 1, found: 2 })));
    }

    #[test]
    fn test_chargeback_success() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("chargeback", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(result.is_ok());
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(0.0));
        assert_eq!(balance.held, dec!(0.0));
        assert_eq!(balance.total, dec!(0.0));
        assert!(balance.locked);
    }

    #[test]
    fn test_chargeback_not_disputed() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("chargeback", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::NotInDispute { tx_id: 1 })));
    }

    #[test]
    fn test_chargeback_after_resolve() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("chargeback", 1, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::AlreadyResolved { tx_id: 1 })));
    }

    #[test]
    fn test_chargeback_client_mismatch() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        let result = process_transaction(create_transaction("chargeback", 2, 1, None), &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::ClientMismatch { tx_id: 1, expected: 1, found: 2 })));
    }

    #[test]
    fn test_invalid_transaction_type() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        let tx = create_transaction("invalid", 1, 1, Some(dec!(100.0)));
        let result = process_transaction(tx, &mut balances, &mut deposits, &mut disputes);

        assert!(matches!(result, Err(TransactionError::InvalidTransaction { tx_id: 1 })));
    }

    #[test]
    fn test_balance_format_rounding() {
        let balance = Balance {
            client: 1,
            available: dec!(10.123456),
            held: dec!(20.987654),
            total: dec!(31.111111),
            locked: false,
        };

        let formatted = balance.format();
        assert_eq!(formatted.available, dec!(10.1235));
        assert_eq!(formatted.held, dec!(20.9877));
        assert_eq!(formatted.total, dec!(31.1111));
    }

    #[test]
    fn test_complex_scenario() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        // Initial deposits
        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("deposit", 1, 2, Some(dec!(50.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        
        // Withdrawal
        process_transaction(create_transaction("withdrawal", 1, 3, Some(dec!(30.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        
        // Dispute first deposit
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(20.0));
        assert_eq!(balance.held, dec!(100.0));
        assert_eq!(balance.total, dec!(120.0));
        
        // Resolve dispute
        process_transaction(create_transaction("resolve", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();
        
        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(120.0));
        assert_eq!(balance.held, dec!(0.0));
        assert_eq!(balance.total, dec!(120.0));
    }

    #[test]
    fn test_dispute_partial_available_funds() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("withdrawal", 1, 2, Some(dec!(60.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();

        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(-60.0)); // Goes negative in your implementation
        assert_eq!(balance.held, dec!(100.0));
        assert_eq!(balance.total, dec!(40.0));
    }

    #[test]
    fn test_withdrawal_negative_balance() {
        let mut balances = BTreeMap::new();
        let mut deposits = BTreeMap::new();
        let mut disputes = BTreeMap::new();

        process_transaction(create_transaction("deposit", 1, 1, Some(dec!(100.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("withdrawal", 1, 2, Some(dec!(60.0))), &mut balances, &mut deposits, &mut disputes).unwrap();
        process_transaction(create_transaction("dispute", 1, 1, None), &mut balances, &mut deposits, &mut disputes).unwrap();

        let balance = balances.get(&1).unwrap();
        assert_eq!(balance.available, dec!(-60.0));
        assert_eq!(balance.held, dec!(100.0));
        assert_eq!(balance.total, dec!(40.0));
        
        let result = process_transaction(create_transaction("withdrawal", 1, 3, Some(dec!(60.0))), &mut balances, &mut deposits, &mut disputes);       
        assert!(matches!(result, Err(TransactionError::InsufficientBalance { tx_id: 3 })));

    }
}