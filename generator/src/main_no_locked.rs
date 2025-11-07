use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::Write;
use rand::Rng;
use rand::seq::SliceRandom;
use rust_decimal::Decimal;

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
}

impl ClientState {
    fn new() -> Self {
        ClientState {
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: false,
        }
    }
}

struct TestGenerator {
    num_clients: u16,
    num_transactions: u32,
    clients: BTreeMap<u16, ClientState>,
    transactions: Vec<Transaction>,
    rng: rand::rngs::ThreadRng,
}

impl TestGenerator {
    fn new(num_clients: u16, num_transactions: u32) -> Self {
        TestGenerator {
            num_clients,
            num_transactions,
            clients: BTreeMap::new(),
            transactions: Vec::new(),
            rng: rand::thread_rng(),
        }
    }

    fn generate(&mut self) {
        // Initialize clients
        for client_id in 1..=self.num_clients {
            self.clients.insert(client_id, ClientState::new());
        }

        // Generate transactions evenly distributed across clients
        let mut tx_id = 1u32;
        
        for _ in 0..self.num_transactions {
            let client_id = self.rng.gen_range(1..=self.num_clients);
            
            // Randomly choose between deposit (70%) and withdrawal (30%)
            if self.rng.gen_bool(0.7) {
                self.generate_deposit(client_id, tx_id);
            } else {
                self.generate_withdrawal(client_id, tx_id);
            }
            
            tx_id += 1;
        }

        // Shuffle transactions to mix clients while maintaining valid order
        // We don't shuffle because we want chronological correctness
        // The randomness comes from random client selection above
    }

    fn generate_deposit(&mut self, client_id: u16, tx_id: u32) {
        let amount = self.random_amount();

        self.transactions.push(Transaction {
            tx_type: "deposit".to_string(),
            client: client_id,
            tx: tx_id,
            amount: Some(amount),
        });

        let client = self.clients.get_mut(&client_id).unwrap();
        client.available += amount;
        client.total += amount;
    }

    fn generate_withdrawal(&mut self, client_id: u16, tx_id: u32) {
        let client = self.clients.get(&client_id).unwrap();
        
        // Only withdraw if client has available funds
        if client.available <= Decimal::ZERO {
            // Generate a deposit instead
            self.generate_deposit(client_id, tx_id);
            return;
        }

        // Withdraw up to 80% of available funds
        let max_withdrawal = client.available * Decimal::new(8, 1); // 0.8
        let amount = self.random_amount().min(max_withdrawal);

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

    fn random_amount(&mut self) -> Decimal {
        // Generate amount with max 4 decimal places (0.1000 to 100.0000)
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
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 3 {
        eprintln!("Usage: {} <num_transactions> <num_clients>", args[0]);
        eprintln!("Example: {} 100 10", args[0]);
        std::process::exit(1);
    }

    let num_transactions: u32 = args[1].parse()
        .map_err(|_| "Invalid number of transactions")?;
    let num_clients: u16 = args[2].parse()
        .map_err(|_| "Invalid number of clients")?;

    println!("Generating test data:");
    println!("  - {} transactions", num_transactions);
    println!("  - {} clients", num_clients);

    let mut generator = TestGenerator::new(num_clients, num_transactions);
    generator.generate();

    generator.write_input("transactions.csv")?;
    generator.write_expected_output("expected_output.csv")?;

    println!("\nGenerated {} transactions", generator.transactions.len());
    println!("Output files:");
    println!("  - transactions.csv (input)");
    println!("  - expected_output.csv (expected output)");

    Ok(())
}