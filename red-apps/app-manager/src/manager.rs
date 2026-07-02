//! App Manager
//! 
//! Manages application lifecycle and instances.

use super::app::{App, AppInfo, AppState, AppCategory};
use flume::{Receiver, Sender};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// App manager event
#[derive(Debug, Clone)]
pub enum AppManagerEvent {
    AppLaunching { app_id: String, instance_id: Uuid },
    AppLaunched { app_id: String, instance_id: Uuid },
    AppClosed { app_id: String, instance_id: Uuid },
    AppCrashed { app_id: String, instance_id: Uuid, error: String },
    AppFocus { app_id: String, instance_id: Uuid },
}

/// App manager
pub struct AppManager {
    apps: Arc<RwLock<HashMap<String, AppInfo>>>,
    running: Arc<RwLock<HashMap<Uuid, App>>>,
    focused: Arc<RwLock<Option<Uuid>>>,
    event_sender: Sender<AppManagerEvent>,
    event_receiver: Receiver<AppManagerEvent>,
}

impl AppManager {
    /// Create a new app manager
    pub fn new() -> Self {
        let (tx, rx) = flume::unbounded();
        
        Self {
            apps: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(RwLock::new(HashMap::new())),
            focused: Arc::new(RwLock::new(None)),
            event_sender: tx,
            event_receiver: rx,
        }
    }

    /// Register an application
    pub fn register(&self, info: AppInfo) {
        tracing::info!("Registering app: {}", info.id);
        self.apps.write().insert(info.id.clone(), info);
    }

    /// Unregister an application
    pub fn unregister(&self, app_id: &str) {
        self.apps.write().remove(app_id);
    }

    /// Get app info
    pub fn get_app(&self, app_id: &str) -> Option<AppInfo> {
        self.apps.read().get(app_id).cloned()
    }

    /// List all registered apps
    pub fn list_apps(&self) -> Vec<AppInfo> {
        self.apps.read().values().cloned().collect()
    }

    /// List apps by category
    pub fn list_by_category(&self, category: AppCategory) -> Vec<AppInfo> {
        self.apps.read()
            .values()
            .filter(|app| app.categories.contains(&category))
            .cloned()
            .collect()
    }

    /// Launch an application
    pub fn launch(&self, app_id: &str) -> Option<Uuid> {
        let info = self.apps.read().get(app_id)?.clone();
        let instance_id = Uuid::new_v4();
        
        let mut app = App::new(info);
        app.state = AppState::Starting;
        
        tracing::info!("Launching app: {} (instance: {})", app_id, instance_id);
        let _ = self.event_sender.send(AppManagerEvent::AppLaunching {
            app_id: app_id.to_string(),
            instance_id,
        });
        
        app.state = AppState::Running;
        app.pid = Some(1); // Placeholder - would be actual PID
        
        let instance_id_clone = instance_id;
        self.running.write().insert(instance_id_clone, app);
        
        let _ = self.event_sender.send(AppManagerEvent::AppLaunched {
            app_id: app_id.to_string(),
            instance_id: instance_id_clone,
        });
        
        Some(instance_id_clone)
    }

    /// Launch with arguments
    pub fn launch_with_args(&self, app_id: &str, args: Vec<String>) -> Option<Uuid> {
        let instance_id = self.launch(app_id)?;
        if let Some(app) = self.running.write().get_mut(&instance_id) {
            app.args = args;
        }
        Some(instance_id)
    }

    /// Close an application
    pub fn close(&self, instance_id: Uuid) -> bool {
        let app_id = {
            let running = self.running.read();
            match running.get(&instance_id) {
                Some(app) => app.info.id.clone(),
                None => return false,
            }
        };
        
        self.running.write().remove(&instance_id);
        
        let _ = self.event_sender.send(AppManagerEvent::AppClosed {
            app_id,
            instance_id,
        });
        
        true
    }

    /// Get running instance
    pub fn get_running(&self, instance_id: Uuid) -> Option<App> {
        self.running.read().get(&instance_id).cloned()
    }

    /// List running apps
    pub fn list_running(&self) -> Vec<App> {
        self.running.read().values().cloned().collect()
    }

    /// Focus an app
    pub fn focus(&self, instance_id: Uuid) -> bool {
        if !self.running.read().contains_key(&instance_id) {
            return false;
        }
        
        *self.focused.write() = Some(instance_id);
        
        if let Some(app) = self.running.read().get(&instance_id) {
            let _ = self.event_sender.send(AppManagerEvent::AppFocus {
                app_id: app.info.id.clone(),
                instance_id,
            });
        }
        
        true
    }

    /// Get focused app
    pub fn get_focused(&self) -> Option<App> {
        self.focused.read()
            .and_then(|id| self.running.read().get(&id).cloned())
    }

    /// Get running count
    pub fn running_count(&self) -> usize {
        self.running.read().len()
    }

    /// Check if app is running
    pub fn is_running(&self, app_id: &str) -> bool {
        self.running.read()
            .values()
            .any(|app| app.info.id == app_id)
    }

    /// Get app event receiver
    pub fn event_receiver(&self) -> Receiver<AppManagerEvent> {
        self.event_receiver.clone()
    }

    /// Add default system apps
    pub fn add_default_apps(&self) {
        let defaults = vec![
            AppInfo::system("red.files", "Files", "red-files"),
            AppInfo::system("red.terminal", "Terminal", "red-terminal"),
            AppInfo::system("red.settings", "Settings", "red-settings"),
            AppInfo::system("red.browser", "Browser", "red-browser"),
            AppInfo::system("red.text-editor", "Text Editor", "red-text-editor"),
            AppInfo::system("red.calculator", "Calculator", "red-calculator"),
        ];
        
        for app in defaults {
            self.register(app);
        }
    }
}

impl Default for AppManager {
    fn default() -> Self {
        Self::new()
    }
}
