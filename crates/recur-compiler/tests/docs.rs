//! What the tutorial tells people to copy must work, page after page.
use recur_compiler::compile;
use std::path::Path;

/// The code blocks of a page in one language.
fn blocks(page: &str, language: &str) -> Vec<String> {
    page.split(&format!("\n```{language}\n")).skip(1).map(|b| b.split("\n```").next().unwrap().to_string() + "\n").collect()
}

#[test]
fn the_tutorial_compiles_after_every_page() {
    follow("tutorial");
}

#[test]
fn the_thai_tutorial_compiles_after_every_page() {
    follow("th/tutorial");
}

fn follow(tutorial: &str) {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs").join(tutorial);
    let mut pages: Vec<_> = std::fs::read_dir(docs).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "md")).collect();
    pages.sort();
    assert_eq!(pages.len(), 5);
    let dir = std::env::temp_dir().join(format!("recur-docs-{}-{}", tutorial.replace('/', "-"), std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let (mut app, mut css, mut json) = (String::new(), String::new(), String::new());
    for p in pages {
        let page = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
        // Whole files replace the one before. Styles are added at the end.
        if let Some(a) = blocks(&page, "tsx").into_iter().find(|b| b.contains("export default function App")) {
            app = a;
        }
        css += &blocks(&page, "css").concat();
        if let Some(j) = blocks(&page, "json").pop() {
            json = j;
        }
        std::fs::write(dir.join("src/App.tsx"), &app).unwrap();
        std::fs::write(dir.join("src/app.css"), &css).unwrap();
        std::fs::write(dir.join("recur.json"), &json).unwrap();
        let said = match compile(&dir) { Ok(o) => o.warnings, Err(f) => f.diags };
        assert!(said.is_empty(), "{}: {}", p.display(), said[0].message);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
