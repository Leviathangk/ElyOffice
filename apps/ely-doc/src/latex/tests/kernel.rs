//! What the kernel makes of every formula the tables give.

use ely_lok::{Doc, Worker};

use super::{samples, starmath};

const BLANK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
 xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
 <office:body><office:text><text:p/></office:text></office:body>
</office:document>"#;

/// The page's top part, in twips and pixels.
const TOP: ((i32, i32, i32, i32), (u32, u32)) = ((0, 0, 9600, 4800), (1920, 960));

fn blank(dir: &std::path::Path) -> Option<(Worker, Doc)> {
    let install = ely_lok::test_install()?;
    let mut worker = Worker::spawn(&install, &dir.join("profile")).expect("the worker");
    let source = dir.join("blank.fodt");
    std::fs::write(&source, BLANK).expect("the sample writes");
    let doc = worker
        .load(&ely_lok::file_url(&source))
        .expect("the sample loads");
    Some((worker, doc))
}

/// The dark and red pixels; an error is red.
fn ink(worker: &mut Worker, doc: &Doc) -> (usize, usize) {
    let tile = doc.paint_tile(worker, TOP.0, TOP.1).expect("a tile");
    let pixels = tile.pixels.as_chunks::<4>().0;
    let dark = |px: &&[u8; 4]| px[..3].iter().all(|part| *part < 100);
    let red = |px: &&[u8; 4]| px[2] > 120 && px[0] < 64 && px[1] < 64;
    (
        pixels.iter().filter(dark).count(),
        pixels.iter().filter(red).count(),
    )
}

/// The tables' formulas draw with no error's red mark.
#[test]
fn every_command_of_the_tables_draws() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    let (empty, _) = ink(&mut worker, &doc);
    let mut put = |formula: &str, index: &str| {
        worker
            .run(&doc, "text.formula", &[formula, "", index])
            .unwrap_or_else(|error| panic!("{formula}: {error}"));
        ink(&mut worker, &doc)
    };
    assert_eq!(put("a", "").1, 0, "a plain letter has no red");
    let mut wrong = Vec::new();
    for latex in samples() {
        let star = starmath(&latex).expect("the tables translate");
        // Each follows a broken one, whose mark must go.
        assert!(put("a over", "1").1 > 0, "a broken formula has red");
        let (dark, red) = put(&star, "1");
        if red > 0 || dark <= empty {
            wrong.push(format!("{latex} as {star}: {dark} dark, {red} red"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The kernel spells no word out as a name.
#[test]
fn every_word_of_the_tables_is_the_kernels() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let Some((mut worker, doc)) = blank(dir.path()) else {
        return;
    };
    let mut stars = vec!["a plusminuss b".to_string()];
    stars.extend((samples().iter()).map(|latex| starmath(latex).expect("it translates")));
    for star in &stars {
        worker
            .run(&doc, "text.formula", &[star, "", ""])
            .unwrap_or_else(|error| panic!("{star}: {error}"));
    }
    let out = dir.path().join("out.fodt");
    doc.save_as(&mut worker, &ely_lok::file_url(&out), "fodt")
        .expect("the save works");
    let xml = std::fs::read_to_string(&out).expect("the save reads");
    let saved: Vec<&str> = xml.split("<draw:object>").skip(1).collect();
    assert_eq!(saved.len(), stars.len(), "each formula is saved");
    // The kernel slants only names longer than one letter so.
    let named = |math: &str| math.contains("<mi mathvariant=\"italic\"");
    assert!(named(saved[0]), "an unknown word is a name: {}", saved[0]);
    let wrong: Vec<&String> = (stars.iter().zip(&saved).skip(1))
        .filter(|(_, math)| named(math))
        .map(|(star, _)| star)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
