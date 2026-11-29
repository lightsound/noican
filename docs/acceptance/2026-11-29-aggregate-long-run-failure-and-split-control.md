# Result record — aggregate transport fails in a long run; split transport control, 2026-11-28 and 2026-11-29

Four measured long runs on the owner's Mac, made after the owner
reported that the processed voice had several times turned "robotic"
after roughly 25 to 35 minutes. They are entries against the "Clock
drift and endurance" section of
[docs/macos-hardware-test.md](../macos-hardware-test.md)
([hardware-test/clock-drift-and-endurance.md](../hardware-test/clock-drift-and-endurance.md)),
but they do not follow its two-hour procedure: the runs lasted 50 to
80 minutes and used a recording of the virtual microphone instead of a
reference tone.

**Result in one paragraph.** On the aggregate transport, with the
built-in microphone at 48 kHz, the audio that reaches the virtual
microphone broke about 37 minutes after the start (every 512-frame
read held exactly 256 zero samples) and was total silence from about
55 to 60 minutes on, while the app kept showing "Running" and none of
its counters moved. Switching the app Off and On restored it. On the
split transport, same build, same microphone, the same recording
showed neither pattern for 75 minutes. Those two runs differ in two
conditions listed under "Limits". Both were repeated on 2026-11-29
under equal conditions (runs C and D below): the split transport,
chosen by default, was clean for 75 minutes again, and the aggregate
transport failed again, later than the first time.

## Environment

| Item | Value |
|---|---|
| Mac | MacBook Air, Apple M2 (`Mac14,15`), macOS 27.2.1, Swift 6.4.2 |
| App commit | `67edba5` (`main`), built in a temporary worktree with `scripts/build-macos-app.sh` |
| Driver | `Noican.driver` 0.2.0 (noican-driver `ddc3a83`, BlackHole v0.7.2) |
| Microphone | Built-in microphone, 48000 Hz, buffer 512 frames |
| Virtual microphone | Noican Microphone, 48000 Hz, input volume at 88% (scalar 0.882; unrelated to the finding) |
| Model | `dfn3` |
| Recorder | `ffmpeg` (avfoundation) reading the Noican Microphone device, mono 48 kHz f32, in 512-frame reads; in the follow-up also a small HAL IOProc probe with 256, 512 and 1024 frames |
| Sampling | Every 10 s: app log lines, `pmset -g therm`, app CPU, device rates |

Times are UTC; the owner's local time is UTC+9.

## Run A — aggregate transport, 2026-11-28

Started without `NOICAN_SPLIT_CUSHION_MS`. On at 13:17:49.97;
routing line `Aggregate output routing: aggregate output channels 1,
… channel map read back [0]`; aggregate IO buffer 256 frames, clock
and main sub-device the built-in microphone. Battery power, 62% at
the start. The owner worked at the Mac and did not speak; the
recording holds typing and room noise.

| Time since On | Observed |
|---|---|
| 0 to 37 min | Recording normal. Zero runs occur only in lengths that are multiples of 480 (the denoiser emits exact zeros in silence) |
| 17 min 45 s | App log: `Output underruns: 3 (model: dfn3); worker blocks over 10 ms budget: 1/106622, max 25.7 ms`. No further counter change for the rest of the run |
| 37 min 07 s (13:54:56) | First scattered runs of exactly 256 zero samples |
| 37 min 25 s (13:55:15) | Steady state: one run of exactly 256 zeros in every 512 samples, at a constant offset, about 93 per second, for the remaining 795 s of the recording |
| 54 min (14:11:57 to 14:12:28) | Follow-up take: pattern still present; the last seconds are all zero |
| 58 min (14:16:25) | 512-frame probe: pattern present (192 runs of 256 zeros in 10 s) |
| 61 to 63 min (14:19:13 to 14:21:13) | Three simultaneous readers (256, 512, 1024 frames), 120 s, the owner speaking for about 30 s inside it: every reader all zero, apart from a peak of 2e-4 in the first second of the two probes |
| about 65 min (14:23) | Owner switches Off and On |
| 14:30:28 to 14:30:58 | Recording normal again: no 256-zero run, signal in every second |

Throughout: status "Running"; `Input overruns` never logged; no
thermal or performance warning in any sample; app CPU 3 to 11%
with no upward trend; microphone and Noican Microphone at 48000 in
every sample. `coreaudiod` logged four overloads (one on the
aggregate at start, three on the built-in speaker's IO at 8 min,
10 min and 45 min), none near the onset, and no line mentioning
drift or a skipped cycle. Its overload reports list the app's IO
context at 48000.25 to 48000.35 Hz.

## Run B — split transport, 2026-11-28 to 2026-11-29

Same build, launched with `NOICAN_SPLIT_CUSHION_MS=50` (the shipped
cushion; the variable only forces the transport). On at 22:52:13.58;
routing line `Split output routing: virtual output channels 1, render
format requested 1 ch, render format read back after initialize 1 ch,
cushion 2400 samples, capture buffer 512 frames, render buffer 512
frames, phase estimate 1504 samples`. AC power. From 22:54:19 a
33 s speech file was looped through the built-in speaker
(`afplay -v 0.15`, system volume unchanged) at the owner's request,
so that the recording would not depend on room noise.

| Item | Observed over the 4500 s after On |
|---|---|
| Runs of exactly 256 zeros | 0 |
| Zero runs whose length is not a multiple of 480 | 0 |
| Seconds entirely zero | 40: 37 before the playback started, 3 at loop restarts of the playback |
| Seconds with signal | 4460 non-zero; 4360 with RMS ≥ 0.001 |
| `Output underruns` / `Input overruns` lines | none |
| `coreaudiod` overload, drift, skipped-cycle lines | none |
| Thermal or performance warnings | none in 449 samples |
| App CPU | 9 to 16% before the playback, 17 to 26% (peak 33%) during it |

## Runs C and D — both transports repeated, 2026-11-29

Build 0286b1d (the change that makes the split transport the
default), same Mac, built-in microphone, `dfn3`, AC power, and the
same looped speech at the same volume in both runs. The model is
taken from the code, not from a log line: the stored preference held
an identifier that the build no longer offers, which the app ignores
in favour of the default, and no line names the model while the
counters stay at zero.

| | Run C | Run D |
|---|---|---|
| Launch environment | no `NOICAN_` variable | `NOICAN_AGGREGATE_TRANSPORT=1` only |
| Routing line | `Split output routing`, cushion 2400 samples, capture and render buffers 512 frames, phase estimate 1504 samples | `Aggregate output routing`, channel map `[0]` |
| On (UTC) | 01:11:43 | 04:57:53 |
| Playback and analysis window | 75 min from 01:17:48 | 80 min from 04:58:13 |
| First run of exactly 256 zeros | none | 61 min 14 s after On |
| Seconds with such runs | 0 of 4501 | 1136 of the last 1148; 66,118 runs |
| Near silence | none | from 76 min 15 s after On: RMS falls by about 30 dB, 10 seconds entirely zero |
| Seconds with a non-zero sample | 4501 of 4501 | all until the near silence |
| `Output underruns` / `Input overruns` lines | none | none |
| `coreaudiod` overload lines | none | 05:32:39, 06:04:14, and five between 06:14:37 and 06:14:56 |
| App CPU, mean / peak | 26.1% / 41.3% | 7.1% / 13.1% |

In run D another application (Muse, opened by the owner) held the
virtual microphone for 2.6 seconds at 37 min 36 s after On, 24
minutes before the onset. Whether a second reader matters was not
tested.

## Read in the driver source

`external/noican-driver`, BlackHole v0.7.2, `BlackHole.c`, as built
by `scripts/build-driver.sh`:

- `kLatency_Frame_Size` is not injected, so it is 0; the device
  reports a safety offset and a latency of 0. The ring holds 65536
  frames.
- `ReadInput` zeroes the reader's whole buffer when
  `lastOutputSampleTime - inIOBufferFrameSize < mInputTime.mSampleTime`,
  and then clears the whole ring if it is not already clear. The two
  variables behind this are function statics shared by every client.
  No code zeroes part of a reader's buffer.
- `WriteMix` returns without writing when the device's current sample
  time is past `mOutputTime.mSampleTime + inIOBufferFrameSize +
  kLatency_Frame_Size`.
- The device clock is the host clock at the nominal rate
  (`GetZeroTimeStamp`), independent of the microphone's clock.

Read in this repository: the aggregate lists the Noican device as a
sub-device with drift compensation and the microphone as clock
(`AggregateDevice.create`); the aggregate AUHAL enables input and
output and sets no input channel map, and the start-up overload
report lists both the microphone and the Noican device as input
devices of the aggregate's IO. The split transport disables input on
the AUHAL it opens on the Noican device (`split.rs`).

## Conclusions

- **Observed:** the aggregate transport can stop delivering audio to
  the virtual microphone within an hour on this Mac's built-in
  microphone, first as a 50% chop at 93.75 Hz, then as silence, and
  the app has no signal for it: no counter, no fault, no status
  change. A restart of the transport clears it.
- **Observed:** the failure is not thermal and not a late worker:
  no thermal warning, CPU flat, and one unrelated underrun twenty
  minutes earlier.
- **Inferred, not proven:** the microphone's clock runs about 5 to
  7 ppm fast against the host clock that the driver uses; the slip
  accumulates until the driver's all-or-nothing gates trip — first
  the aggregate's own read of the Noican input clearing the ring
  every cycle, so that only the newest 256 frames survive for other
  readers, later every write being rejected as late. The first half
  of that is the weaker part: a 1024-frame probe taken during the
  chopped phase did not show the 768 zeros per 1024 that it predicts,
  though the room was silent for most of that take and it is not
  conclusive either way.
- **Observed:** the split transport did not show the failure in a
  run twice as long as the aggregate's time to onset, nor in the
  repeat (run C), where the app chose it without any variable.
- **Observed:** the aggregate failure repeats (run D), with a
  different time to onset (61 minutes instead of 37) and a similar
  15 to 20 minutes from the first chop to silence. The app's
  counters stayed at zero again.
- **Decision taken on this evidence:** every microphone the split
  transport can convert takes the split transport by default (see
  the transport-shape decision in ADR 0003). The aggregate code
  stays, reachable with `NOICAN_AGGREGATE_TRANSPORT`, until the
  owner decides to delete it.

## Limits

- Two runs per transport, one Mac, one microphone, one model. The
  time to onset varied between the two aggregate runs and what sets
  it is not known; the owner's earlier reports (several occurrences at 25 to 35
  minutes, sometimes healing by itself) are recollections without a
  recorded build, microphone or model. Self-healing was not seen
  here: the silence lasted until the restart.
- Run B differs from run A in more than the transport: looped speech
  was playing, and the Mac was on AC power instead of battery. Runs
  C and D share playback, power and build and differ only in the
  transport variable, but run D had a brief second reader.
- Run B's higher CPU was not attributed: the playback kept the
  denoiser busy, and the split transport adds a resampler.
- The added delay of the split transport on this microphone was not
  measured in these runs.
- The two-hour procedure, its reference tone, and the sleep/wake,
  disconnect and relaunch repetitions were not performed.
- A Shure MV7i ran for about two hours on 2026-09-10 without
  complaints ([record](2026-09-10-long-session-owner-report.md));
  whether that microphone's clock slips in the other direction was
  not measured.

## Evidence

On the owner's Mac, under `$TMPDIR/noican-evidence/`: `long-run/`
(run A: `SUMMARY.md`, `samples.csv`, `app-oslog.log`,
`coreaudiod.log`, `noican-mic.wav`, `noican-mic-per-second.csv`,
`probe/` with `hal_probe.c` and the follow-up takes) and
`long-run-split/` (run B: `SUMMARY.md`, `noican-mic.wav`,
`final-per-second.csv`, `samples.csv`, `online-check.txt`,
`app-oslog.log`, `coreaudiod.log`, `run-notes.txt`,
`playback-log.txt`), `long-run-0286b1d/` (run C) and
`long-run-0286b1d-aggregate/` (run D), each with `SUMMARY.md`,
`noican-mic.wav`, the logs and `samples.csv`. The directory is temporary and is not part of
the repository.
