/// `sqlx::migrate!` embeds the migrations at compile time but only tracks the files it already
/// knows on stable, so a new migration would otherwise be left out of the binary.
fn main() {
    println!("cargo::rerun-if-changed=migrations");
}
