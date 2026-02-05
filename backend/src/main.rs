use backend::run;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    if let Err(e) = run().await {
        eprintln!("Fatal error: {e}");
        std::process::exit(1);
    }
    Ok(())
}
