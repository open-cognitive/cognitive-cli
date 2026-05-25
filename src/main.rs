use serde::{Deserialize, Serialize};
use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;

#[derive(Serialize)]
struct TaskRequest {
    prompt: String, // Artık u8 sayı değil, metin (Prompt) gönderiyoruz
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct TaskResponse {
    result: String, // Yanıt da metin olacak
    status: String,
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım: cargo run -- \"Görev metni\"");
        println!("Örnek: cargo run -- \"Hava durumunu getir\"");
        std::process::exit(1);
    }

    // Kullanıcının girdiği kelimeleri birleştir
    let input_prompt = args[1..].join(" ");

    println!("🚀 Open-Cognitive CLI Başlatılıyor...");
    println!("Görev iletiliyor: \"{}\"", input_prompt);

    match TcpStream::connect("127.0.0.1:8080") {
        Ok(mut stream) => {
            let request = TaskRequest { prompt: input_prompt };
            let request_json = serde_json::to_string(&request).unwrap();
            stream.write_all(request_json.as_bytes())?;

            let mut buffer = [0; 1024];
            let size = stream.read(&mut buffer)?;
            
            if size > 0 {
                let response_str = String::from_utf8_lossy(&buffer[..size]);
                if let Ok(response) = serde_json::from_str::<TaskResponse>(&response_str) {
                    println!("\n🎉 GÖREV TAMAMLANDI!");
                    println!("Ajanın Yanıtı: {}", response.result);
                } else {
                    println!("Yanıt ayrıştırılamadı: {}", response_str);
                }
            }
        }
        Err(e) => println!("Çekirdeğe bağlanılamadı! Hata: {}", e),
    }

    Ok(())
}