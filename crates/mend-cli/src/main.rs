#![forbid(unsafe_code)]
fn main() {
    let input = std::env::args()
        .nth(1)
        .map(|p| std::fs::read_to_string(p).expect("read case JSON"))
        .unwrap_or_else(mend_app::demo_case);
    match mend_app::compile(&input) {
        Ok(result) => println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("serialize result")
        ),
        Err(error) => {
            eprintln!("mendline: {error}");
            std::process::exit(2)
        }
    }
}
