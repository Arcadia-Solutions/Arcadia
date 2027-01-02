#[tokio::main]
async fn main() -> std::io::Result<()> {
    arcadia_api::server::run(|loader| {
        // One line per plugin, in the order their hooks run. The name is the one of their section
        // in `plugins` in config.yml.
        // loader.load::<my_plugin::Plugin>("my-plugin");
    })
    .await
}
