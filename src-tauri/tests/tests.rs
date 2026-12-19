use file_organizer_lib::ops::move_item;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "file-organizer-test-{}-{}",
        name,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn moves_file_and_creates_parents() {
    let dir = temp_dir("file");
    let src = dir.join("a.txt");
    fs::write(&src, "hi").unwrap();
    let dst = dir.join("sub/deeper/b.txt");

    move_item(&src, &dst).unwrap();

    assert!(!src.exists());
    assert_eq!(fs::read_to_string(&dst).unwrap(), "hi");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn moves_folder_with_contents() {
    let dir = temp_dir("folder");
    let src = dir.join("src");
    fs::create_dir_all(src.join("inner")).unwrap();
    fs::write(src.join("inner/f.txt"), "x").unwrap();
    let dst = dir.join("dst");

    move_item(&src, &dst).unwrap();

    assert!(!src.exists());
    assert_eq!(fs::read_to_string(dst.join("inner/f.txt")).unwrap(), "x");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn refuses_to_overwrite() {
    let dir = temp_dir("overwrite");
    let src = dir.join("a.txt");
    let dst = dir.join("b.txt");
    fs::write(&src, "a").unwrap();
    fs::write(&dst, "b").unwrap();

    let err = move_item(&src, &dst).unwrap_err();

    assert_eq!(err.kind(), ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&src).unwrap(), "a");
    assert_eq!(fs::read_to_string(&dst).unwrap(), "b");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn refuses_to_move_folder_into_itself() {
    let dir = temp_dir("self");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();

    let err = move_item(&src, &src.join("child")).unwrap_err();

    assert_eq!(err.kind(), ErrorKind::InvalidInput);
    assert!(src.exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn missing_source_is_an_error() {
    let dir = temp_dir("missing");
    let err = move_item(&dir.join("nope"), &dir.join("dst")).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::NotFound);
    fs::remove_dir_all(&dir).unwrap();
}

// Symlink tests are disabled: creating symlinks on Windows needs Developer Mode or admin rights.
// Remove the leading `// ` from the block below to re-enable them.
//
// // ---- Symbolic link tests ----
//
// /// Creates a directory symlink `link` -> `target`.
// /// Returns false if the OS refuses (e.g. Windows without Developer Mode), so tests can skip.
// fn make_dir_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
//     #[cfg(unix)]
//     let res = std::os::unix::fs::symlink(target, link);
//     #[cfg(windows)]
//     let res = std::os::windows::fs::symlink_dir(target, link);
//     match res {
//         Ok(()) => true,
//         Err(e) => {
//             eprintln!("skipping: cannot create symlink: {e}");
//             false
//         }
//     }
// }
//
// fn is_symlink(p: &std::path::Path) -> bool {
//     fs::symlink_metadata(p).map(|m| m.file_type().is_symlink()).unwrap_or(false)
// }
//
// #[test]
// fn moving_a_folder_symlink_moves_the_link_not_the_target() {
//     let dir = temp_dir("link-move");
//     let target = dir.join("target");
//     fs::create_dir_all(&target).unwrap();
//     fs::write(target.join("f.txt"), "x").unwrap();
//     let link = dir.join("link");
//     if !make_dir_symlink(&target, &link) {
//         fs::remove_dir_all(&dir).unwrap();
//         return;
//     }
//     let dst = dir.join("moved/link");
//
//     move_item(&link, &dst).unwrap();
//
//     assert!(fs::symlink_metadata(&link).is_err(), "old link should be gone");
//     assert!(is_symlink(&dst), "destination should still be a symlink");
//     assert_eq!(fs::read_to_string(target.join("f.txt")).unwrap(), "x");
//     fs::remove_dir_all(&dir).unwrap();
// }
//
// #[test]
// fn folder_containing_a_symlink_keeps_the_link() {
//     let dir = temp_dir("link-inside");
//     let outside = dir.join("outside");
//     fs::create_dir_all(&outside).unwrap();
//     fs::write(outside.join("keep.txt"), "keep").unwrap();
//     let src = dir.join("src");
//     fs::create_dir_all(&src).unwrap();
//     if !make_dir_symlink(&outside, &src.join("link")) {
//         fs::remove_dir_all(&dir).unwrap();
//         return;
//     }
//     let dst = dir.join("dst");
//
//     move_item(&src, &dst).unwrap();
//
//     assert!(!src.exists());
//     assert!(is_symlink(&dst.join("link")));
//     assert_eq!(fs::read_to_string(outside.join("keep.txt")).unwrap(), "keep");
//     fs::remove_dir_all(&dir).unwrap();
// }
//
// #[test]
// fn dangling_symlink_can_be_moved() {
//     let dir = temp_dir("link-dangling");
//     let link = dir.join("link");
//     if !make_dir_symlink(&dir.join("does-not-exist"), &link) {
//         fs::remove_dir_all(&dir).unwrap();
//         return;
//     }
//     let dst = dir.join("link2");
//
//     move_item(&link, &dst).unwrap();
//
//     assert!(fs::symlink_metadata(&link).is_err());
//     assert!(is_symlink(&dst));
//     fs::remove_dir_all(&dir).unwrap();
// }
//
// #[test]
// fn existing_symlink_at_destination_counts_as_existing() {
//     let dir = temp_dir("link-dst-exists");
//     let target = dir.join("target");
//     fs::create_dir_all(&target).unwrap();
//     let src = dir.join("a.txt");
//     fs::write(&src, "a").unwrap();
//     let dst = dir.join("link");
//     if !make_dir_symlink(&target, &dst) {
//         fs::remove_dir_all(&dir).unwrap();
//         return;
//     }
//
//     let err = move_item(&src, &dst).unwrap_err();
//
//     assert_eq!(err.kind(), ErrorKind::AlreadyExists);
//     assert!(src.exists());
//     fs::remove_dir_all(&dir).unwrap();
// }
//
// #[test]
// fn refuses_to_move_folder_into_itself_through_a_symlink() {
//     let dir = temp_dir("link-self");
//     let src = dir.join("src");
//     fs::create_dir_all(&src).unwrap();
//     let link = dir.join("link");
//     if !make_dir_symlink(&src, &link) {
//         fs::remove_dir_all(&dir).unwrap();
//         return;
//     }
//
//     // link/child resolves to src/child, which is inside src.
//     let err = move_item(&src, &link.join("child")).unwrap_err();
//
//     assert_eq!(err.kind(), ErrorKind::InvalidInput);
//     assert!(src.exists());
//     fs::remove_dir_all(&dir).unwrap();
// }
//