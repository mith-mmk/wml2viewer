use super::{FilesystemFunction, FunctionParams, call_function};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_test_dir() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("wml2viewer-filefn-{unique}"))
}

#[test]
fn move_without_destination_returns_error() {
    let root = temp_test_dir();
    std::fs::create_dir_all(&root).expect("test dir should be created");
    let src = root.join("a.png");
    std::fs::write(&src, b"abc").expect("source should be written");

    let result = call_function(
        &src,
        FilesystemFunction::MoveFile,
        FunctionParams::default(),
    );
    assert!(result.is_err());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn rename_rejects_extension_change() {
    let root = temp_test_dir();
    std::fs::create_dir_all(&root).expect("test dir should be created");
    let src = root.join("a.png");
    std::fs::write(&src, b"abc").expect("source should be written");

    let result = call_function(
        &src,
        FilesystemFunction::RenameFile,
        FunctionParams {
            rename_to: Some("b.jpg".to_string()),
            ..FunctionParams::default()
        },
    );
    assert!(result.is_err());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn copy_and_move_and_rename_succeed() {
    let root = temp_test_dir();
    let dst_dir = root.join("dst");
    std::fs::create_dir_all(&root).expect("test dir should be created");
    let src = root.join("a.png");
    std::fs::write(&src, b"abc").expect("source should be written");

    let copy_res = call_function(
        &src,
        FilesystemFunction::CopyFile,
        FunctionParams {
            destination_path: Some(dst_dir.clone()),
            ..FunctionParams::default()
        },
    );
    assert!(copy_res.is_ok(), "copy failed: {copy_res:?}");
    let copied = dst_dir.join("a.png");
    assert!(src.exists());
    assert_eq!(std::fs::read(&copied).unwrap(), b"abc");

    let rename_res = call_function(
        &copied,
        FilesystemFunction::RenameFile,
        FunctionParams {
            rename_to: Some("b.png".to_string()),
            ..FunctionParams::default()
        },
    );
    assert!(rename_res.is_ok(), "rename failed: {rename_res:?}");
    let renamed = dst_dir.join("b.png");
    assert!(!copied.exists());
    assert!(renamed.exists());

    let move_dst = root.join("moved");
    let move_res = call_function(
        &renamed,
        FilesystemFunction::MoveFile,
        FunctionParams {
            destination_path: Some(move_dst.clone()),
            ..FunctionParams::default()
        },
    );
    assert!(move_res.is_ok(), "move failed: {move_res:?}");
    assert!(!renamed.exists());
    assert!(move_dst.join("b.png").exists());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn missing_file_and_directory_target_return_error() {
    let root = temp_test_dir();
    std::fs::create_dir_all(&root).expect("test dir should be created");

    let missing = root.join("missing.png");
    let missing_err = call_function(
        &missing,
        FilesystemFunction::DeleteFile,
        FunctionParams::default(),
    )
    .expect_err("missing target should fail");
    assert!(missing_err.contains("target does not exist"));

    let dir_err = call_function(
        &root,
        FilesystemFunction::DeleteFile,
        FunctionParams::default(),
    )
    .expect_err("directory target should fail");
    assert!(dir_err.contains("target is not a regular file"));

    let _ = std::fs::remove_dir_all(&root);
}
