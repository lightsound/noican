# Result record — two-hour endurance of the split transport at the 35 ms cushion, 2026-11-30

The two-hour endurance run of the build that removes the aggregate
transport and ships the 35 ms cushion for 48 kHz microphones, on the
owner's Mac. Scored against "no dropout, no drift artifact, no fault
over two hours".

**Result in one paragraph.** The run completed 120 minutes. One
dropout occurred 2 min 29 s after start (underrun counter 2; by then
one worker block of 15,029 had exceeded 10 ms, at 41.7 ms); none in the
remaining 118 minutes, nor in about 5.4 hours of idle running after
the run. The delay stayed between 91 and 99 ms without accumulating.
No fault was found. Drift artifacts: none. Dropout criterion: not
met strictly (one event).

## Environment

MacBook Air M2, macOS 27.2.1 (26B131), built-in microphone at 48 kHz,
`dfn3`, driver 0.2.0, build 3c31474 (head of the branch that removes
the aggregate transport), launched without any `NOICAN_` variable.
Running from 2026-11-29 16:11:12Z (01:11 JST on 2026-11-30); AC power
from 16:11:40Z, battery before that. Routing line, verbatim:

```text
Split output routing: virtual output channels 1, render format requested 1 ch, render format read back after initialize 1 ch, cushion 1680 samples, capture buffer 512 frames, render buffer 512 frames, phase estimate 1504 samples
Engine transport diagnostics: worker realtime scheduling true, Rosetta-translated process false
```

## Method

A 33-second speech clip looped from the built-in speaker
(`afplay -v 0.15`, system volume unchanged) for 120 minutes. Every
10 minutes the loop paused for about 47 seconds while short speech
snippets were played and the delay from the raw microphone to the
Noican Microphone device was measured by cross-correlation, the
method of
[2026-11-29-split-cushion-delay-sweep.md](2026-11-29-split-cushion-delay-sweep.md).
Both the raw microphone and the Noican Microphone were recorded for
the whole run (about 122 minutes each). The app's unified log and
coreaudiod's log were collected, and the process was sampled every
10 seconds.

## Results

Underruns: one warning line in the whole run.

```text
2026-11-29 16:13:41.743Z E [com.lightsound.noican:engine-diagnostics] Output underruns: 2 (model: dfn3); worker blocks over 10 ms budget: 1/15029, max 41.7 ms
```

The recording carries one silent stretch of 656 samples at that
moment, the only stretch whose length is not a multiple of 480. About
87 s earlier (16:12:14Z, during the first delay measurement) coreaudiod
logged one IO overload ("Overload possibly due to client timeout").
At the same moment as the underrun the loop restarted and the app's
menu-bar window logged an occlusion event. The cause of the 41.7 ms
worker block is not known.

Input overruns: 0. Runs of exactly 256 zero samples (the aggregate
failure pattern): 0.

Delay, median per measurement, ms:

| Minute | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Delay | 98.45 | 91.11 | 93.27 | 95.73 | 97.98 | 93.52 | 91.71 | 93.51 | 95.43 | 97.32 | 96.59 | 91.67 | 92.30 |

The series is a sawtooth: the delay grows at about 0.23 ms per
minute (the clock difference of about 4 ppm) and is then pulled back
smoothly at about 0.2 ms per second, with no step. Nothing
accumulates over two hours.

Recording: 7,236 of 7,330 seconds carry signal; all 94 silent seconds
fall in the delay measurements, between snippets, none during the
loop. Correlation with the raw microphone in 10-second windows has a
median of 0.79 to 0.87 in every 10-minute stretch from minute 10 to
120, with no downward trend. No robotic sound, gap or periodic click
was found.

Faults: the app was alive at 732 of 732 samples, with no restart and
no error line. CPU averaged 25.1 % (maximum 31.0 %); no thermal or
performance warning. Both devices stayed at 48 kHz. The app logs no
fault or stall state of its own, so "no fault" rests on liveness, the
log and the continuity of the recording.

## Deviations

- The first 27 seconds ran on battery.
- The loop paused for about 47 s every 10 minutes for the delay
  measurement.
- The app was quit about 5.4 hours after the run ended (at 23:39Z)
  instead of at the end; it stayed On without sound in between and
  logged no further underrun.

## Reading

The run fails the dropout criterion: one event. The smaller cushion is
a plausible contributor, not a shown cause. The log line carries the
count of over-budget blocks and the longest block since start (one
block, 41.7 ms, longer than 35 ms), but not when that block ran or
how full the ring was at the underrun, so the record does not tie
the two together. Whether 50 ms would have prevented it is open: the
50 ms configuration has no comparable two-hour run on this build (the
2026-11-29 split runs were 75 minutes on another build, and the sweep
ran ten minutes per cushion). Whether such blocks recur outside
start-up is not shown by one run either.

## Evidence

On the owner's Mac under `$TMPDIR/noican-evidence/endurance-3c31474/`:
`SUMMARY.md`, `delay-series.txt`, both recordings, the logs,
`samples.csv`, the per-second and per-10-second analyses, and the
measuring tools.
