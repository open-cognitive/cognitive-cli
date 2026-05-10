use serde::{Deserialize, Serialize};
use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;

#[derive(Serialize)]
struct TaskRequest {
    task_input: u8,
}

#[derive(Deserialize, Debug)]
struct TaskResponse {
    result: u8,
    status: String,
}

fn main() -> std::io::Result<()> {
    // 1. Kullanıcıdan argümanı al
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım: cargo run -- <görev_sayisi>");
        println!("Örnek: cargo run -- 9");
        std::process::exit(1);
    }

    let input_val: u8 = args[1].parse().expect("Lütfen 0-255 arası bir sayı girin!");

    println!("🚀 Open-Cognitive CLI Başlatılıyor...");
    println!("Çekirdeğe (Daemon) bağlanılıyor (127.0.0.1:8080)...");

    // 2. Çekirdeğe TCP üzerinden bağlan
    match TcpStream::connect("127.0.0.1:8080") {
        Ok(mut stream) => {
            println!("Bağlantı başarılı. Görev iletiliyor: {}", input_val);

            // 3. Veriyi JSON'a çevir ve gönder
            let request = TaskRequest { task_input: input_val };
            let request_json = serde_json::to_string(&request).unwrap();
            stream.write_all(request_json.as_bytes())?;

            // 4. Çekirdekten (Kernel) gelecek yanıtı bekle
            let mut buffer = [0; 512];
            let size = stream.read(&mut buffer)?;
            
            if size > 0 {
                let response_str = String::from_utf8_lossy(&buffer[..size]);
                if let Ok(response) = serde_json::from_str::<TaskResponse>(&response_str) {
                    println!("\n🎉 MUHTEŞEM! Görev Tamamlandı!");
                    println!("Durum: {}", response.status);
                    println!("Nihai Sonuç: {}", response.result);
                } else {
                    println!("Yanıt ayrıştırılamadı: {}", response_str);
                }
            }
        }
        Err(e) => {
            println!("Çekirdeğe bağlanılamadı! Logic Gate Core'un çalıştığından emin olun.");
            println!("Hata: {}", e);
        }
    }

    Ok(())
}