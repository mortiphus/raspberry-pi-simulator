//! Runs the Raspberry Pi GPIO simulator server.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    raspberry_pi_simulator::server::run().await
}
