use gpui_kit::{App, KeyBinding};

#[cfg(target_os = "macos")]
macro_rules! primary {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! primary {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

gpui_kit::actions!(
    shipapp,
    [
        UndoAction,
        RedoAction,
        SaveAction,
        SaveAsAction,
        OpenAction,
        NewAction,
        ExportAction,
        AddSlideAction,
        DuplicateSlideAction,
        PrevSlideAction,
        NextSlideAction,
        TabScreenshotsAction,
        TabFeatureGraphicAction,
        TabAppIconAction,
        TabExportAction,
        TabAiStudioAction,
        TabMcpAction,
        TabProjectsAction,
        ZoomInAction,
        ZoomOutAction,
        ZoomResetAction,
        ToggleStorefrontAction,
        ToggleThemeAction,
        ToggleLangAction,
    ]
);

pub fn build_keybindings() -> Vec<KeyBinding> {
    let ctx = Some("ShipApp");
    vec![
        KeyBinding::new(primary!("z"), UndoAction, ctx),
        KeyBinding::new(primary!("shift-z"), RedoAction, ctx),
        KeyBinding::new(primary!("y"), RedoAction, ctx),
        KeyBinding::new(primary!("s"), SaveAction, ctx),
        KeyBinding::new(primary!("shift-s"), SaveAsAction, ctx),
        KeyBinding::new(primary!("o"), OpenAction, ctx),
        KeyBinding::new(primary!("e"), ExportAction, ctx),
        KeyBinding::new(primary!("n"), AddSlideAction, ctx),
        KeyBinding::new(primary!("d"), DuplicateSlideAction, ctx),
        KeyBinding::new(primary!("1"), TabScreenshotsAction, ctx),
        KeyBinding::new(primary!("2"), TabFeatureGraphicAction, ctx),
        KeyBinding::new(primary!("3"), TabAppIconAction, ctx),
        KeyBinding::new(primary!("4"), TabExportAction, ctx),
        KeyBinding::new(primary!("5"), TabAiStudioAction, ctx),
        KeyBinding::new(primary!("6"), TabMcpAction, ctx),
        KeyBinding::new(primary!("7"), TabProjectsAction, ctx),
        KeyBinding::new(primary!("="), ZoomInAction, ctx),
        KeyBinding::new(primary!("-"), ZoomOutAction, ctx),
        KeyBinding::new(primary!("0"), ZoomResetAction, ctx),
    ]
}

pub fn bind_shortcuts(cx: &mut App) {
    cx.bind_keys(build_keybindings());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_keybindings_parse_without_panic() {
        assert_eq!(build_keybindings().len(), 19);
    }
}
