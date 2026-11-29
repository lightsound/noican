//! See docs/adr/0003-coreaudio-transport.md#split-cushion-experiment.

use std::ops::RangeInclusive;

use crate::WORKER_BLOCK_SAMPLES;

pub(crate) const VARIABLE: &str = "NOICAN_SPLIT_CUSHION_MS";

pub(crate) const SHIPPED_SAMPLES: usize = 2_400;

pub(crate) const ENGINE_RATE_SAMPLES: usize = 1_680;

pub(crate) const MEASURED_FRAMES: usize = 512;

const ENGINE_RATE: usize = 48_000;

const MILLISECONDS: RangeInclusive<usize> = 1..=500;

pub(crate) fn shipped(
    capture_rate: u32,
    capture_frames: Option<usize>,
    render_frames: Option<usize>,
) -> usize {
    let measured = |frames: Option<usize>| frames.is_some_and(|frames| frames <= MEASURED_FRAMES);
    if usize::try_from(capture_rate) == Ok(ENGINE_RATE)
        && measured(capture_frames)
        && measured(render_frames)
    {
        ENGINE_RATE_SAMPLES
    } else {
        SHIPPED_SAMPLES
    }
}

pub(crate) fn requested(value: Option<&str>) -> Result<Option<usize>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    value
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|milliseconds| MILLISECONDS.contains(milliseconds))
        .map(|milliseconds| Some(milliseconds * ENGINE_RATE / 1_000))
        .ok_or_else(|| {
            format!(
                "{VARIABLE} must be a whole number of milliseconds from {} to {}, got {value:?}",
                MILLISECONDS.start(),
                MILLISECONDS.end()
            )
        })
}

pub(crate) fn phase_estimate(
    capture_rate: u32,
    capture_frames: usize,
    render_frames: usize,
) -> usize {
    let capture_rate = usize::try_from(capture_rate).unwrap_or(usize::MAX).max(1);
    let burst = capture_frames
        .saturating_mul(ENGINE_RATE)
        .div_ceil(capture_rate);
    burst
        .saturating_add(render_frames)
        .saturating_add(WORKER_BLOCK_SAMPLES)
}

pub(crate) fn describe(
    cushion: usize,
    capture_rate: u32,
    capture_frames: Option<usize>,
    render_frames: Option<usize>,
) -> String {
    let frames = |frames: Option<usize>| {
        frames.map_or_else(
            || "unreadable".to_owned(),
            |frames| format!("{frames} frames"),
        )
    };
    let estimate = capture_frames.zip(render_frames).map_or_else(
        || "unknown".to_owned(),
        |(capture, render)| format!("{} samples", phase_estimate(capture_rate, capture, render)),
    );
    format!(
        "cushion {cushion} samples, capture buffer {}, render buffer {}, phase estimate {estimate}",
        frames(capture_frames),
        frames(render_frames)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unset_variable_leaves_the_choice_to_the_shipped_rule() {
        assert_eq!(requested(None), Ok(None));
    }

    #[test]
    fn the_smaller_cushion_ships_only_for_the_measured_configuration() {
        assert_eq!(shipped(48_000, Some(512), Some(512)), ENGINE_RATE_SAMPLES);
        assert_eq!(shipped(48_000, Some(128), Some(256)), ENGINE_RATE_SAMPLES);
        for rate in [16_000, 24_000, 44_100, 96_000] {
            assert_eq!(
                shipped(rate, Some(512), Some(512)),
                SHIPPED_SAMPLES,
                "{rate}"
            );
        }
        for (capture, render) in [
            (Some(2_048), Some(512)),
            (Some(512), Some(1_024)),
            (None, Some(512)),
            (Some(512), None),
        ] {
            assert_eq!(
                shipped(48_000, capture, render),
                SHIPPED_SAMPLES,
                "{capture:?} {render:?}"
            );
        }
    }

    #[test]
    fn a_millisecond_count_becomes_engine_samples() {
        assert_eq!(requested(Some("35")), Ok(Some(1_680)));
        assert_eq!(requested(Some(" 50 ")), Ok(Some(SHIPPED_SAMPLES)));
        assert_eq!(requested(Some("1")), Ok(Some(48)));
        assert_eq!(requested(Some("500")), Ok(Some(24_000)));
    }

    #[test]
    fn anything_else_is_refused_by_name() {
        for value in ["", "0", "501", "-5", "35.5", "35ms", "on"] {
            let error = requested(Some(value)).expect_err(value);
            assert!(error.contains(VARIABLE), "{error}");
            assert!(error.contains(&format!("{value:?}")), "{error}");
        }
    }

    #[test]
    fn the_estimate_adds_one_burst_one_render_and_one_block() {
        assert_eq!(phase_estimate(48_000, 512, 512), 1_504);
        assert_eq!(phase_estimate(48_000, 128, 128), 736);
        assert_eq!(phase_estimate(44_100, 512, 512), 1_550);
        assert_eq!(phase_estimate(16_000, 512, 512), 2_528);
    }

    #[test]
    fn the_description_names_what_could_not_be_read() {
        assert_eq!(
            describe(2_400, 16_000, Some(512), Some(512)),
            "cushion 2400 samples, capture buffer 512 frames, render buffer 512 frames, \
             phase estimate 2528 samples"
        );
        assert_eq!(
            describe(1_680, 48_000, None, Some(256)),
            "cushion 1680 samples, capture buffer unreadable, render buffer 256 frames, \
             phase estimate unknown"
        );
    }
}
