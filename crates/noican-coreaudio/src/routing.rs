//! See docs/adr/0003-coreaudio-transport.md#split-transport-render-format.

use crate::CoreAudioError;

/// See docs/adr/0003-coreaudio-transport.md#split-transport-render-format.
///
/// # Errors
///
/// Returns [`CoreAudioError::OutputRouting`] when the device reports no
/// output channels: a virtual output without output channels cannot
/// receive audio, and guessing a width (the old constant 2) would either
/// be refused by AUHAL or misdescribe the device — the transport refuses
/// to start instead.
pub fn split_render_channels(device_output_channels: u32) -> Result<u32, CoreAudioError> {
    if device_output_channels == 0 {
        return Err(CoreAudioError::OutputRouting(
            "the virtual output device reports no output channels (split transport)".to_owned(),
        ));
    }
    Ok(device_output_channels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_render_format_follows_the_virtual_output_width() {
        assert_eq!(split_render_channels(2).expect("stereo"), 2);
        assert_eq!(split_render_channels(1).expect("mono"), 1);
        assert_eq!(split_render_channels(16).expect("wide"), 16);
    }

    #[test]
    fn split_render_format_refuses_a_channelless_virtual_output() {
        let error = split_render_channels(0).expect_err("must refuse");
        assert!(
            matches!(error, CoreAudioError::OutputRouting(_)),
            "unexpected error kind: {error:?}"
        );
        let message = error.to_string();
        assert!(
            message.starts_with("virtual output routing failed")
                && message.contains("no output channels")
                && message.contains("split transport"),
            "unhelpful message: {message}"
        );
    }
}
