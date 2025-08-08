mod app;
mod github;
mod json_store;
mod models;
mod ui;

use anyhow::Result;
use crossterm::{event, execute, terminal};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::stdout;

#[tokio::main]
async fn main() -> Result<()> {
    terminal::enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, terminal::EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = app::App::new().await?;

    loop {
        terminal.draw(|f| app.draw(f))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            match event::read()? {
                event::Event::Key(key) => {
                    if let Some(should_exit) = app.handle_key(key).await?
                        && should_exit
                    {
                        break;
                    }
                }
                event::Event::Resize(_, _) => {
                }
                _ => {}
            }
        }
    }

    terminal::disable_raw_mode()?;
    let mut stdout = terminal.backend_mut();
    execute!(stdout, terminal::LeaveAlternateScreen)?;
    Ok(())
}
