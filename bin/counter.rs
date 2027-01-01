use rat_cli::counter::App;

fn main() -> color_eyre::eyre::Result<()> {
    let _ = color_eyre::install()?;
    let _ = ratatui::run(|terminal| App::new().run(terminal))?;
    Ok(())
}
