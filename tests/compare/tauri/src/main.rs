//! The smallest Tauri program: one window with the page that `web.mjs` made.
#![windows_subsystem = "windows"]

fn main() {
    tauri::Builder::default().run(tauri::generate_context!()).expect("the window");
}
