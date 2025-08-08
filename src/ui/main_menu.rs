use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

pub struct MainMenu {
    pub focus: usize,
    pub lines: Vec<String>,
}

impl MainMenu {
    pub fn new() -> Self {
        let mut lines = vec![
            "Books: (p) Pull  (u) Push  (r) Raw edit  (f) Form edit".into(),
            "Games: (P) Pull  (U) Push  (R) Raw edit  (F) Form edit".into(),
            "Reviews: (l) Pull  (o) Push  (t) Raw edit  (g) Form edit".into(),
            "Projects: (y) Pull  (h) Push  (j) Raw edit  (k) Form edit".into(),
            "q: Quit".into(),
        ];

        Self { focus: 0, lines }
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let size = f.size();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints(
                [
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Length(6),
                    Constraint::Min(1),
                ]
                .as_ref(),
            )
            .split(size);

        let title = Paragraph::new("site-data-tui — main menu")
            .block(Block::default().borders(Borders::ALL).title("Main"));
        f.render_widget(title, chunks[0]);

        let help_text = self.lines.join("\n");
        let help = Paragraph::new(help_text)
            .block(Block::default().borders(Borders::ALL).title("Actions"))
            .style(Style::default().add_modifier(Modifier::BOLD));
        f.render_widget(help, chunks[1]);

        let footer = Paragraph::new(
            "Tip: Use the listed key for each action. Form editors support Add/Edit/Delete and save locally.",
        );
        f.render_widget(footer, chunks[2]);
    }

    /// returns Some(command) when an action key is pressed:
    /// "pull:books" / "push:books" / "raw:books" / "form:books" / "exit"
    pub fn handle_key(&mut self, key: KeyEvent) -> Option<String> {
        use crossterm::event::KeyCode;
        match key.code {
            KeyCode::Char('q') => Some("exit".into()),

            // BOOKS
            KeyCode::Char('p') => Some("pull:books.json".into()),
            KeyCode::Char('u') => Some("push:books.json".into()),
            KeyCode::Char('r') => Some("raw:books.json".into()),
            KeyCode::Char('f') => Some("form:books".into()),

            // GAMES
            KeyCode::Char('P') => Some("pull:games.json".into()),
            KeyCode::Char('U') => Some("push:games.json".into()),
            KeyCode::Char('R') => Some("raw:games.json".into()),
            KeyCode::Char('F') => Some("form:games".into()),

            // REVIEWS
            KeyCode::Char('l') => Some("pull:reviews.json".into()),
            KeyCode::Char('o') => Some("push:reviews.json".into()),
            KeyCode::Char('t') => Some("raw:reviews.json".into()),
            KeyCode::Char('g') => Some("form:reviews".into()),

            // PROJECTS
            KeyCode::Char('y') => Some("pull:projects.json".into()),
            KeyCode::Char('h') => Some("push:projects.json".into()),
            KeyCode::Char('j') => Some("raw:projects.json".into()),
            KeyCode::Char('k') => Some("form:projects".into()),

            _ => None,
        }
    }
}
