use std::sync::Arc;

use zarrs::{
    array::{data_type, ArrayBuilder, FillValue},
    storage::store::MemoryStore,
};
use zarrs_tools::{get_array_builder_reencode, type_dispatch, ZarrReencodingArgs};

#[test]
fn reencode_boolean_values_and_fill() -> anyhow::Result<()> {
    let store = Arc::new(MemoryStore::new());
    let input = ArrayBuilder::new(vec![8], vec![4], data_type::float32(), -0.5f32)
        .build(store.clone(), "/input")?;
    let subset = input.subset_all();
    input.store_chunk(&[0], &[0.0f32, -2.0, 256.0, -0.0])?;
    let args = ZarrReencodingArgs {
        data_type: Some("bool".parse().unwrap()),
        ..Default::default()
    };
    let mask = get_array_builder_reencode(&args, &input, None).build(store.clone(), "/mask")?;
    type_dispatch::retrieve_and_store_converting(&input, &mask, &subset)?;
    assert_eq!(mask.fill_value(), &FillValue::from(true));
    assert_eq!(
        mask.retrieve_array_subset::<Vec<bool>>(&subset)?,
        [false, true, true, false, true, true, true, true]
    );

    let args = ZarrReencodingArgs {
        data_type: Some("uint16".parse().unwrap()),
        ..Default::default()
    };
    let output = get_array_builder_reencode(&args, &mask, None).build(store, "/output")?;
    type_dispatch::retrieve_and_store_converting(&mask, &output, &subset)?;
    assert_eq!(output.fill_value(), &FillValue::from(1u16));
    assert_eq!(
        output.retrieve_array_subset::<Vec<u16>>(&subset)?,
        [0, 1, 1, 0, 1, 1, 1, 1]
    );
    Ok(())
}

#[test]
fn convert_boolean_ndarray() -> anyhow::Result<()> {
    let array = ArrayBuilder::new(
        vec![2, 2],
        vec![1, 2],
        data_type::bool(),
        FillValue::from(false),
    )
    .build(Arc::new(MemoryStore::new()), "/")?;
    let subset = array.subset_all();
    let input = ndarray::array![[0i32, 256], [-1, 0]].into_dyn();
    type_dispatch::store_ndarray_from(&array, &subset, input)?;
    let (actual, _) = type_dispatch::retrieve_ndarray_as::<f32, _>(&array, &subset)?;
    assert_eq!(
        actual,
        ndarray::array![[0.0f32, 1.0], [1.0, 0.0]].into_dyn()
    );
    Ok(())
}
