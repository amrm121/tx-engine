use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::time::Instant;
use rand::Rng;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use rand::prelude::SliceRandom;

#[derive(Debug, Clone)]
struct Transaction {
    tx_type: String,
    client: u16,
    tx: u32,
    amount: Option<Decimal>,
}

#[derive(Debug, Clone)]
struct ClientState {
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
    deposit_txs: Vec<u32>,
    disputed_txs: HashSet<u32>,
}

impl ClientState {
    fn new() -> Self {
        ClientState {
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: false,
            deposit_txs: Vec::new(),
            disputed_txs: HashSet::new(),
        }
    }
}

struct TestGenerator {
    num_clients: u16,
    num_locked: u16,
    num_transactions: u32,
    next_tx_id: u32,
    clients: BTreeMap<u16, ClientState>,
    transactions: Vec<Transaction>,
    rng: rand::rngs::ThreadRng,
    used_tx_ids: HashSet<u32>,
}

impl TestGenerator {
    fn new(num_clients: u16, num_locked: u16, num_transactions: u32) -> Self {
        assert!(num_locked <= num_clients, "num_locked cannot exceed num_clients");
        
        TestGenerator {
            num_clients,
            num_locked,
            num_transactions,
            next_tx_id: 1,
            clients: BTreeMap::new(),
            transactions: Vec::new(),
            rng: rand::thread_rng(),
            used_tx_ids: HashSet::new(),
        }
    }
    
    fn get_unique_tx_id(&mut self) -> u32 {
        loop {
            let tx_id = self.rng.gen_range(1..=self.num_transactions);
            if !self.used_tx_ids.contains(&tx_id) {
                self.used_tx_ids.insert(tx_id);
                return tx_id;
            }
        }
    }

    fn generate(&mut self) {
        // Initialize clients
        for client_id in 1..=self.num_clients {
            self.clients.insert(client_id, ClientState::new());
        }

        // Calculate rough transaction distribution
        let transactions_per_client = self.num_transactions / (self.num_clients as u32);
        let deposits_per_client = (transactions_per_client as f32 * 0.6).max(3.0) as usize;
        let withdrawals_per_client = (transactions_per_client as f32 * 0.2).max(1.0) as usize;

        // Generate deposits for all clients
        for client_id in 1..=self.num_clients {
            for _ in 0..deposits_per_client {
                if self.transactions.len() >= self.num_transactions as usize {
                    break;
                }
                self.generate_deposit(client_id);
            }
        }

        // Generate some withdrawals
        for client_id in 1..=self.num_clients {
            for _ in 0..withdrawals_per_client {
                if self.transactions.len() >= self.num_transactions as usize {
                    break;
                }
                self.generate_withdrawal(client_id);
            }
        }

        // Generate disputes and chargebacks for locked clients
        let mut locked_clients: Vec<u16> = (1..=self.num_clients).collect();
        locked_clients.shuffle(&mut self.rng);
        
        for &client_id in locked_clients.iter().take(self.num_locked as usize) {
            if self.transactions.len() >= self.num_transactions as usize {
                break;
            }
            self.generate_dispute_with_chargeback(client_id);
        }

        // Generate some disputes with resolves for other clients
        let num_resolved_disputes = 3.min(self.num_clients - self.num_locked);
        for &client_id in locked_clients.iter()
            .skip(self.num_locked as usize)
            .take(num_resolved_disputes as usize) {
            if self.transactions.len() >= self.num_transactions as usize {
                break;
            }
            self.generate_dispute_with_resolve(client_id);
        }

        // Fill remaining transactions with random deposits
        while self.transactions.len() < self.num_transactions as usize {
            let client_id = self.rng.gen_range(1..=self.num_clients);
            self.generate_deposit(client_id);
        }
    }

    fn generate_deposit(&mut self, client_id: u16) {
        let amount = self.random_amount();
        let tx_id = self.get_unique_tx_id();

        self.transactions.push(Transaction {
            tx_type: "deposit".to_string(),
            client: client_id,
            tx: tx_id,
            amount: Some(amount),
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.available += amount;
        client.total += amount;
        client.deposit_txs.push(tx_id);
    }

    fn generate_withdrawal(&mut self, client_id: u16) {
        let client = self.clients.get(&client_id).unwrap();
        if client.available <= Decimal::ZERO {
            return;
        }

        // Withdraw a portion of available funds
        let max_withdrawal = client.available;
        let amount = self.random_amount().min(max_withdrawal);

        let tx_id = self.get_unique_tx_id();

        self.transactions.push(Transaction {
            tx_type: "withdrawal".to_string(),
            client: client_id,
            tx: tx_id,
            amount: Some(amount),
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.available -= amount;
        client.total -= amount;
    }

    fn generate_dispute_with_chargeback(&mut self, client_id: u16) {
        let client = self.clients.get(&client_id).unwrap();
        if client.deposit_txs.is_empty() {
            return;
        }

        // Pick a random deposit to dispute
        let deposit_idx = self.rng.gen_range(0..client.deposit_txs.len());
        let disputed_tx_id = client.deposit_txs[deposit_idx];

        // Find the disputed amount
        let disputed_amount = self.transactions.iter()
            .find(|t| t.tx == disputed_tx_id)
            .and_then(|t| t.amount)
            .unwrap();

        // Generate dispute
        self.transactions.push(Transaction {
            tx_type: "dispute".to_string(),
            client: client_id,
            tx: disputed_tx_id,
            amount: None,
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.available -= disputed_amount;
        client.held += disputed_amount;
        client.disputed_txs.insert(disputed_tx_id);

        // Generate chargeback
        self.transactions.push(Transaction {
            tx_type: "chargeback".to_string(),
            client: client_id,
            tx: disputed_tx_id,
            amount: None,
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.held -= disputed_amount;
        client.total -= disputed_amount;
        client.locked = true;
    }

    fn generate_dispute_with_resolve(&mut self, client_id: u16) {
        let client = self.clients.get(&client_id).unwrap();
        if client.deposit_txs.is_empty() {
            return;
        }

        // Pick a random deposit to dispute
        let deposit_idx = self.rng.gen_range(0..client.deposit_txs.len());
        let disputed_tx_id = client.deposit_txs[deposit_idx];

        // Find the disputed amount
        let disputed_amount = self.transactions.iter()
            .find(|t| t.tx == disputed_tx_id)
            .and_then(|t| t.amount)
            .unwrap();

        // Generate dispute
        self.transactions.push(Transaction {
            tx_type: "dispute".to_string(),
            client: client_id,
            tx: disputed_tx_id,
            amount: None,
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.available -= disputed_amount;
        client.held += disputed_amount;
        client.disputed_txs.insert(disputed_tx_id);

        // Generate resolve
        self.transactions.push(Transaction {
            tx_type: "resolve".to_string(),
            client: client_id,
            tx: disputed_tx_id,
            amount: None,
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.held -= disputed_amount;
        client.available += disputed_amount;
        client.disputed_txs.remove(&disputed_tx_id);
    }

    fn random_amount(&mut self) -> Decimal {
        // Generate amount with max 4 decimal places
        let value = self.rng.gen_range(1000..1000000) as f64 / 10000.0;
        Decimal::from_f64_retain(value).unwrap().round_dp(4)
    }

    fn write_input(&self, filename: &str) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(filename)?;
        writeln!(file, "type,client,tx,amount")?;

        for tx in &self.transactions {
            if let Some(amount) = tx.amount {
                writeln!(file, "{},{},{},{}", tx.tx_type, tx.client, tx.tx, amount)?;
            } else {
                writeln!(file, "{},{},{},", tx.tx_type, tx.client, tx.tx)?;
            }
        }

        Ok(())
    }

    fn write_expected_output(&self, filename: &str) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(filename)?;
        writeln!(file, "client,available,held,total,locked")?;

        for (client_id, state) in &self.clients {
            writeln!(
                file,
                "{},{},{},{},{}",
                client_id,
                state.available.round_dp(4),
                state.held.round_dp(4),
                state.total.round_dp(4),
                state.locked
            )?;
        }

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 4 {
        eprintln!("Usage: {} <num_clients> <num_locked_clients> <num_transactions>", args[0]);
        eprintln!("Example: {} 10 2 100", args[0]);
        std::process::exit(1);
    }

    let num_clients: u16 = args[1].parse()
        .map_err(|_| "Invalid number of clients")?;
    let num_locked: u16 = args[2].parse()
        .map_err(|_| "Invalid number of locked clients")?;
    let num_transactions: u32 = args[3].parse()
        .map_err(|_| "Invalid number of transactions")?;

    if num_locked > num_clients {
        eprintln!("Error: num_locked_clients cannot exceed num_clients");
        std::process::exit(1);
    }

    println!("Generating test data:");
    println!("  - {} clients ({} locked)", num_clients, num_locked);
    println!("  - {} transactions", num_transactions);

    let mut generator = TestGenerator::new(num_clients, num_locked, num_transactions);
    generator.generate();

    generator.write_input("transactions.csv")?;
    generator.write_expected_output("expected_output.csv")?;

    println!("\nGenerated {} transactions", generator.transactions.len());
    println!("Output files:");
    println!("  - transactions.csv (input)");
    println!("  - expected_output.csv (expected output)");
    let duration = start.elapsed();
    eprintln!("Time elapsed: {:.2?}", duration);
    Ok(())
}