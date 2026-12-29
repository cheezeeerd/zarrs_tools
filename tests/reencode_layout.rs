use std::{num::NonZeroU64, sync::Arc};

use zarrs::{
    array::{data_type, ArrayBuilder, ArrayShardedExt},
    storage::store::MemoryStore,
};
use zarrs_tools::{get_array_builder_reencode, ZarrReencodingArgs};

#[test]
fn reencode_chunk_shape() -> anyhow::Result<()> {
    let store = Arc::new(MemoryStore::new());
    let input = ArrayBuilder::new(vec![11, 17], vec![3, 4], data_type::uint16(), 0u16)
        .build(store.clone(), "/input")?;
    let args = ZarrReencodingArgs {
        chunk_shape: Some(vec![0, 5]),
        ..Default::default()
    };
    for (shape, expected) in [
        (None, [11, 5]),
        (Some(vec![7, 12]), [7, 5]),
        (Some(vec![0, 12]), [1, 5]),
    ] {
        let output =
            get_array_builder_reencode(&args, &input, shape).build(store.clone(), "/output")?;
        assert_eq!(output.chunk_shape_usize(&[0, 0])?, expected);
    }
    Ok(())
}

#[test]
fn reencode_with_and_without_sharding() -> anyhow::Result<()> {
    let store = Arc::new(MemoryStore::new());
    let input = ArrayBuilder::new(vec![11, 17], vec![3, 4], data_type::uint16(), 0u16)
        .build(store.clone(), "/input")?;
    let args = ZarrReencodingArgs {
        shard_shape: Some(vec![6, 8]),
        ..Default::default()
    };
    let sharded =
        get_array_builder_reencode(&args, &input, None).build(store.clone(), "/sharded")?;
    assert_eq!(sharded.chunk_shape_usize(&[0, 0])?, [6, 8]);
    assert_eq!(
        sharded.subchunk_shape().unwrap(),
        [3, 4].map(|n| NonZeroU64::new(n).unwrap())
    );

    let args = ZarrReencodingArgs {
        ignore_input_sharding: true,
        ..Default::default()
    };
    let output = get_array_builder_reencode(&args, &sharded, None).build(store, "/output")?;
    assert!(!output.is_sharded());
    assert_eq!(output.chunk_shape_usize(&[0, 0])?, [3, 4]);
    Ok(())
}
