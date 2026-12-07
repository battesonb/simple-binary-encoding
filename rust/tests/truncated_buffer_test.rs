use examples_baseline::{
    car_codec::{CarDecoder, SBE_BLOCK_LENGTH},
    message_header_codec::{MessageHeaderDecoder, ENCODED_LENGTH},
    ReadBuf, SbeDecodeError, SbeDecodeResult,
};
use sbe_tests::{
    test_message_1_codec::TestMessage1Decoder, ReadBuf as TestReadBuf,
    SbeDecodeError as TestSbeDecodeError, SbeDecodeResult as TestSbeDecodeResult,
};

#[test]
fn message_header_returns_error_for_short_buffer() {
    let buffer = [0; ENCODED_LENGTH - 1];

    let buf = ReadBuf::new(&buffer);
    assert!(matches!(
        MessageHeaderDecoder::try_wrap(&buf, 0),
        Err(SbeDecodeError::BufferTooShort)
    ));
}

#[test]
fn fixed_block_returns_error_for_short_buffer() {
    assert!(matches!(
        CarDecoder::default().try_wrap(ReadBuf::new(&[]), 0, SBE_BLOCK_LENGTH, 0),
        Err(SbeDecodeError::BufferTooShort)
    ));
}

#[test]
fn fixed_block_rejects_declared_length_below_schema_minimum() {
    assert!(matches!(
        CarDecoder::default().try_wrap(ReadBuf::new(&[]), 0, 0, 0),
        Err(SbeDecodeError::InvalidBlockLength)
    ));
}

#[test]
fn older_version_accepts_its_fixed_block_length() {
    let buffer = [0; SBE_BLOCK_LENGTH as usize];

    assert!(examples_extension::car_codec::CarDecoder::default()
        .try_wrap(
            examples_extension::ReadBuf::new(&buffer),
            0,
            SBE_BLOCK_LENGTH,
            0,
        )
        .is_ok());
}

#[test]
fn group_header_returns_error_for_short_buffer() -> SbeDecodeResult<()> {
    let buffer = [0; SBE_BLOCK_LENGTH as usize];
    let mut decoder =
        CarDecoder::default().try_wrap(ReadBuf::new(&buffer), 0, SBE_BLOCK_LENGTH, 0)?;

    assert!(matches!(
        decoder.fuel_figures_decoder(),
        Err(SbeDecodeError::BufferTooShort)
    ));
    Ok(())
}

#[test]
fn group_rejects_declared_block_length_below_schema_minimum() -> SbeDecodeResult<()> {
    let mut buffer = [0; SBE_BLOCK_LENGTH as usize + 4];
    buffer[SBE_BLOCK_LENGTH as usize + 2] = 1;
    let mut decoder =
        CarDecoder::default().try_wrap(ReadBuf::new(&buffer), 0, SBE_BLOCK_LENGTH, 0)?;

    assert!(matches!(
        decoder.fuel_figures_decoder(),
        Err(SbeDecodeError::InvalidBlockLength)
    ));
    Ok(())
}

#[test]
fn group_entry_returns_error_for_short_buffer() -> SbeDecodeResult<()> {
    let mut buffer = [0; SBE_BLOCK_LENGTH as usize + 4];
    buffer[SBE_BLOCK_LENGTH as usize] = 6;
    buffer[SBE_BLOCK_LENGTH as usize + 2] = 1;

    let mut decoder =
        CarDecoder::default().try_wrap(ReadBuf::new(&buffer), 0, SBE_BLOCK_LENGTH, 0)?;
    let mut group = decoder.fuel_figures_decoder()?;

    assert!(matches!(
        group.advance(),
        Err(SbeDecodeError::BufferTooShort)
    ));
    Ok(())
}

#[test]
fn variable_data_prefix_returns_error_for_short_buffer() -> TestSbeDecodeResult<()> {
    let mut decoder = TestMessage1Decoder::default().try_wrap(TestReadBuf::new(&[]), 0, 0, 0)?;

    assert!(matches!(
        decoder.encrypted_new_password_decoder(),
        Err(TestSbeDecodeError::BufferTooShort)
    ));
    Ok(())
}

#[test]
fn variable_data_body_returns_error_for_short_buffer() -> TestSbeDecodeResult<()> {
    let buffer = [3, 1];
    let mut decoder =
        TestMessage1Decoder::default().try_wrap(TestReadBuf::new(&buffer), 0, 0, 0)?;

    assert!(matches!(
        decoder.encrypted_new_password_decoder(),
        Err(TestSbeDecodeError::BufferTooShort)
    ));
    Ok(())
}
