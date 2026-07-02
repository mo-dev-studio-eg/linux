//! Browser
//! 
//! Web browser component.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tab state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabState {
    Loading,
    Loaded,
    Error,
    Crashed,
}

impl Default for TabState {
    fn default() -> Self {
        Self::Loading
    }
}

/// Browser tab
#[derive(Debug, Clone)]
pub struct BrowserTab {
    pub id: u32,
    pub url: String,
    pub title: String,
    pub state: TabState,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_secure: bool,
    pub zoom: f32,
    pub favicon: Option<String>,
}

impl BrowserTab {
    /// Create a new tab
    pub fn new(id: u32) -> Self {
        Self {
            id,
            url: String::new(),
            title: "New Tab".to_string(),
            state: TabState::Loading,
            can_go_back: false,
            can_go_forward: false,
            is_secure: false,
            zoom: 1.0,
            favicon: None,
        }
    }

    /// Navigate to URL
    pub fn navigate(&mut self, url: String) {
        self.url = url.clone();
        self.state = TabState::Loading;
        self.is_secure = url.starts_with("https://");
    }

    /// Set loaded state
    pub fn set_loaded(&mut self, title: String) {
        self.title = title;
        self.state = TabState::Loaded;
    }

    /// Set error state
    pub fn set_error(&mut self, message: String) {
        self.title = format!("Error: {}", message);
        self.state = TabState::Error;
    }

    /// Get display URL
    pub fn display_url(&self) -> &str {
        &self.url
    }

    /// Set zoom
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(0.25, 5.0);
    }

    /// Zoom in
    pub fn zoom_in(&mut self) {
        self.set_zoom(self.zoom + 0.1);
    }

    /// Zoom out
    pub fn zoom_out(&mut self) {
        self.set_zoom(self.zoom - 0.1);
    }

    /// Reset zoom
    pub fn reset_zoom(&mut self) {
        self.zoom = 1.0;
    }
}

/// Browser
pub struct Browser {
    tabs: Vec<BrowserTab>,
    active_tab: u32,
    home_page: String,
    search_engine: SearchEngine,
    bookmarks: Vec<Bookmark>,
    extensions: Vec<Extension>,
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub id: String,
    pub url: String,
    pub title: String,
    pub folder: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub enum SearchEngine {
    Google,
    Bing,
    DuckDuckGo,
    Startpage,
    Ecosia,
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::DuckDuckGo
    }
}

impl SearchEngine {
    pub fn search_url(&self, query: &str) -> String {
        let encoded = urlencoding::encode(query);
        match self {
            Self::Google => format!("https://www.google.com/search?q={}", encoded),
            Self::Bing => format!("https://www.bing.com/search?q={}", encoded),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={}", encoded),
            Self::Startpage => format!("https://www.startpage.com/do/search?q={}", encoded),
            Self::Ecosia => format!("https://www.ecosia.org/search?q={}", encoded),
        }
    }
}

impl Browser {
    /// Create a new browser
    pub fn new() -> Self {
        Self {
            tabs: vec![BrowserTab::new(0)],
            active_tab: 0,
            home_page: "https://duckduckgo.com".to_string(),
            search_engine: SearchEngine::default(),
            bookmarks: Vec::new(),
            extensions: Vec::new(),
        }
    }

    /// Get active tab
    pub fn active_tab(&self) -> Option<&BrowserTab> {
        self.tabs.iter().find(|t| t.id == self.active_tab)
    }

    /// Get active tab mut
    pub fn active_tab_mut(&mut self) -> Option<&mut BrowserTab> {
        self.tabs.iter_mut().find(|t| t.id == self.active_tab)
    }

    /// Get all tabs
    pub fn tabs(&self) -> &[BrowserTab] {
        &self.tabs
    }

    /// Create new tab
    pub fn new_tab(&mut self) -> u32 {
        let id = self.tabs.len() as u32;
        self.tabs.push(BrowserTab::new(id));
        self.active_tab = id;
        id
    }

    /// Close tab
    pub fn close_tab(&mut self, id: u32) -> bool {
        if self.tabs.len() <= 1 {
            return false;
        }

        let index = self.tabs.iter().position(|t| t.id == id)?;
        self.tabs.remove(index);

        if self.active_tab == id {
            self.active_tab = self.tabs.first().map(|t| t.id).unwrap_or(0);
        }

        true
    }

    /// Switch to tab
    pub fn switch_to_tab(&mut self, id: u32) -> bool {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active_tab = id;
            true
        } else {
            false
        }
    }

    /// Navigate to URL or search
    pub fn navigate(&mut self, input: &str) {
        if let Some(tab) = self.active_tab_mut() {
            let url = if input.contains('.') && !input.contains(' ') {
                if input.starts_with("http://") || input.starts_with("https://") {
                    input.to_string()
                } else {
                    format!("https://{}", input)
                }
            } else {
                self.search_engine.search_url(input)
            };
            tab.navigate(url);
        }
    }

    /// Go back
    pub fn go_back(&mut self) {
        if let Some(tab) = self.active_tab_mut() {
            if tab.can_go_back {
                // Would track navigation history per tab
            }
        }
    }

    /// Go forward
    pub fn go_forward(&mut self) {
        if let Some(tab) = self.active_tab_mut() {
            if tab.can_go_forward {
                // Would track navigation history per tab
            }
        }
    }

    /// Reload
    pub fn reload(&mut self) {
        if let Some(tab) = self.active_tab_mut() {
            if !tab.url.is_empty() {
                tab.state = TabState::Loading;
            }
        }
    }

    /// Stop loading
    pub fn stop(&mut self) {
        if let Some(tab) = self.active_tab_mut() {
            tab.state = TabState::Loaded;
        }
    }

    /// Get home page
    pub fn home_page(&self) -> &str {
        &self.home_page
    }

    /// Set home page
    pub fn set_home_page(&mut self, url: String) {
        self.home_page = url;
    }

    /// Get search engine
    pub fn search_engine(&self) -> SearchEngine {
        self.search_engine.clone()
    }

    /// Set search engine
    pub fn set_search_engine(&mut self, engine: SearchEngine) {
        self.search_engine = engine;
    }

    /// Add bookmark
    pub fn add_bookmark(&mut self, url: String, title: String) {
        let id = uuid::Uuid::new_v4().to_string();
        self.bookmarks.push(Bookmark {
            id,
            url,
            title,
            folder: None,
            tags: Vec::new(),
        });
    }

    /// Remove bookmark
    pub fn remove_bookmark(&mut self, id: &str) {
        self.bookmarks.retain(|b| b.id != id);
    }

    /// Get bookmarks
    pub fn bookmarks(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    /// Tab count
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }
}

impl Default for Browser {
    fn default() -> Self {
        Self::new()
    }
}
