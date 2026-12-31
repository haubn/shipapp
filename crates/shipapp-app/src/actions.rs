use gpui_kit::{App, KeyBinding};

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
        ZoomInAction,
        ZoomOutAction,
        ZoomResetAction,
        ToggleStorefrontAction,
        ToggleThemeAction,
        ToggleLangAction,
    ]
);

pub fn bind_shortcuts(cx: &mut App) {
    let ctx = Some("ShipApp");
    cx.bind_keys([
        KeyBinding::new("secondary-z", UndoAction, ctx),
        KeyBinding::new("secondary-shift-z", RedoAction, ctx),
        KeyBinding::new("secondary-y", RedoAction, ctx),
        KeyBinding::new("secondary-s", SaveAction, ctx),
        KeyBinding::new("secondary-shift-s", SaveAsAction, ctx),
        KeyBinding::new("secondary-o", OpenAction, ctx),
        KeyBinding::new("secondary-e", ExportAction, ctx),
        KeyBinding::new("secondary-n", AddSlideAction, ctx),
        KeyBinding::new("secondary-d", DuplicateSlideAction, ctx),
        KeyBinding::new("secondary-1", TabScreenshotsAction, ctx),
        KeyBinding::new("secondary-2", TabFeatureGraphicAction, ctx),
        KeyBinding::new("secondary-3", TabAppIconAction, ctx),
        KeyBinding::new("secondary-4", TabExportAction, ctx),
        KeyBinding::new("secondary-=", ZoomInAction, ctx),
        KeyBinding::new("secondary--", ZoomOutAction, ctx),
        KeyBinding::new("secondary-0", ZoomResetAction, ctx),
    ]);
}
