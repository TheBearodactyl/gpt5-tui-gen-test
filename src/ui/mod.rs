pub mod editors;
pub mod main_menu;
pub mod raw_editor;

use crate::{
    json_store::{read_raw, write_raw},
    ui::editors::{
        books::BookEditor, games::GameEditor, projects::ProjectEditor, reviews::ReviewEditor,
    },
};
use anyhow::Result;
use crossterm::event::KeyEvent;
use ratatui::{Frame, backend::CrosstermBackend};
use std::io::Stdout;

pub use main_menu::MainMenu;
pub use raw_editor::RawEditor;

pub enum UiView {
    Menu,
    Raw { asset: String, editor: RawEditor },
    Books { editor: BookEditor },
    Games { editor: GameEditor },
    Reviews { editor: ReviewEditor },
    Projects { editor: ProjectEditor },
}

#[derive(Clone)]
pub enum UiAction {
    Exit,
    PullAsset(String),
    PushAsset(String),
    SaveRaw { asset: String, content: String },
}

pub struct UiState {
    pub view: UiView,
    pub status: String,
    main_menu: MainMenu,
}

impl UiState {
    pub fn new() -> Self {
        let main_menu = MainMenu::new();
        Self {
            view: UiView::Menu,
            status: String::new(),
            main_menu,
        }
    }

    pub fn draw(&mut self, f: &mut Frame) {
        match &mut self.view {
            UiView::Menu => self.main_menu.draw(f),
            UiView::Raw { asset: _, editor } => editor.draw(f),
            UiView::Books { editor } => editor.draw(f),
            UiView::Games { editor } => editor.draw(f),
            UiView::Reviews { editor } => editor.draw(f),
            UiView::Projects { editor } => editor.draw(f),
        }
    }

    pub async fn handle_key(&mut self, key: KeyEvent) -> Option<UiAction> {
        use UiView::*;
        match &mut self.view {
            Menu => {
                if let Some(action) = self.main_menu.handle_key(key) {
                    match action.as_str() {
                        "exit" => return Some(UiAction::Exit),
                        s if s.starts_with("pull:") => {
                            let asset = s.split_once(':').unwrap().1.to_string();
                            return Some(UiAction::PullAsset(asset));
                        }
                        s if s.starts_with("push:") => {
                            let asset = s.split_once(':').unwrap().1.to_string();
                            return Some(UiAction::PushAsset(asset));
                        }
                        s if s.starts_with("raw:") => {
                            let asset = s.split_once(':').unwrap().1.to_string();
                            if let Ok(content) = read_raw(&asset) {
                                let editor = RawEditor::new(asset.clone(), content);
                                self.view = Raw { asset, editor };
                            } else {
                                let editor = RawEditor::new(asset.clone(), String::new());
                                self.view = Raw { asset, editor };
                            }
                        }
                        "form:books" => {
                            let editor = BookEditor::load().unwrap_or_default();
                            self.view = Books { editor };
                        }
                        "form:games" => {
                            let editor = GameEditor::load().unwrap_or_default();
                            self.view = Games { editor };
                        }
                        "form:reviews" => {
                            let editor = ReviewEditor::load().unwrap_or_default();
                            self.view = Reviews { editor };
                        }
                        "form:projects" => {
                            let editor = ProjectEditor::load().unwrap_or_default();
                            self.view = Projects { editor };
                        }
                        _ => {}
                    }
                }
            }
            Raw { asset: _, editor } => {
                if let Some(ev) = editor.handle_key(key).await {
                    match ev.as_str() {
                        "save" => {
                            let content = editor.content.clone();
                            let asset = editor.asset.clone();
                            // go back to menu
                            self.view = Menu;
                            return Some(UiAction::SaveRaw { asset, content });
                        }
                        "cancel" => {
                            self.view = Menu;
                        }
                        _ => {}
                    }
                }
            }
            UiView::Books { editor } => {
                if let Some(cmd) = editor.handle_key(key).await
                    && cmd.as_str() == "back"
                {
                    self.view = Menu
                }
            }
            UiView::Games { editor } => {
                if let Some(cmd) = editor.handle_key(key).await
                    && cmd.as_str() == "back"
                {
                    self.view = Menu
                }
            }
            UiView::Reviews { editor } => {
                if let Some(cmd) = editor.handle_key(key).await
                    && cmd.as_str() == "back"
                {
                    self.view = Menu
                }
            }
            UiView::Projects { editor } => {
                if let Some(cmd) = editor.handle_key(key).await
                    && let "back" = cmd.as_str()
                {
                    self.view = Menu
                }
            }
        }
        None
    }

    pub fn set_status(&mut self, s: &str) {
        self.status = s.to_string();
    }
}
