// rowscan prototype entry point (the CSV query engine).
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "--version" {
        println!("{} 0.1.0-proto", env!("CARGO_PKG_NAME"));
    } else {
        println!("{}: prototype ready", env!("CARGO_PKG_NAME"));
    }
}
