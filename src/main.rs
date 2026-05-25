use serde::{Deserialize, Serialize};
use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Instant;

#[derive(Serialize)]
struct TaskRequest {
    prompt: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct TaskResponse {
    result: String,
    status: String,
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım: cargo run --release -- \"Görev metni\"");
        std::process::exit(1);
    }

    let input_prompt = args[1..].join(" ");
    let start_time = Instant::now(); // KRONOMETRE BAŞLADI

    match TcpStream::connect("127.0.0.1:8080") {
        Ok(mut stream) => {
            let request = TaskRequest { prompt: input_prompt };
            let request_json = serde_json::to_string(&request).unwrap();
            stream.write_all(request_json.as_bytes())?;

            let mut buffer = [0; 2048];
            let size = stream.read(&mut buffer)?;
            
            if size > 0 {
                let elapsed = start_time.elapsed(); // KRONOMETRE DURDU
                let response_str = String::from_utf8_lossy(&buffer[..size]);
                if let Ok(response) = serde_json::from_str::<TaskResponse>(&response_str) {
                    println!("\n🎉 GÖREV TAMAMLANDI!");
                    println!("⏱️  Sistem Yanıt Süresi: {:.2?}", elapsed);
                    println!("🤖 Ajanın Yanıtı: {}", response.result);
                }
            }
        }
        Err(e) => println!("Çekirdeğe bağlanılamadı! Hata: {}", e),
    }
    Ok(())
}