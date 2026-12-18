fn main() {
    if let Err(message) = seoul_metal::cli::run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
