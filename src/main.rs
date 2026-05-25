use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Instant;

#[derive(Serialize)]
struct TaskRequest { prompt: String }

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct TaskResponse { result: String, status: String }

fn main() {
    // Terminal ekranını tamamen temizle (ANSI Clear Screen)
    print!("\x1B[2J\x1B[1;1H");
    
    println!("============================================================");
    println!("🌐 OPEN-COGNITIVE OS v0.2.0 (User Space)");
    println!("   Hoş geldiniz. Bilişsel Çekirdek arka planda dinliyor.");
    println!("   Sistemi kapatmak için 'exit' veya 'quit' yazın.");
    println!("============================================================\n");

    loop {
        print!("cog-os> ");
        io::stdout().flush().unwrap();

        let mut input_prompt = String::new();
        io::stdin().read_line(&mut input_prompt).unwrap();
        let input_prompt = input_prompt.trim();

        if input_prompt == "exit" || input_prompt == "quit" {
            println!("👋 Oturum kapatılıyor...");
            break;
        }

        if input_prompt.is_empty() { continue; }

        let start_time = Instant::now();

        match TcpStream::connect("127.0.0.1:8080") {
            Ok(mut stream) => {
                let request = TaskRequest { prompt: input_prompt.to_string() };
                let request_json = serde_json::to_string(&request).unwrap();
                stream.write_all(request_json.as_bytes()).unwrap();

                let mut buffer = [0; 4096];
                if let Ok(size) = stream.read(&mut buffer) {
                    if size > 0 {
                        let elapsed = start_time.elapsed();
                        let response_str = String::from_utf8_lossy(&buffer[..size]);
                        if let Ok(response) = serde_json::from_str::<TaskResponse>(&response_str) {
                            println!("\n🤖 Yanıt: {}\n⏱️  Süre: {:.2?}\n", response.result, elapsed);
                        }
                    }
                }
            }
            Err(_) => println!("❌ Çekirdeğe bağlanılamadı! Sistem arka planda çökmüş olabilir.\n"),
        }
    }
}