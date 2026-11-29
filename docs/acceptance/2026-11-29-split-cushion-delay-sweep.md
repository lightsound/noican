# Result record — delay of the split transport against the aggregate transport, cushion sweep, 2026-11-29

Steps 1 to 3 of
[hardware-test/split-transport-experiment.md](../hardware-test/split-transport-experiment.md)
on the owner's Mac: the delay from the physical microphone to the
virtual microphone on the aggregate transport, on the split transport
at the shipped cushion, and at each smaller cushion down to 20 ms.
Steps 4 to 6 (endurance at the chosen cushion, disconnect, Bluetooth)
were not run.

**Result in one paragraph.** At the shipped 50 ms cushion the split
transport delivers the microphone about 41 ms later than the
aggregate transport (108 ms against 67 ms, the model's own delay
included in both). No cushion down to 20 ms underran in ten minutes
of speech; at 20 ms the difference to the aggregate transport is
about 12 to 15 ms. The split transport's delay is not constant: it
moves by several milliseconds within a run.

## Environment

MacBook Air M2 (`Mac14,15`), built-in microphone at 48 kHz, `dfn3`,
AC power, build 0286b1d (the code of `main` at cb7f693), driver
0.2.0. One app launch per configuration: `NOICAN_AGGREGATE_TRANSPORT=1`
for the baseline, `NOICAN_SPLIT_CUSHION_MS=<n>` for each split run.
Every split routing line read capture buffer 512 frames, render
buffer 512 frames, phase estimate 1504 samples.

## Method

One process recorded the built-in microphone and the Noican
Microphone at once and kept the host time of every buffer. A test
signal of 24 events over 38 seconds was played through the Mac's
speaker; each event was located in both recordings by
cross-correlation and the difference of the host times is the delay.
`dfn3` removes clicks and short noise bursts almost completely
(output below 1% of the input), so the events used are short pieces
of speech. Checked before the runs: the microphone opened twice gave
0.000 ms on 24 of 24 events, and an artificial delay of 47.3 ms was
returned as 47.30 ms.

Each split configuration was measured 20 to 58 seconds after the
start and again after ten minutes of looped speech; the aggregate
baseline only at the start.

## Results

Delay in milliseconds, median (minimum to maximum).

| Configuration | After the start | After 11 minutes | Underruns, overruns | App CPU |
|---|---|---|---|---|
| Aggregate | 67.36 (67.30 to 67.44) | not measured | 0, over 2 minutes | 4.9%, over 45 s |
| Split, 50 ms | 108.30 (106.94 to 111.61) | 108.06 (107.97 to 108.16) | 0 | 14 to 20% |
| Split, 40 ms | 101.54 (101.47 to 102.09) | 98.86 (96.34 to 101.85) | 0 | 12 to 17% |
| Split, 35 ms | 96.81 (96.78 to 97.22) | 90.83 (90.78 to 90.95) | 0 | 10 to 15% |
| Split, 30 ms | 90.04 (90.02 to 90.45) | 87.62 (85.85 to 88.83) | 0 | 10 to 12% |
| Split, 25 ms | 84.41 (84.37 to 84.86) | 88.22 (88.18 to 88.28) | 0 | 9 to 12% |
| Split, 20 ms | 79.73 (79.63 to 80.19) | 82.42 (82.37 to 82.48) | 0 | 13 to 16% |

- At 40 ms the second measurement fell from 101.8 ms to 96.1 ms
  during its 38 seconds, and the match between the two recordings
  was weaker while it fell.
- At 25 ms only 7 events of the second measurement met the strict
  matching threshold (the room was loud); 21 events including the
  others lie between 88.13 and 88.31 ms.
- During the aggregate baseline the delay grew from 67.09 ms to
  67.36 ms in about a minute, the rate that a clock difference of
  about 4 ppm gives.

## Conclusions

- **Observed:** the cost of the split transport on this microphone
  at the shipped cushion is about 41 ms, more than the 21 to 26 ms
  the simulator suggested.
- **Observed:** cushions from 50 ms down to 20 ms were all free of
  underruns in ten minutes at 512-frame buffers, which is below the
  simulator's smallest gap-free cushion (35 ms) and below the phase
  estimate (1504 samples, 31 ms).
- **Observed:** the delay of the split transport drifts within a run
  and does not order strictly by cushion (25 ms read higher than
  30 ms after eleven minutes).
- **Inferred, not proven:** the growth of the aggregate delay at the
  rate of the clock difference means the aggregate's drift
  compensation does not hold the delay constant on this pair of
  devices, which fits the long-run failure recorded on the same day
  ([record](2026-11-29-aggregate-long-run-failure-and-split-control.md)).
  One minute of data.
- **Not decided here:** the shipped cushion. Ten minutes per value
  on one idle Mac do not show what a loaded machine or a call
  application does to it.

## Limits

- One run per configuration, ten minutes each, one Mac, one
  microphone, one model, no other audio application running.
- The aggregate baseline has no measurement after eleven minutes and
  its CPU figure covers 45 seconds; the CPU columns are not
  comparable between the transports.
- The delay includes the denoiser, so the absolute values hold for
  `dfn3` only. The difference between the transports was measured
  with `dfn3` too: the same model cancels its algorithmic delay, but
  the worker writes to the output ring after inference, so another
  model's processing time may interact with the buffering. Not
  measured.

## Evidence

On the owner's Mac, under `$TMPDIR/noican-evidence/split-delay/`:
`SUMMARY.md`, the measuring tool and the analysis script, and the
recordings per configuration. The directory is temporary and is not
part of the repository.
