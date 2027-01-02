#[tokio::main]
async fn main() -> std::io::Result<()> {
    // The plugins are loaded by the binary of the plugins directory, see PLUGINS.md
    arcadia_api::server::run(|_| {}).await
}
