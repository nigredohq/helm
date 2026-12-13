//! T-202 acceptance tests: loading a file and saving it back leaves every
//! byte unchanged (ED-7), a new line typed with `FileFormat::newline` is
//! saved in the file's style, and a save to a new path creates it.

use std::fs;
use std::path::Path;

use helm_project::file::{self, Loaded};
use helm_text::{FileFormat, LineEnding, LineEndings};

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// Writes `bytes` to a file in a new temp directory, loads it, checks the
/// loaded text and BOM flag, saves it back, and checks the file holds
/// `bytes` again and `save` returned their length.
#[track_caller]
fn assert_round_trip(bytes: &[u8], text: &str, bom: bool) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, bytes).expect("write fixture");

    let loaded = file::load(&path).expect("load");
    assert_eq!(loaded.text, text, "loaded text");
    assert_eq!(loaded.format.bom, bom, "bom");
    assert_eq!(
        loaded.format.line_endings,
        LineEndings::count(text),
        "line endings"
    );

    let written = file::save(&path, &loaded.text, loaded.format).expect("save");
    assert_eq!(written, bytes.len(), "bytes written");
    assert_eq!(fs::read(&path).expect("read back"), bytes, "bytes on disk");
}

/// `bytes` with and without a BOM in front both round-trip.
#[track_caller]
fn assert_round_trip_both(text: &str) {
    assert_round_trip(text.as_bytes(), text, false);
    assert_round_trip(&[BOM, text.as_bytes()].concat(), text, true);
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn empty_file() {
    assert_round_trip_both("");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn bom_only() {
    assert_round_trip(BOM, "", true);
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn lf() {
    assert_round_trip_both("fn main() {\n    let x = 1;\n}\n");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn crlf() {
    assert_round_trip_both("fn main() {\r\n    let x = 1;\r\n}\r\n");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn lone_cr() {
    assert_round_trip_both("fn main() {\r    let x = 1;\r}\r");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn mixed_endings() {
    assert_round_trip_both("a\nb\r\nc\rd\n\r\n\r\re");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn no_final_newline() {
    assert_round_trip_both("one\ntwo");
    assert_round_trip_both("one\r\ntwo");
    assert_round_trip_both("one\rtwo");
    assert_round_trip_both("single line");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn non_ascii_text() {
    assert_round_trip_both("café\n中文\r\n😀 done\rmixed é 中 😀");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn a_second_bom_stays_in_the_text() {
    // Only the first BOM is the file's. A second one is U+FEFF in the text.
    let bytes = [BOM, BOM, b"x\n"].concat();
    assert_round_trip(&bytes, "\u{FEFF}x\n", true);
}

/// Loads a file, appends a line using the format's newline, saves, and
/// checks the bytes on disk.
#[track_caller]
fn assert_edit_saved(before: &[u8], newline: LineEnding, after: &[u8]) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, before).expect("write fixture");

    let Loaded { mut text, format } = file::load(&path).expect("load");
    assert_eq!(format.newline(), newline, "newline");
    text.push_str("added");
    text.push_str(format.newline().as_str());

    let written = file::save(&path, &text, format).expect("save");
    assert_eq!(written, after.len(), "bytes written");
    assert_eq!(fs::read(&path).expect("read back"), after, "bytes on disk");
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn an_edit_with_the_files_newline_is_saved_in_its_style() {
    assert_edit_saved(b"a\nb\n", LineEnding::Lf, b"a\nb\nadded\n");
    assert_edit_saved(b"a\r\nb\r\n", LineEnding::Crlf, b"a\r\nb\r\nadded\r\n");
    assert_edit_saved(b"a\rb\r", LineEnding::Cr, b"a\rb\radded\r");
    // The BOM stays, and the most common line break wins.
    assert_edit_saved(
        b"\xEF\xBB\xBFa\r\nb\r\nc\n",
        LineEnding::Crlf,
        b"\xEF\xBB\xBFa\r\nb\r\nc\nadded\r\n",
    );
    // A file with no line breaks gets LF.
    assert_edit_saved(b"a", LineEnding::Lf, b"aadded\n");
}

/// Saves `text` with `format` to a path that doesn't exist yet, and checks
/// the file is created with the encoded bytes.
#[track_caller]
fn assert_created(dir: &Path, name: &str, text: &str, format: FileFormat, expected: &[u8]) {
    let path = dir.join(name);
    assert!(!path.exists(), "{name} must not exist before the save");
    let written = file::save(&path, text, format).expect("save to a new path");
    assert_eq!(written, expected.len(), "bytes written");
    assert_eq!(fs::read(&path).expect("read new file"), expected);
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn a_save_to_a_new_path_creates_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    assert_created(
        dir.path(),
        "new.rs",
        "fn main() {}\n",
        FileFormat::default(),
        b"fn main() {}\n",
    );
    let bom = FileFormat {
        bom: true,
        ..FileFormat::default()
    };
    assert_created(dir.path(), "bom.txt", "x\r\n", bom, b"\xEF\xBB\xBFx\r\n");
    assert_created(dir.path(), "empty.txt", "", FileFormat::default(), b"");

    // The new file loads back as the same text and format.
    let loaded = file::load(&dir.path().join("bom.txt")).expect("load");
    assert_eq!(loaded.text, "x\r\n");
    assert!(loaded.format.bom);
}

#[test]
#[ignore = "T-202: not implemented yet"]
fn a_save_replaces_a_longer_file() {
    // The new contents replace the old ones in full, with no tail left over.
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("file.txt");
    fs::write(&path, "a much longer old text\n".repeat(100)).expect("write fixture");
    let written = file::save(&path, "short\n", FileFormat::default()).expect("save");
    assert_eq!(written, 6);
    assert_eq!(fs::read(&path).expect("read back"), b"short\n");
}
