pub mod canvas;
pub mod context_menu;
pub mod editor_panel;
pub mod filmstrip;
pub mod icons;
pub mod inspector;
pub mod modals;
pub mod notifications;
pub mod statusbar;
pub mod theme;
pub mod toolbar;

use std::path::PathBuf;

use crate::core::formats::ExportFormat;
use crate::models::{BrowseMode, CanvasBackground, SortOrder, ThemeMode};

/// Commands emitted by UI widgets and executed centrally by `FoveaApp`.
#[derive(Debug, Clone)]
pub enum AppCommand {
    OpenFileDialog,
    OpenFolderDialog,
    OpenPath(PathBuf),
    PrevImage,
    NextImage,
    FirstImage,
    LastImage,
    RandomImage,
    SelectIndex(usize),
    ToggleSlideshow,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    ZoomActual,
    ZoomFill,
    ZoomFitWidth,
    ZoomFitHeight,
    RotateCw,
    RotateCcw,
    FlipHorizontal,
    FlipVertical,
    ResetEdits,
    ToggleCropMode,
    SetCropAspect(Option<f32>),
    ApplyCropReset,
    ExportImage(ExportFormat, u8),
    ToggleFavorite,
    CopyImage,
    CopyPath,
    RevealInExplorer,
    PromptRename,
    PromptDelete,
    PromptCopyToFolder,
    PromptMoveToFolder,
    ToggleFilmstrip,
    ToggleInspector,
    ToggleEditor,
    ToggleFullscreen,
    ToggleBorderless,
    CycleTheme,
    SetTheme(ThemeMode),
    SetCanvasBackground(CanvasBackground),
    SetBrowseMode(BrowseMode),
    SetFormatFilter(Option<String>),
    SetSortOrder(SortOrder),
    ToggleSortDirection,
    ToggleFavoritesOnly,
    NavigateFolder(PathBuf),
    RefreshDirectory,
    OpenSettings,
    OpenShortcutsHelp,
    OpenAbout,
    EditsChanged,
}
