mod config;
mod func;

use std::io;

fn main() {    
    enum Request {
        Query,
        File,
        CaseSensitivity,
    }

    fn request_message(request: Request) -> String {
        match request {
            Request::Query => "Iltimos qidirish uchun so'z/ibora kiriting: ".to_string(),
            Request::File => "Fayl joylashuvini taqdim eting:".to_string(),
            Request::CaseSensitivity => "Qidiruvda katta-kichik harflar farqlanishini xohlaysizmi? (yes/no)".to_string(),
        }
    }

    let file: String = input(request_message(Request::File));
    let query: String = input(request_message(Request::Query));
    let case_sensitive: String = input(request_message(Request::CaseSensitivity));

     println!("search: {}, query: {}, case sensitivity: {}", file, query, case_sensitive);

    fn input(request: String) -> String {
        println!("{}", request);
        let mut response: String = String::new();

        io::stdin()
            .read_line(&mut response)
            .expect("failed to read line");
        let response: &str = response.trim();

        if request.contains("Fayl") && response.is_empty() {
            return "poem.txt".to_string();
        }

        return response.to_string();
    }

    let config: config::Config = config::Config::new(query, file, case_sensitive).expect("Failed to parse config");

    if let Err(e) = func::run(config) {
        println!("Application error: {}", e);
        std::process::exit(1);
    }
}
