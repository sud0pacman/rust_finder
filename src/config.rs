pub struct Config {
    pub query: String,
    pub file_name: String,
    pub case_sensitive: String
}

impl Config {
    pub fn new(query: String, file_name: String, case_sensitive: String) -> Result<Config, &'static str> {
        if query.is_empty() {
            return Err("so'rov bo'sh bo'lishi mumkin emas");
        }

        if file_name.is_empty() {
            return  Err("Fayl nomi bo'sh bo'lishi mumkin emas");
        }

        return Ok(Config { query, file_name, case_sensitive });
    }
}
