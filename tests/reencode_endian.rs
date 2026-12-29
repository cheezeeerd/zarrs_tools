use std::sync::Arc;

use zarrs::{
    array::{codec::BytesCodec, data_type, ArrayBuilder},
    storage::{store::MemoryStore, ReadableStorageTraits},
};
use zarrs_tools::{get_array_builder_reencode, ZarrReencodingArgs};

#[test]
fn widen_byte_input_without_endianness() -> anyhow::Result<()> {
    let input = ArrayBuilder::new(vec![4], vec![2], data_type::uint8(), 0u8)
        .array_to_bytes_codec(Arc::new(BytesCodec::new(None)))
        .build(Arc::new(MemoryStore::new()), "/input")?;
    for shard_shape in [None, Some(vec![4])] {
        let store = Arc::new(MemoryStore::new());
        let args = ZarrReencodingArgs {
            data_type: Some("uint16".parse().unwrap()),
            chunk_shape: Some(vec![2]),
            shard_shape,
            ..Default::default()
        };
        let output = get_array_builder_reencode(&args, &input, None).build(store, "/output")?;
        let values = vec![1u16, 2, 3, 4];
        output.store_array_subset(&output.subset_all(), &values)?;
        assert_eq!(
            output.retrieve_array_subset::<Vec<u16>>(&output.subset_all())?,
            values
        );
    }
    Ok(())
}

#[test]
fn preserve_explicit_byte_order() -> anyhow::Result<()> {
    for (codec, override_codec) in [
        (BytesCodec::big(), None),
        (
            BytesCodec::new(None),
            Some(r#"{"name":"bytes","configuration":{"endian":"big"}}"#.to_string()),
        ),
    ] {
        let store = Arc::new(MemoryStore::new());
        let input = ArrayBuilder::new(vec![1], vec![1], data_type::uint8(), 0u8)
            .array_to_bytes_codec(Arc::new(codec))
            .build(store.clone(), "/input")?;
        let args = ZarrReencodingArgs {
            data_type: Some("uint16".parse().unwrap()),
            array_to_bytes_codec: override_codec,
            ..Default::default()
        };
        let output =
            get_array_builder_reencode(&args, &input, None).build(store.clone(), "/output")?;
        output.store_chunk(&[0], &[0x0102u16])?;
        let bytes = store.get(&output.chunk_key(&[0]))?.unwrap();
        assert_eq!(bytes.as_ref(), [1, 2]);
    }
    Ok(())
}
