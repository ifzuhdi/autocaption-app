//! Saved looks, with one default for vertical and one for horizontal video.
use crate::engine::Mode;
use crate::error::{AppError, ErrorKind, Result};
use crate::project::write_atomic;
use crate::style::Style;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Template {
    pub name: String,
    pub style: Style,
    pub mode: Mode,
    pub pause_threshold: f64,
    pub line_chars: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Templates {
    pub all: Vec<Template>,
    pub vertical: Option<String>,
    pub horizontal: Option<String>,
    #[serde(skip)]
    file: PathBuf,
}

fn refuse(message: &str, action: &str) -> AppError {
    AppError::new(ErrorKind::CannotSave, message, action)
}

impl Templates {
    pub fn load(file: &Path) -> Self {
        let mut found: Self = std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        found.file = file.to_path_buf();
        found
    }

    fn write(&self) -> Result<()> {
        let write = || -> std::io::Result<()> {
            if let Some(dir) = self.file.parent() {
                std::fs::create_dir_all(dir)?;
            }
            write_atomic(&self.file, &serde_json::to_vec_pretty(self)?)
        };
        write().map_err(|e| refuse(&format!("Your templates couldn't be saved ({e})."), "Check that your user folder isn't full."))
    }

    fn position(&self, name: &str) -> Result<usize> {
        self.all.iter().position(|t| t.name == name).ok_or_else(|| refuse("That template no longer exists.", "Choose another one."))
    }

    fn free(&self, name: &str) -> Result<String> {
        let name = name.trim();
        if name.is_empty() || self.all.iter().any(|t| t.name == name) {
            return Err(refuse("A template needs a name of its own.", "Type a different name."));
        }
        Ok(name.to_string())
    }

    /// Adds a template, or updates the one with the same name.
    pub fn save(&mut self, mut template: Template) -> Result<()> {
        template.name = template.name.trim().to_string();
        if template.name.is_empty() {
            return Err(refuse("A template needs a name.", "Type a name."));
        }
        match self.all.iter_mut().find(|t| t.name == template.name) {
            Some(existing) => *existing = template,
            None => self.all.push(template),
        }
        self.write()
    }

    pub fn duplicate(&mut self, name: &str) -> Result<()> {
        let mut copy = self.all[self.position(name)?].clone();
        let mut wanted = format!("{name} copy");
        while self.free(&wanted).is_err() {
            wanted.push_str(" copy");
        }
        copy.name = wanted;
        self.all.push(copy);
        self.write()
    }

    pub fn rename(&mut self, name: &str, to: &str) -> Result<()> {
        let at = self.position(name)?;
        let to = self.free(to)?;
        for default in [&mut self.vertical, &mut self.horizontal] {
            if default.as_deref() == Some(name) {
                *default = Some(to.clone());
            }
        }
        self.all[at].name = to;
        self.write()
    }

    pub fn delete(&mut self, name: &str) -> Result<()> {
        self.all.remove(self.position(name)?);
        for default in [&mut self.vertical, &mut self.horizontal] {
            if default.as_deref() == Some(name) {
                *default = None;
            }
        }
        self.write()
    }

    pub fn set_default(&mut self, vertical: bool, name: &str) -> Result<()> {
        self.position(name)?;
        *if vertical { &mut self.vertical } else { &mut self.horizontal } = Some(name.to_string());
        self.write()
    }

    pub fn default_for(&self, vertical: bool) -> Option<&Template> {
        let name = if vertical { &self.vertical } else { &self.horizontal };
        name.as_deref().and_then(|n| self.all.iter().find(|t| t.name == n))
    }
}
