//! The macOS menu bar. Linux and Windows draw Scoria's own menus in the
//! window; macOS shows the frontmost app's menus at the top of the screen,
//! and an app that sets none leaves the bar with its name only. These are
//! the usual macOS menus, wired to the actions and command ids Scoria
//! already has, so each item shows the key its binding has.

use crate::editor;
use crate::workspace::{RunCommand, ToggleMode};
use crate::Quit;
use gpui::{App, Menu, MenuItem, OsAction};

fn command(name: &str, id: &str) -> MenuItem {
    MenuItem::action(name.to_string(), RunCommand { id: id.into() })
}

/// Sets the menu bar. Called once the key bindings are in place, so the
/// items show their shortcuts.
pub fn set(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: "Scoria".into(),
            items: vec![
                command("Settings...", "app:open-settings"),
                MenuItem::separator(),
                MenuItem::action("Quit Scoria", Quit),
            ],
            disabled: false,
        },
        Menu {
            name: "File".into(),
            items: vec![
                command("New Note", "file-explorer:new-file"),
                command("New Tab", "workspace:new-tab"),
                MenuItem::separator(),
                command("Close Tab", "workspace:close"),
                command("Close Window", "workspace:close-window"),
            ],
            disabled: false,
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::os_action("Undo", editor::Undo, OsAction::Undo),
                MenuItem::os_action("Redo", editor::Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Cut", editor::Cut, OsAction::Cut),
                MenuItem::os_action("Copy", editor::Copy, OsAction::Copy),
                MenuItem::os_action("Paste", editor::Paste, OsAction::Paste),
                MenuItem::os_action("Select All", editor::SelectAll, OsAction::SelectAll),
            ],
            disabled: false,
        },
        Menu {
            name: "View".into(),
            items: vec![MenuItem::action("Toggle Reading View", ToggleMode)],
            disabled: false,
        },
        Menu {
            name: "Help".into(),
            items: vec![command("Scoria Help", "app:open-help")],
            disabled: false,
        },
    ]);
}
