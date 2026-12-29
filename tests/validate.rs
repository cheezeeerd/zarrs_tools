#![cfg(feature = "validate")]

use std::{process::Command, sync::Arc};

use zarrs::{
    array::{data_type, ArrayBuilder},
    filesystem::FilesystemStore,
};

#[test]
fn compare_only_values_inside_the_array() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let store = Arc::new(FilesystemStore::new(dir.path())?);
    let first = ArrayBuilder::new(vec![3], vec![4], data_type::uint8(), 0u8)
        .build(store.clone(), "/first")?;
    let second =
        ArrayBuilder::new(vec![3], vec![3], data_type::uint8(), 0u8).build(store, "/second")?;
    first.store_metadata()?;
    second.store_metadata()?;
    first.store_chunk(&[0], vec![1u8, 2, 3, 99])?;

    for last in [3u8, 4] {
        second.store_chunk(&[0], vec![1u8, 2, last])?;
        for inputs in [["first", "second"], ["second", "first"]] {
            let result = Command::new(env!("CARGO_BIN_EXE_zarrs_validate"))
                .current_dir(dir.path())
                .args(inputs)
                .output()?;
            let stderr = String::from_utf8_lossy(&result.stderr);
            if last == 3 {
                assert!(result.status.success(), "{stderr}");
            } else {
                assert_eq!(result.status.code(), Some(1));
                assert!(
                    stderr.contains("Data differs in region: [0..3]"),
                    "{stderr}"
                );
            }
        }
    }
    Ok(())
}
