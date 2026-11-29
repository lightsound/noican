# Hardware test: Split transport on 48 kHz microphones (experiment)

Part of the [macOS Build and Hardware Test Plan](../macos-hardware-test.md).

## Split transport on 48 kHz microphones (experiment)

Every microphone takes the split transport. The aggregate transport
it replaced failed in measured long runs
([record](../acceptance/2026-11-29-aggregate-long-run-failure-and-split-control.md))
and was removed on 2026-11-29. This procedure measures what the
split transport costs on 48 kHz microphones and how small its
cushion can be; it has no acceptance checklist yet.

The environment variable `NOICAN_SPLIT_CUSHION_MS` sets the output
cushion in milliseconds (a whole number from 1 to 500; anything else refuses the
start with a message naming the variable). Unset, the app uses the
shipped cushion: 35 ms for a microphone capturing at 48 kHz with
device buffers of at most 512 frames, 50 ms for any other.

```bash
open --env NOICAN_SPLIT_CUSHION_MS=50 dist/Noican.app
```

If `open` does not pass the variable through, set it for the login
session with `launchctl setenv NOICAN_SPLIT_CUSHION_MS 50`, launch the
app normally, and clear it afterwards with
`launchctl unsetenv NOICAN_SPLIT_CUSHION_MS`.

Keep the log stream of
[output-underrun-diagnostics.md](output-underrun-diagnostics.md) open
for every step. On the split transport the underrun counter counts
every output callback the ring could not fill completely.

1. **Baseline.** The baseline of the 2026-11-29 run was the
   aggregate transport (67.4 ms, see the record below); it can no
   longer be measured. Use the shipped cushion as the baseline.
   Measure the delay from the physical microphone to the virtual
   microphone: record both at once in one process that keeps the
   host time of every buffer, play short pieces of speech through the
   speaker, and locate each piece in both tracks by cross-correlation.
   A click does not work as the marker: the default model removes it
   (below 1% of the input in the 2026-11-29 run).
2. **Routing line.** Quit, relaunch with the variable at 50, start the
   same microphone. The log must say `Split output routing` and end
   with `cushion 2400 samples, capture buffer N frames, render buffer
   M frames, phase estimate E samples`. Record N, M and E. E is a
   rough estimate of the cushion needed before scheduling jitter, not
   a cutoff: the simulator is gap-free somewhat below it in some
   configurations, so let the sweep decide.
3. **Sweep.** For each cushion of 50, 40, 35, 30, 25 and 20 ms, in
   that order: relaunch, run ten minutes of speech with the default
   model, and record the underrun count and the delay measured as in
   step 1. Stop descending at the first cushion that underruns.
4. **Endurance.** With the smallest cushion that stayed at zero, run
   the two-hour procedure of
   [clock-drift-and-endurance.md](clock-drift-and-endurance.md).
5. **Disconnect.** With that cushion, unplug the microphone mid-run
   and plug it back in. Unplugging ends the session (the app stops
   with "Microphone disconnected"), and a Bluetooth profile change
   that alters the rate starts a new one, so this step checks the stop
   and the restart, not recovery inside a session: the app stops
   without an engine fault, starts again on request, logs a new
   routing line, and counts underruns from zero. Recovery inside one
   session after a capture stall is covered by the simulator only. If
   a stall that keeps the device and its rate happens during any run
   (a Bluetooth glitch), note whether the underrun count stops growing
   within a few seconds.
6. **Shipped cushion on Bluetooth.** Without the variable, start a
   Bluetooth microphone in its telephony profile and read the routing
   line. If the cushion is near or below the estimate, a periodic
   underrun is likely; repeat with the variable at 60 and compare.

Record, per run: microphone, the routing line, cushion, duration,
underruns, worker blocks over budget, and measured delay. What the
simulator predicts for comparison (ideal scheduling, ±300 ppm): the
smallest gap-free cushion is 35 ms for 48 kHz at 512-frame buffers,
25 ms at 256 frames and 20 ms at 128 frames; the aggregate transport
settles at about 9 ms of buffered output.

Steps 1 to 3 were run on 2026-11-29 on the built-in microphone
([record](../acceptance/2026-11-29-split-cushion-delay-sweep.md)): the
cushion of 50 ms shipped then costs about 41 ms against the
aggregate transport, and no cushion down to 20 ms underran in ten
minutes. A microphone capturing at 48 kHz has shipped with 35 ms
since. Steps 4 to 6 are outstanding.
