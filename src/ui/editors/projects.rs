use crate::json_store::{read_asset, write_asset};
use crate::models::Project;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use std::io::Stdout;

#[derive(Default)]
pub struct ProjectEditor {
    pub items: Vec<Project>,
    pub selected: usize,
    pub status: String,
}

impl ProjectEditor {
    pub fn load() -> Result<Self> {
        match read_asset::<Vec<Project>>("projects.json") {
            Ok(items) => Ok(Self {
                items,
                selected: 0,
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

        let header = Paragraph::new("Projects editor — a: Add  d: Delete  s: Save  b: Back")
            .block(Block::default().borders(Borders::ALL).title("Projects"));
        f.render_widget(header, chunks[0]);

        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|p| {
                let title = format!("{} — {}", p.name, p.source);
                ListItem::new(title)
            })
            .collect();
        let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Projects"));
        f.render_stateful_widget(list, chunks[1], &mut ratatui::widgets::ListState::default());

        let footer = Paragraph::new(self.status.as_str())
            .block(Block::default().borders(Borders::ALL).title("Status"));
        f.render_widget(footer, chunks[2]);
    }

    pub async fn handle_key(&mut self, key: KeyEvent) -> Option<String> {
        match key.code {
            KeyCode::Char('b') => return Some("back".into()),
            KeyCode::Char('a') => {
                let p = Project {
                    name: "New Project".into(),
                    description: "".into(),
                    tags: None,
                    source: "".into(),
                    coverImage: None,
                    installCommand: None,
                };
                self.items.push(p);
                self.selected = self.items.len().saturating_sub(1);
                self.status = "Added project".into();
            }
            KeyCode::Char('d') => {
                if self.items.is_empty() {
                    self.status = "No items".into();
                    return None;
                }
                let idx = self.selected;
                self.items.remove(idx);
                self.selected = self.selected.saturating_sub(1);
                self.status = "Deleted project".into();
                let _ = write_asset("projects.json", &self.items);
            }
            KeyCode::Char('s') => {
                if let Err(e) = write_asset("projects.json", &self.items) {
                    self.status = format!("Failed to save: {}", e);
                } else {
                    self.status = "Saved projects.json".into();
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
