#[tokio::main]
async fn main() -> std::io::Result<()> {
    raspberry_pi_simulator::server::run().await
}
