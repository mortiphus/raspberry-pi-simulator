//! Runs the Raspberry Pi GPIO simulator in the terminal.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    raspberry_pi_simulator::terminal::run().await
}
