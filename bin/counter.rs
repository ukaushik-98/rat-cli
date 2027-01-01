use rat_cli::counter::App;

fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| App::new().run(terminal))?;
    Ok(())
}
