#![windows_subsystem = "windows"]

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AuroraApp::new()?;
    app.run()?;
    Ok(())
}
