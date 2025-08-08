use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

pub struct RawEditor {
    pub asset: String,
    pub content: String,
    cursor: usize,
    scroll: usize,
}

impl RawEditor {
    pub fn new(asset: String, content: String) -> Self {
        Self {
            asset,
            content: content.clone(),
            cursor: content.len(),
            scroll: 0,
        }
    }

    pub fn draw(&self, f: &mut Frame) {
        let size = f.size();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([Constraint::Min(3), Constraint::Length(1)].as_ref())
            .split(size);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!("Raw Editor — {}", self.asset));
        let para = Paragraph::new(self.content.as_str())
            .block(block)
            .wrap(Wrap { trim: false });
        f.render_widget(para, chunks[0]);

        let footer = Paragraph::new("Ctrl-S: Save    Esc: Cancel/Back");
        f.render_widget(footer, chunks[1]);
    }

    /// returns Some("save") or Some("cancel") or None
    pub async fn handle_key(&mut self, key: KeyEvent) -> Option<String> {
        match key {
            KeyEvent {
                code: KeyCode::Char('s'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE
            } => {
                return Some("save".into());
            }
            KeyEvent {
                code: KeyCode::Esc, ..
            } => {
                return Some("cancel".into());
            }
            KeyEvent {
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::NONE,
                kind: KeyEventKind::Press,
                state: KeyEventState::NONE
            } => {
                self.content.insert(self.cursor, c);
                self.cursor += 1;
            }
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } => {
                self.content.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyEvent {
                code: KeyCode::Backspace,
                ..
            } => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.content.remove(self.cursor);
                }
            }
            KeyEvent {
                code: KeyCode::Left,
                ..
            } => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
            }
            KeyEvent {
                code: KeyCode::Right,
                ..
            } => {
                if self.cursor < self.content.len() {
                    self.cursor += 1;
                }
            }
            KeyEvent {
                code: KeyCode::Home,
                ..
            } => {
                self.cursor = 0;
            }
            KeyEvent {
                code: KeyCode::End, ..
            } => {
                self.cursor = self.content.len();
            }
            _ => {}
        }
        None
    }
}
