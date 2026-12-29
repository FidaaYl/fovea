use std::collections::BTreeMap;

use eframe::egui::{Key, Modifiers};
use serde::{Deserialize, Serialize};

/// All configurable keyboard actions supported by Fovea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    OpenFile,
    OpenFolder,
    PrevImage,
    NextImage,
    FirstImage,
    LastImage,
    RandomImage,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    ZoomActual,
    ZoomFill,
    ToggleFullscreen,
    ToggleBorderless,
    ToggleFilmstrip,
    ToggleInspector,
    ToggleEditor,
    ToggleSlideshow,
    RotateCw,
    RotateCcw,
    FlipHorizontal,
    FlipVertical,
    ToggleFavorite,
    CopyImage,
    CopyPath,
    RevealInExplorer,
    RenameImage,
    DeleteImage,
    SaveAs,
    SearchFocus,
    ToggleTheme,
    ShowHelp,
}

impl ShortcutAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::OpenFile => "Open Image",
            Self::OpenFolder => "Open Folder",
            Self::PrevImage => "Previous Image",
            Self::NextImage => "Next Image",
            Self::FirstImage => "First Image",
            Self::LastImage => "Last Image",
            Self::RandomImage => "Random Image",
            Self::ZoomIn => "Zoom In",
            Self::ZoomOut => "Zoom Out",
            Self::ZoomFit => "Fit to Window",
            Self::ZoomActual => "Actual Size (100%)",
            Self::ZoomFill => "Fill Window",
            Self::ToggleFullscreen => "Toggle Fullscreen",
            Self::ToggleBorderless => "Toggle Borderless",
            Self::ToggleFilmstrip => "Toggle Filmstrip",
            Self::ToggleInspector => "Toggle Info Panel",
            Self::ToggleEditor => "Toggle Edit Panel",
            Self::ToggleSlideshow => "Toggle Slideshow",
            Self::RotateCw => "Rotate Right 90°",
            Self::RotateCcw => "Rotate Left 90°",
            Self::FlipHorizontal => "Flip Horizontal",
            Self::FlipVertical => "Flip Vertical",
            Self::ToggleFavorite => "Toggle Favorite",
            Self::CopyImage => "Copy Image",
            Self::CopyPath => "Copy File Path",
            Self::RevealInExplorer => "Open in Explorer",
            Self::RenameImage => "Rename Image",
            Self::DeleteImage => "Delete Image",
            Self::SaveAs => "Save As / Export",
            Self::SearchFocus => "Search Images",
            Self::ToggleTheme => "Cycle Theme",
            Self::ShowHelp => "Keyboard Shortcuts",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::OpenFile | Self::OpenFolder | Self::SaveAs => "File",
            Self::PrevImage
            | Self::NextImage
            | Self::FirstImage
            | Self::LastImage
            | Self::RandomImage
            | Self::ToggleSlideshow => "Navigation",
            Self::ZoomIn
            | Self::ZoomOut
            | Self::ZoomFit
            | Self::ZoomActual
            | Self::ZoomFill
            | Self::ToggleFullscreen
            | Self::ToggleBorderless => "View",
            Self::ToggleFilmstrip
            | Self::ToggleInspector
            | Self::ToggleEditor
            | Self::SearchFocus
            | Self::ToggleTheme
            | Self::ShowHelp => "Interface",
            Self::RotateCw | Self::RotateCcw | Self::FlipHorizontal | Self::FlipVertical => "Edit",
            Self::ToggleFavorite
            | Self::CopyImage
            | Self::CopyPath
            | Self::RevealInExplorer
            | Self::RenameImage
            | Self::DeleteImage => "Organize",
        }
    }

    pub fn all() -> &'static [ShortcutAction] {
        &[
            Self::OpenFile,
            Self::OpenFolder,
            Self::SaveAs,
            Self::PrevImage,
            Self::NextImage,
            Self::FirstImage,
            Self::LastImage,
            Self::RandomImage,
            Self::ToggleSlideshow,
            Self::ZoomIn,
            Self::ZoomOut,
            Self::ZoomFit,
            Self::ZoomActual,
            Self::ZoomFill,
            Self::ToggleFullscreen,
            Self::ToggleBorderless,
            Self::ToggleFilmstrip,
            Self::ToggleInspector,
            Self::ToggleEditor,
            Self::SearchFocus,
            Self::ToggleTheme,
            Self::ShowHelp,
            Self::RotateCw,
            Self::RotateCcw,
            Self::FlipHorizontal,
            Self::FlipVertical,
            Self::ToggleFavorite,
            Self::CopyImage,
            Self::CopyPath,
            Self::RevealInExplorer,
            Self::RenameImage,
            Self::DeleteImage,
        ]
    }
}

/// Serializable key chord representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBinding {
    pub key: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
}

impl KeyBinding {
    pub fn new(key: &str, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.to_string(),
            ctrl,
            shift,
            alt,
        }
    }

    pub fn display(&self) -> String {
        let mut parts = Vec::with_capacity(4);
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        let nice_key = match self.key.as_str() {
            "ArrowLeft" => "←".to_string(),
            "ArrowRight" => "→".to_string(),
            "ArrowUp" => "↑".to_string(),
            "ArrowDown" => "↓".to_string(),
            "Plus" => "+".to_string(),
            "Minus" => "-".to_string(),
            "Space" => "Space".to_string(),
            other => other.to_string(),
        };
        parts.push(nice_key);
        parts.join("+")
    }

    pub fn to_egui_key(&self) -> Option<Key> {
        match self.key.as_str() {
            "ArrowLeft" => Some(Key::ArrowLeft),
            "ArrowRight" => Some(Key::ArrowRight),
            "ArrowUp" => Some(Key::ArrowUp),
            "ArrowDown" => Some(Key::ArrowDown),
            "Home" => Some(Key::Home),
            "End" => Some(Key::End),
            "Space" => Some(Key::Space),
            "Enter" => Some(Key::Enter),
            "Delete" => Some(Key::Delete),
            "Backspace" => Some(Key::Backspace),
            "Escape" => Some(Key::Escape),
            "Tab" => Some(Key::Tab),
            "Plus" | "=" | "Equals" => Some(Key::Equals),
            "Minus" | "-" => Some(Key::Minus),
            "0" | "Num0" => Some(Key::Num0),
            "1" | "Num1" => Some(Key::Num1),
            "2" | "Num2" => Some(Key::Num2),
            "3" | "Num3" => Some(Key::Num3),
            "4" | "Num4" => Some(Key::Num4),
            "5" | "Num5" => Some(Key::Num5),
            "6" | "Num6" => Some(Key::Num6),
            "7" | "Num7" => Some(Key::Num7),
            "8" | "Num8" => Some(Key::Num8),
            "9" | "Num9" => Some(Key::Num9),
            "A" => Some(Key::A),
            "B" => Some(Key::B),
            "C" => Some(Key::C),
            "D" => Some(Key::D),
            "E" => Some(Key::E),
            "F" => Some(Key::F),
            "G" => Some(Key::G),
            "H" => Some(Key::H),
            "I" => Some(Key::I),
            "J" => Some(Key::J),
            "K" => Some(Key::K),
            "L" => Some(Key::L),
            "M" => Some(Key::M),
            "N" => Some(Key::N),
            "O" => Some(Key::O),
            "P" => Some(Key::P),
            "Q" => Some(Key::Q),
            "R" => Some(Key::R),
            "S" => Some(Key::S),
            "T" => Some(Key::T),
            "U" => Some(Key::U),
            "V" => Some(Key::V),
            "W" => Some(Key::W),
            "X" => Some(Key::X),
            "Y" => Some(Key::Y),
            "Z" => Some(Key::Z),
            "F1" => Some(Key::F1),
            "F2" => Some(Key::F2),
            "F3" => Some(Key::F3),
            "F4" => Some(Key::F4),
            "F5" => Some(Key::F5),
            "F6" => Some(Key::F6),
            "F7" => Some(Key::F7),
            "F8" => Some(Key::F8),
            "F9" => Some(Key::F9),
            "F10" => Some(Key::F10),
            "F11" => Some(Key::F11),
            "F12" => Some(Key::F12),
            "?" | "Slash" => Some(Key::Slash),
            _ => None,
        }
    }

    pub fn from_egui_key(key: Key, mods: Modifiers) -> Option<Self> {
        let name = match key {
            Key::ArrowLeft => "ArrowLeft",
            Key::ArrowRight => "ArrowRight",
            Key::ArrowUp => "ArrowUp",
            Key::ArrowDown => "ArrowDown",
            Key::Home => "Home",
            Key::End => "End",
            Key::Space => "Space",
            Key::Delete => "Delete",
            Key::Equals => "Plus",
            Key::Minus => "Minus",
            Key::Num0 => "0",
            Key::Num1 => "1",
            Key::Num2 => "2",
            Key::Num3 => "3",
            Key::Num4 => "4",
            Key::Num5 => "5",
            Key::Num6 => "6",
            Key::Num7 => "7",
            Key::Num8 => "8",
            Key::Num9 => "9",
            Key::A => "A",
            Key::B => "B",
            Key::C => "C",
            Key::D => "D",
            Key::E => "E",
            Key::F => "F",
            Key::G => "G",
            Key::H => "H",
            Key::I => "I",
            Key::J => "J",
            Key::K => "K",
            Key::L => "L",
            Key::M => "M",
            Key::N => "N",
            Key::O => "O",
            Key::P => "P",
            Key::Q => "Q",
            Key::R => "R",
            Key::S => "S",
            Key::T => "T",
            Key::U => "U",
            Key::V => "V",
            Key::W => "W",
            Key::X => "X",
            Key::Y => "Y",
            Key::Z => "Z",
            Key::F1 => "F1",
            Key::F2 => "F2",
            Key::F3 => "F3",
            Key::F4 => "F4",
            Key::F5 => "F5",
            Key::F6 => "F6",
            Key::F7 => "F7",
            Key::F8 => "F8",
            Key::F9 => "F9",
            Key::F10 => "F10",
            Key::F11 => "F11",
            Key::F12 => "F12",
            Key::Slash => "Slash",
            _ => return None,
        };
        Some(Self::new(
            name,
            mods.ctrl || mods.command,
            mods.shift,
            mods.alt,
        ))
    }

    pub fn matches(&self, key: Key, mods: Modifiers) -> bool {
        if let Some(expected_key) = self.to_egui_key() {
            let ctrl = mods.ctrl || mods.command;
            key == expected_key
                && ctrl == self.ctrl
                && mods.shift == self.shift
                && mods.alt == self.alt
        } else {
            false
        }
    }
}

/// Complete customizable shortcut map.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutMap {
    pub bindings: BTreeMap<ShortcutAction, KeyBinding>,
}

impl Default for ShortcutMap {
    fn default() -> Self {
        let mut b = BTreeMap::new();
        b.insert(
            ShortcutAction::OpenFile,
            KeyBinding::new("O", true, false, false),
        );
        b.insert(
            ShortcutAction::OpenFolder,
            KeyBinding::new("O", true, true, false),
        );
        b.insert(
            ShortcutAction::SaveAs,
            KeyBinding::new("S", true, false, false),
        );
        b.insert(
            ShortcutAction::PrevImage,
            KeyBinding::new("ArrowLeft", false, false, false),
        );
        b.insert(
            ShortcutAction::NextImage,
            KeyBinding::new("ArrowRight", false, false, false),
        );
        b.insert(
            ShortcutAction::FirstImage,
            KeyBinding::new("Home", false, false, false),
        );
        b.insert(
            ShortcutAction::LastImage,
            KeyBinding::new("End", false, false, false),
        );
        b.insert(
            ShortcutAction::RandomImage,
            KeyBinding::new("X", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleSlideshow,
            KeyBinding::new("Space", false, false, false),
        );
        b.insert(
            ShortcutAction::ZoomIn,
            KeyBinding::new("Plus", false, false, false),
        );
        b.insert(
            ShortcutAction::ZoomOut,
            KeyBinding::new("Minus", false, false, false),
        );
        b.insert(
            ShortcutAction::ZoomFit,
            KeyBinding::new("0", false, false, false),
        );
        b.insert(
            ShortcutAction::ZoomActual,
            KeyBinding::new("1", false, false, false),
        );
        b.insert(
            ShortcutAction::ZoomFill,
            KeyBinding::new("2", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleFullscreen,
            KeyBinding::new("F11", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleBorderless,
            KeyBinding::new("B", true, false, false),
        );
        b.insert(
            ShortcutAction::ToggleFilmstrip,
            KeyBinding::new("T", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleInspector,
            KeyBinding::new("I", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleEditor,
            KeyBinding::new("E", false, false, false),
        );
        b.insert(
            ShortcutAction::SearchFocus,
            KeyBinding::new("F", true, false, false),
        );
        b.insert(
            ShortcutAction::ToggleTheme,
            KeyBinding::new("L", true, false, false),
        );
        b.insert(
            ShortcutAction::ShowHelp,
            KeyBinding::new("F1", false, false, false),
        );
        b.insert(
            ShortcutAction::RotateCw,
            KeyBinding::new("R", false, false, false),
        );
        b.insert(
            ShortcutAction::RotateCcw,
            KeyBinding::new("R", false, true, false),
        );
        b.insert(
            ShortcutAction::FlipHorizontal,
            KeyBinding::new("H", false, false, false),
        );
        b.insert(
            ShortcutAction::FlipVertical,
            KeyBinding::new("V", false, false, false),
        );
        b.insert(
            ShortcutAction::ToggleFavorite,
            KeyBinding::new("F", false, false, false),
        );
        b.insert(
            ShortcutAction::CopyImage,
            KeyBinding::new("C", true, false, false),
        );
        b.insert(
            ShortcutAction::CopyPath,
            KeyBinding::new("C", true, true, false),
        );
        b.insert(
            ShortcutAction::RevealInExplorer,
            KeyBinding::new("E", true, true, false),
        );
        b.insert(
            ShortcutAction::RenameImage,
            KeyBinding::new("F2", false, false, false),
        );
        b.insert(
            ShortcutAction::DeleteImage,
            KeyBinding::new("Delete", false, false, false),
        );
        Self { bindings: b }
    }
}

impl ShortcutMap {
    /// Merge missing default bindings after loading an older config file.
    pub fn ensure_defaults(&mut self) {
        let defaults = Self::default();
        for (action, binding) in defaults.bindings {
            self.bindings.entry(action).or_insert(binding);
        }
    }

    pub fn hint(&self, action: ShortcutAction) -> String {
        self.bindings
            .get(&action)
            .map(KeyBinding::display)
            .unwrap_or_default()
    }

    pub fn set(&mut self, action: ShortcutAction, binding: KeyBinding) {
        self.bindings.insert(action, binding);
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
