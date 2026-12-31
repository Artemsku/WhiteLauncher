use anyhow::Result;
fn main() -> Result<()> {
    match white_update::latest()? {
        Some(update) => println!("Update available {}", update.version),
        None => println!("No newer stable release"),
    }
    Ok(())
}
