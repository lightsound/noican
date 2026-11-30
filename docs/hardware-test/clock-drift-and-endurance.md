# Hardware test: Clock drift and endurance

Part of the [macOS Build and Hardware Test Plan](../macos-hardware-test.md).

## Clock drift and endurance

The physical microphone and virtual output use different clocks; this is the
acceptance test for what bridges them, the split transport's drift
servo. Record the routing line (`Split output routing`) with its
cushion and buffer sizes. The aggregate transport this procedure
also covered was removed on 2026-11-29.

1. Use a physical USB microphone where possible, because its clock is
   clearly independent from BlackHole.
2. Run a continuous two-hour recording through Noican.
3. Speak or play a short reference tone every five minutes.
4. Inspect the entire file for discontinuities and measure reference-tone
   spacing.
5. Pass criteria:
   - no periodic click, duplicate block, or dropped block,
   - no increasing timing error,
   - no engine fault,
   - bounded memory use,
   - the underrun counter stays at zero.
6. Repeat sleep/wake, microphone disconnect/reconnect, and app quit/relaunch.

Record this result separately for each macOS major version under support,
especially macOS 26.

Scored on 2026-09-10
([record](../acceptance/2026-09-10-long-session-owner-report.md)) from
an owner report, not a measured run: a meeting of about two hours with a
Shure MV7i and a light 48 kHz denoiser, no reference tone, no recording
kept, and the microphone's rate — hence the transport — not read (the MV7i
took the aggregate path in every earlier record; that is an inference
here). Of the step 5 criteria, only "no engine fault" passes, on the
owner's observation that the microphone stayed live for the whole
meeting; "Aggregate Device remains alive" is not covered because the
path is unconfirmed, and the click/block, timing-error and memory
criteria, steps 3–4, and step 6 are not covered. A measured two-hour
run is still outstanding.

Measured on 2026-11-28 and 2026-11-29
([record](../acceptance/2026-11-29-aggregate-long-run-failure-and-split-control.md)),
with a recording of the virtual microphone instead of a reference
tone and for 50 to 80 minutes instead of two hours, two runs per
transport: the aggregate transport **fails** "no periodic click,
duplicate block, or dropped block" on the built-in microphone both
times (dropouts of exactly 256 samples from 37 and from 61 minutes
— half of every 512 frames in the first run, about 58 a second in
the second — then silence or near silence 15 to 20 minutes later)
while "no engine fault" and
"Aggregate Device remains alive" pass, which is the problem: the app
does not notice. The split transport showed no such pattern in two
runs of 75 minutes; the aggregate transport was removed. A two-hour
run of the split transport with the full procedure is still
outstanding.
