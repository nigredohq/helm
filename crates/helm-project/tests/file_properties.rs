//! T-202 acceptance tests, as properties: any bytes that decode as UTF-8
//! load and save back byte for byte (ED-7), and a save leaves no file
//! behind but its target (NF-8).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use helm_project::file;
use helm_text::{FileFormat, LineEndings};
use proptest::prelude::*;

/// The names in `dir`.
fn names(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .into_string()
                .expect("UTF-8 name")
        })
        .collect()
}

/// Text that leans on line breaks and non-ASCII characters, the parts a
/// save could get wrong.
fn text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("\n".to_owned()),
        Just("\r\n".to_owned()),
        Just("\r".to_owned()),
        Just("\u{FEFF}".to_owned()),
        Just("é".to_owned()),
        Just("中".to_owned()),
        Just("😀".to_owned()),
        "[a-z ]{1,8}",
        any::<char>().prop_map(String::from),
    ];
    prop::collection::vec(piece, 0..64).prop_map(|pieces| pieces.concat())
}

/// File bytes that decode as UTF-8: text, with or without a BOM. Raw bytes
/// that happen to decode are in the mix too.
fn utf8_bytes() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        (any::<bool>(), text()).prop_map(|(bom, text)| {
            FileFormat {
                bom,
                line_endings: LineEndings::count(&text),
            }
            .encode(&text)
        }),
        prop::collection::vec(any::<u8>(), 0..64)
            .prop_filter("decodes", |bytes| FileFormat::decode(bytes).is_ok()),
    ]
}

/// Names a test directory may already hold before the save.
fn others() -> impl Strategy<Value = BTreeSet<String>> {
    prop::collection::btree_set("[a-z]{1,6}\\.txt", 0..4)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn load_then_save_keeps_every_byte(bytes in utf8_bytes()) {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("file.txt");
        fs::write(&path, &bytes).expect("write fixture");

        let loaded = file::load(&path).expect("load");
        let written = file::save(&path, &loaded.text, loaded.format).expect("save");
        prop_assert_eq!(written, bytes.len());
        prop_assert_eq!(fs::read(&path).expect("read back"), bytes);
    }

    #[test]
    #[ignore = "T-202: not implemented yet"]
    fn a_save_leaves_only_its_target(
        others in others(),
        target_exists in any::<bool>(),
        bom in any::<bool>(),
        text in text(),
    ) {
        let dir = tempfile::tempdir().expect("temp dir");
        for name in &others {
            fs::write(dir.path().join(name), name).expect("write other file");
        }
        // `target.rs` can't clash with an other file's `.txt` name.
        let target = dir.path().join("target.rs");
        if target_exists {
            fs::write(&target, b"old contents\n").expect("write target");
        }
        let before = names(dir.path());

        let format = FileFormat { bom, line_endings: LineEndings::count(&text) };
        file::save(&target, &text, format).expect("save");

        let mut expected = before;
        expected.insert("target.rs".to_owned());
        prop_assert_eq!(names(dir.path()), expected);
        for name in &others {
            prop_assert_eq!(
                fs::read(dir.path().join(name)).expect("read other file"),
                name.as_bytes(),
                "other files are untouched"
            );
        }
        prop_assert_eq!(fs::read(&target).expect("read target"), format.encode(&text));
    }
}
