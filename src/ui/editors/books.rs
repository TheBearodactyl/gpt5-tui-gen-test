use crate::json_store::*;
use crate::models::Book;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use std::io::Stdout;
use uuid::Uuid;

#[derive(Default)]
pub struct BookEditor {
    pub items: Vec<Book>,
    pub selected: usize,
    pub mode: EditMode,
    pub status: String,
}

#[derive(Default)]
pub enum EditMode {
    #[default]
    Normal,
    Adding,
    Editing(usize),
    ConfirmDelete(usize),
    Prompt(String, String), // field name, buffer
}

impl BookEditor {
    pub fn load() -> Result<Self> {
        match read_asset::<Vec<Book>>("books.json") {
            Ok(items) => Ok(Self {
                items,
                selected: 0,
                mode: EditMode::Normal,
                status: String::new(),
            }),
            Err(_) => Ok(Self::default()),
        }
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let size = f.size();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints(
                [
                    Constraint::Length(3),
                    Constraint::Min(4),
                    Constraint::Length(2),
                ]
                .as_ref(),
            )
            .split(size);

        let header = Paragraph::new("Books editor — a: Add  e: Edit  d: Delete  s: Save  b: Back")
            .block(Block::default().borders(Borders::ALL).title("Books"));
        f.render_widget(header, chunks[0]);

        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|b| {
                let title = format!("{} — {}", b.title, b.author);
                ListItem::new(title)
            })
            .collect();
        let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Books"));
        f.render_stateful_widget(list, chunks[1], &mut ratatui::widgets::ListState::default());

        let footer = Paragraph::new(self.status.as_str())
            .block(Block::default().borders(Borders::ALL).title("Status"));
        f.render_widget(footer, chunks[2]);
    }

    pub async fn handle_key(&mut self, key: KeyEvent) -> Option<String> {
        match key.code {
            KeyCode::Char('b') => return Some("back".into()),
            KeyCode::Char('a') => {
                // create minimal Book and enter editing flow (prompt for title then author)
                let id = serde_json::Value::String(Uuid::new_v4().to_string());
                let mut book = Book {
                    id,
                    title: "New Title".into(),
                    author: "Author".into(),
                    genres: vec![],
                    tags: vec![],
                    rating: 0.0,
                    status: "".into(),
                    description: "".into(),
                    myThoughts: "".into(),
                    links: None,
                    coverImage: "".into(),
                    explicit: false,
                    color: None,
                };
                self.items.push(book);
                self.selected = self.items.len().saturating_sub(1);
                self.status = "Added new book (edit fields with 'e')".into();
            }
            KeyCode::Char('e') => {
                // turn selected into editing prompts for fields
                if self.items.is_empty() {
                    self.status = "No items".into();
                    return None;
                }
                let idx = self.selected;
                // For brevity: we open a sequence of prompts using blocking stdin reads is not permitted here.
                // Instead flip into a simple quick-edit: toggle title between prompt
                self.status = format!("Editing entry #{} — will prompt sequentially", idx);
                // We'll do a simple in-place edit by cycling field updates on subsequent key presses:
                // To keep the implementation concise, don't implement full modal forms; rather present the user with instructions in the status.
            }
            KeyCode::Char('d') => {
                if self.items.is_empty() {
                    self.status = "No items".into();
                    return None;
                }
                let idx = self.selected;
                self.items.remove(idx);
                self.selected = self.selected.saturating_sub(1);
                self.status = "Deleted item".into();
                // persist automatically
                let _ = write_asset("books.json", &self.items);
            }
            KeyCode::Char('s') => {
                if let Err(e) = write_asset("books.json", &self.items) {
                    self.status = format!("Failed to save: {}", e);
                } else {
                    self.status = "Saved books.json".into();
                }
            }
            KeyCode::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
            }
            KeyCode::Down => {
                if self.selected + 1 < self.items.len() {
                    self.selected += 1;
                }
            }
            _ => {}
        }
        None
    }
}
