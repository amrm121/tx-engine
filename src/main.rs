#![allow(dead_code)]
use std::{
    collections::BTreeMap, error::Error, fs::File, time::Instant, 
    path::Path, io::Write,
    io, process, env
};
use engine::processor::process_transaction;
use engine::types::*;

pub mod engine;

fn read() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();    
    let file = File::open(&args[1])?;

    let mut rdr = csv::Reader::from_reader(file);
    let headers = rdr.headers()?.iter()
        .map(|h| h.trim().to_owned())
        .collect::<Vec<String>>();
    rdr.set_headers(csv::StringRecord::from(headers));

    let mut balances: BTreeMap<u16, Balance> = BTreeMap::new();
    let mut deposit_transactions: BTreeMap<u32, Transaction> = BTreeMap::new();
    let mut disputed_transactions: BTreeMap<u32, DisputeStatus> = BTreeMap::new();
    let mut errors: Vec<TransactionError> = Vec::new();

    for result in rdr.deserialize() {
        let transaction: Transaction = result?;
        //should I stop execution or just log errors aftewards?
        if let Err(err) = process_transaction(transaction, &mut balances, &mut deposit_transactions, &mut disputed_transactions) {
            errors.push(err);
        }
    }

    process_output(&mut balances)?;
    if !errors.is_empty() {
        let path = Path::new(&args[1]);
        let stem = path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let file_name = format!("{}_error.log", stem);

        process_errors(&errors, &file_name)?;
    }
    Ok(())
}

fn process_errors(errors: &[TransactionError], file_name: &str) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(file_name)?;
    
    for (idx, error) in errors.iter().enumerate() {
        writeln!(file, "{}. {}", idx + 1, error)?;
    }
    Ok(())
}

fn process_output(balances: &mut BTreeMap<u16, Balance>) -> Result<(), Box<dyn Error>> {
    let mut wtr = csv::Writer::from_writer(io::stdout());
    
    for balance in balances.values() {
        wtr.serialize(balance.format())?;
    }
    
    wtr.flush()?;
    Ok(())
}

fn main() {
    let start = Instant::now();

    if let Err(err) = read() {
        println!("error: {}", err);
        process::exit(1);
    }

    let duration = start.elapsed();
    eprintln!("Time elapsed: {:.2?}", duration);
}