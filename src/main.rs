use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    signature::{Keypair, Signer, read_keypair_file, Signature},
    system_instruction,
    transaction::Transaction,
    pubkey::Pubkey,
};
use std::str::FromStr;




fn main(){


    let client = RpcClient::new_with_commitment(
        "https://api.devnet.solana.com".to_string(),
        CommitmentConfig::confirmed(),
    );


    // Load your funded keypair (adjust path as needed)
    let payer = read_keypair_file("../../../.config/solana/id.json")
        .expect("Failed to read keypair");



    // Define reciepient pubkey(change to your own desired)
    let recipient = Pubkey::from_str("6o94teutn1y444bE3j6X8P6FvvKZrvQRPxSVSwfN6kwG").unwrap();


    // Create a transfer instruction
    let instruction = system_instruction::transfer(
        &payer.pubkey(),
        &recipient,
        1_000_000 // 1 sol is 1_000_000_000
    );



    // Build and Send transaction
    let recent_blockhash = client.get_latest_blockhash().unwrap();
    let tx = Transaction::new_signed_with_payer(
        &[instruction],
        Some(&payer.pubkey()),
        &[&payer],
        recent_blockhash);

    // Signature for transaction
    let signature = client.send_and_confirm_transaction(&tx)
        .expect("Failed to send transaction");

    println!("Transaction sent! Signature: https://explorer.solana.com/tx/{}?cluster=devnet", signature);
}