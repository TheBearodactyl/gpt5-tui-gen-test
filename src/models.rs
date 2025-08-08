#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: serde_json::Value,
    pub title: String,
    pub author: String,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub rating: f64,
    pub status: String,
    pub description: String,
    pub myThoughts: String,
    pub links: Option<Vec<Link>>,
    pub coverImage: String,
    pub explicit: bool,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub chapter: u32,
    pub description: String,
    pub rating: f64,
    pub thoughts: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub description: String,
    pub tags: Option<Vec<String>>,
    pub source: String,
    pub coverImage: Option<String>,
    pub installCommand: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: serde_json::Value,
    pub title: String,
    pub developer: String,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub rating: f64,
    pub status: String,
    pub description: String,
    pub myThoughts: String,
    pub links: Option<Vec<Link>>,
    pub coverImage: Option<String>,
    pub explicit: bool,
    pub percent: f64,
}
