#[tokio::main]
async fn main() -> std::io::Result<()> {
    // The plugins are loaded by the binary of plugins.example
    arcadia_api::server::run(|_| {}).await
}
