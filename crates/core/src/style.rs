//! How captions look. Sizes are in pixels on a frame whose shorter side is 1080.
use serde::{Deserialize, Serialize};

pub type Patch = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Animation {
    #[default]
    None,
    Fade,
    Pop,
    SlideUp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Style {
    pub font: String,
    pub bold: bool,
    pub size: f64,
    pub color: String,
    pub outline_color: String,
    pub outline: f64,
    pub shadow_color: String,
    pub shadow_distance: f64,
    pub shadow_blur: f64,
    pub box_on: bool,
    pub box_color: String,
    /// 0 is invisible, 100 is solid.
    pub box_opacity: f64,
    pub uppercase: bool,
    /// Centre of the caption, as a part of the frame's width.
    pub x: f64,
    /// Bottom of the caption, as a part of the frame's height.
    pub y: f64,
    pub animation: Animation,
    pub highlight_on: bool,
    pub highlight_color: String,
    /// Size of the spoken word in percent.
    pub highlight_scale: f64,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            font: "Arial".into(),
            bold: true,
            size: 64.0,
            color: "#FFFFFF".into(),
            outline_color: "#101010".into(),
            outline: 4.0,
            shadow_color: "#000000".into(),
            shadow_distance: 3.0,
            shadow_blur: 4.0,
            box_on: false,
            box_color: "#000000".into(),
            box_opacity: 60.0,
            uppercase: false,
            x: 0.5,
            y: 0.82,
            animation: Animation::None,
            highlight_on: false,
            highlight_color: "#F2D04B".into(),
            highlight_scale: 110.0,
        }
    }
}

impl Style {
    /// Whether every value in the patch is of the right kind.
    pub fn accepts(patch: &Patch) -> bool {
        let mut all = serde_json::to_value(Style::default()).expect("a style is plain data");
        let fields = all.as_object_mut().expect("a style is an object");
        if patch.keys().any(|k| !fields.contains_key(k)) {
            return false;
        }
        fields.extend(patch.clone());
        serde_json::from_value::<Style>(all).is_ok()
    }

    /// This style with a caption's own changes on top. Unusable values are ignored.
    pub fn with(&self, patch: &Patch) -> Style {
        let mut all = serde_json::to_value(self).expect("a style is plain data");
        if let Some(fields) = all.as_object_mut() {
            fields.extend(patch.clone());
        }
        serde_json::from_value(all).unwrap_or_else(|_| self.clone())
    }
}
