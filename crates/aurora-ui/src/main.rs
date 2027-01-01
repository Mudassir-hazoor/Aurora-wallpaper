#![windows_subsystem = "windows"]
#![allow(clippy::unwrap_used, clippy::expect_used)]

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AuroraApp::new()?;
    app.run()?;
    Ok(())
}
