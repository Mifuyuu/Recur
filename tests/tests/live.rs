//! `recur dev` reads the tables that the compiler writes by itself. They have to be what Rust makes of them.
#![cfg(feature = "live")]
use recur_tests::*;

#[test]
fn styles_and_drawings_are_the_same_as_in_a_built_program() {
    for (app, dir) in FOLDERS {
        let live = as_run(app);
        assert_eq!(format!("{:?}", live.sheet.rules), format!("{:?}", app.sheet.rules), "{dir}");
        assert_eq!(live.sheet.class_names, app.sheet.class_names, "{dir}");
        assert_eq!((live.sheet.outer_states, live.sheet.media), (app.sheet.outer_states, app.sheet.media), "{dir}");
        assert_eq!(format!("{:?}", live.drawings), format!("{:?}", app.drawings), "{dir}");
        let of = |a: &recur_runtime::App| (a.title, a.width, a.height, a.image_memory, a.id, a.permissions, a.file_limit, a.network_limit, a.encrypt_files, a.fonts.len(), a.images.iter().map(|i| (i.name, i.width, i.height, i.turn, i.data.len())).collect::<Vec<_>>());
        assert_eq!(of(live), of(app), "{dir}");
    }
}
