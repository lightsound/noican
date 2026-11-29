# Result record — drift compensation on the aggregate transport, 2026-11-29

A check on the owner's Mac of whether the drift compensation the app
requests for the Noican sub-device of its private Aggregate Device
holds the delay from the physical microphone to the virtual
microphone constant.

**Result in one paragraph.** It does not. With the app as built, the
delay grew by 0.239 ms a minute, the rate the difference between the
two device clocks predicts with no compensation at all. Read from
inside the app, the Noican sub-device reported drift compensation off
right after the aggregate was created, although the creation
dictionary asks for it. Turning it on through the property afterwards
succeeded and read back on, and the delay still grew by 0.223 ms a
minute, again the uncompensated rate.

## Environment

MacBook Air M2 (`Mac14,15`), built-in microphone at 48 kHz, `dfn3`,
AC power, build 0286b1d (the code of `main` at cb7f693), driver
0.2.0, `NOICAN_AGGREGATE_TRANSPORT=1`. The second run used the same
code with an uncommitted test patch to
`macos/Sources/NoicanMenuBar/AggregateDevice.swift` that logs and
sets the sub-device property; the patch is kept with the evidence and
is not in the repository.

## Method

The delay was measured as in
[2026-11-29-split-cushion-delay-sweep.md](2026-11-29-split-cushion-delay-sweep.md):
one process records both devices with host times and locates short
pieces of speech in both recordings. It was measured 1, 5 and 10
minutes after the app was turned on. The rate scalars of both devices
were read during the run; their difference gives the slip expected
with no compensation.

In the second run the app enumerated the aggregate's owned objects of
class `kAudioSubDeviceClassID` after the aggregate reported alive,
read `kAudioSubDevicePropertyDriftCompensation` and
`kAudioSubDevicePropertyDriftCompensationQuality` on each, set
`kAudioSubDevicePropertyDriftCompensation` to 1 on the Noican
sub-device, and read both again. The write came about 1.3 seconds
before the audio unit started.

## Results

| Run | +1 min | +5 min | +10 min | Slope | Predicted without compensation |
|---|---|---|---|---|---|
| As built | 67.23 ms | 68.20 ms | 69.38 ms | +0.239 ms/min | 0.246 ms/min (4.1 ppm) |
| Property set to 1 after creation | 67.15 ms | 68.07 ms | 69.16 ms | +0.223 ms/min | 0.216 ms/min (3.6 ppm) |

- Rate scalars: microphone 0.9999957 to 0.9999962 in the first run
  and 0.9999962 to 0.9999971 in the second; Noican Microphone exactly
  1.0 in both. The two devices report different clock domains.
- Property values in the second run, every read and the write with
  status 0:

  | Sub-device | Before the write | After the write | Quality |
  |---|---|---|---|
  | Built-in microphone | 0 | 0 | 127 |
  | Noican Microphone | 0 | 1 | 127 |

- No underrun or overrun was logged in either run.

## Conclusions

- The `kAudioSubDeviceDriftCompensationKey` entry in the creation
  dictionary does not take effect on this system: the property reads
  0 after creation.
- Setting the property to 1 after creation and before the audio unit
  started did not hold the delay on this Mac: it kept growing at the
  uncompensated rate, about 640 frames an hour in that run (about
  690 in the run as built).
- Compensation enabled from creation on was not tested (see Limits),
  so this record does not rule it out; it rules out the property
  write above as a fix.

## Limits

- One Mac, one microphone, ten minutes a run, one run a condition.
- Why the creation key is ignored was not established. The app passes
  a Swift `Bool`; a `CFNumber` in the creation dictionary was not
  tried, so compensation enabled from creation on is untested.
- From outside the app the sub-device properties of the private
  aggregate cannot be read, so the first run has no property values.
- Whether this slip causes the dropouts recorded in
  [2026-11-29-aggregate-long-run-failure-and-split-control.md](2026-11-29-aggregate-long-run-failure-and-split-control.md)
  is not shown: they began at 37 and 61 minutes, not at one fixed
  amount of slip.

## Evidence

On the test Mac under `$TMPDIR/noican-evidence/aggregate-drift-check/`:
`SUMMARY.md`, the two patches (`drift-readback.patch`,
`drift-set.patch`), the logs of both runs and the measuring tool's
output. Not in the repository.
