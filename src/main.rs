use dotenv::dotenv;
use reqwest::Client;
use serde_json::json;
use std::env;
use std::io::{self, Write};

mod message;
use message::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let api_key = env::var("GEMINI_API_KEY")?;

    let client = Client::new();
    
    // 🔥 INI YANG BARU: Vec untuk simpan semua percakapan
    let mut conversation_history: Vec<Message> = Vec::new();

    println!("Gemini Chat dengan Memory (ketik 'exit' untuk keluar)\n");

    loop {
        print!("You: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input == "exit" {
            println!("Goodbye!");
            break;
        }

        if input.is_empty() {
            continue;
        }

        // 🔥 Tambahkan pesan user ke history
        conversation_history.push(Message::user(input.to_string()));

        // 🔥 Kirim SEMUA history ke API
        let response = client
            .post(format!(
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
                api_key
            ))
            .json(&json!({
                "contents": conversation_history  // Kirim semua percakapan
            }))
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await?;
            println!("❌ Error ({}): {}\n", status, error_text);
            
            // Kalau error, hapus pesan terakhir supaya history tetap valid
            conversation_history.pop();
            continue;
        }

        let body: serde_json::Value = response.json().await?;

        let reply = body
            .get("candidates")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.get(0))
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str());

        match reply {
            Some(text) => {
                println!("Gemini: {}\n", text);
                
                // 🔥 Tambahkan jawaban AI ke history
                conversation_history.push(Message::model(text.to_string()));
            }
            None => {
                println!("⚠️  No response");
                conversation_history.pop(); // Hapus pesan user terakhir
                println!();
            }
        }
    }

    Ok(())
}