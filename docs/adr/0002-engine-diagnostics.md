# 0002. Engine diagnostics and observability

Status: Accepted

Moved from code comments on 2026-11-21 (the delete-comment pass).
The original wording is preserved under each topic; the file and
symbol each comment was attached to are noted above its text and
checked by `scripts/adr-links.py`.

## diagnostic-counters

Source: `crates/noican-coreaudio/src/macos/mod.rs`, `Runtime::output_underruns`.

Diagnostic: output callbacks that found the output ring short of
a full buffer (see `output-underrun-counting`). A count that keeps growing means the inference worker
misses its 10 ms block budget — audible as dropouts in
recordings from the virtual microphone. Resettable via
[`Runtime::reset_debug_stats`] for per-model attribution.

Source: `crates/noican-coreaudio/src/macos/mod.rs`, `Runtime::input_overruns`.

Diagnostic: input samples the capture ring dropped because it
was full — the inference worker (or the capture side) fell
behind by more than the ring's capacity. Audible as clipped
input reaching the models; resettable via
[`Runtime::reset_debug_stats`] for per-model attribution.

Source: `crates/noican-coreaudio/src/macos/mod.rs`, `Runtime::reset_debug_stats`.

Zeroes the diagnostic counters (underruns, input overruns and
worker block statistics) so a model switch can be measured in
isolation. Plain relaxed stores — safe while the callbacks and
the worker run.

Source: `crates/noican-coreaudio/src/pump.rs`, `Pump::run_block`.

The block duration is saturated into a `u64` of nanoseconds (585
years — unreachable in practice, but the stats must never panic).

## diagnostics-counter-baseline

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics.lastUnderrunCount`.

Last underrun count already reported. The baseline resets with
the engine counters: on engine start (via `reset()`) and on the
post-switch stats reset (a counter that moved backwards only
rebases silently).

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics.lastVirtualOutputLevel`.

Last virtual-output level reading written to the log. Deliberately
*not* reset with the engine counters: the Noican Microphone slider
belongs to the device, not to a transport, so a restart with the
slider still down must not log a fresh "detection" of a slider
that never moved — the log is meant as evidence of how often and
how far it actually moves.

## engine-diagnostics

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::frames_processed`.

Heartbeat: total input frames delivered since the engine started.

Reads 0 while stopped. A value that stops advancing while
`NoicanHealth::running` is set means the device stopped calling
back (unplugged microphone, coreaudiod restart, post-sleep stall); the
UI polls this once per second.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::output_underruns`.

Diagnostic: output callbacks that delivered no real audio at all —
the output ring was dry for the entire I/O period.

Counted only after the ring first carried real audio (the start-up
ramp is latency, not underrun), and partial zero-fills are not
counted (benign block-quantization jitter — see the render
callbacks). Reads 0 while stopped. A growing
count means the inference worker misses its 10 ms block budget for
the active model — audible as dropouts in recordings from the
virtual microphone, while the preview monitor masks it behind its
re-priming cushion.

Cumulative since start or the last [`noican_engine_reset_debug_stats`];
reset after a model switch to attribute underruns to one model.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::input_overruns`.

Diagnostic: input samples the capture ring dropped because it was
full.

A full ring means the inference worker (or the capture side) fell
behind by more than the whole ring — audible as clipped input
reaching the models. Cumulative since start or the last
[`noican_engine_reset_debug_stats`]; reads 0 while stopped.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::worker_blocks`.

Diagnostic: engine blocks the inference worker has processed since
start or the last [`noican_engine_reset_debug_stats`] (the
denominator for the over-budget count). Reads 0 while stopped.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::worker_blocks_over_budget`.

Diagnostic: worker blocks whose processing exceeded the 10 ms budget.

Counted since start or the last [`noican_engine_reset_debug_stats`].
Reads 0 while stopped. Blocks over budget are what drain the
output ring into underrun.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanHealth::worker_realtime`.

Diagnostic: set when the inference worker's mach time-constraint
(real-time) promotion succeeded at engine start, clear otherwise
(including while stopped and for a null handle).

Clear while running means the promotion failed and the worker runs at
default priority — budget misses in that state may be scheduling,
not model cost, and hardware underrun numbers should be read with
that in mind. The value is the start-time promotion result, not
live membership: the kernel may later demote a persistently
overrunning thread without this flag changing.

Source: `crates/noican-ffi/src/lib.rs`, `noican_engine_reset_debug_stats`.

Zeroes the diagnostic counters of the running engine.

Resets the output underruns, input overruns and the worker block
statistics so a freshly selected model can be measured in isolation. A no-op while
stopped or for a null handle. Plain atomic stores on the Rust side —
safe while audio runs.

# Safety

`handle` must be null or a live engine handle.

Source: `macos/Sources/NoicanMenuBar/RustEngine.swift`, `RustEngine.setModel`.

Zero the underrun/block-time diagnostics on every successful
switch, so the health poll attributes what follows to the
newly published model (see EngineDiagnostics).

Source: `macos/Sources/NoicanMenuBar/RustEngine.swift`, `RustEngine.resetDebugStats`.

Zeroes the diagnostic counters so a freshly selected model can
be measured in isolation. A no-op while stopped.

## engine-diagnostics-log-only

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics`.

Reports the engine's real-time budget diagnostics (output-ring
underruns plus the worker's block-time statistics) to the unified
log. Underruns are a hardware-diagnosis tool, not a user-facing
control, so nothing renders in the popover by design: one warning
line per growth tick — sampled by the 1 Hz health poll — keeps the
UI quiet while the counter, the active model, and the block
statistics stay retrievable from Console.app (subsystem
`com.lightsound.noican`, category `engine-diagnostics`).

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics.sample`.

Samples the engine's counters and logs one warning line when the
underrun count grew since the previous sample, carrying the
active model id and the worker block statistics — enough to
attribute dropouts to a model on hardware without any UI.
`splitTransport` says which transport shape the session runs
(the control plane knows it from the start path it took) and
only selects the prefix of the one-time routing line.

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics.sample`.

Where the engine output lands, as AUHAL reports it: the
virtual output's channel count and the render format sized
from it. It is not visible otherwise, and this is the line to
read when the virtual microphone records silence. The line
keeps the `Split output routing` prefix the acceptance
procedures pin.

Source: `macos/Sources/NoicanMenuBar/EngineDiagnostics.swift`, `EngineDiagnostics.sample`.

Input-side counterpart: capture-ring overruns drop real
audio before it ever reaches the engine — underruns alone
cannot show it, and `frames_processed` still advances.

## engine-diagnostics-logging

Source: `macos/Sources/NoicanMenuBar/AppState.swift`, `AppState.diagnostics`.

Real-time budget diagnostics (output underruns, worker block
times), sampled by the 1 Hz health poll and reported to the
unified log instead of the popover (see `EngineDiagnostics`).
Internal so the virtual-output level check in its sibling file
logs through the same object.

## engine-liveness-lag

Source: `macos/NoicanState/Sources/NoicanState/AppEvent.swift`, `AppEvent.modeSelected`.

A mode-control segment was tapped. `monitorTargetError` is the
preview-target pre-flight (nil when the default output may receive
the preview; only sampled for Preview taps), and `isEngineRunning`
is the engine's live answer — the machine's belief can lag it by
up to one health-poll tick, and a tap in that window must rebuild
instead of toggling the monitor on a dead transport.

## health-polling-lifecycle

Source: `macos/Sources/NoicanMenuBar/AppState.swift`, `AppState.faultPollTask`.

Watches for engine faults/unexpected stops while a transport is
live. Owned here (not by the menu view) so faults are detected
even when the popover is closed; started/stopped by
`syncFaultPolling()` from the reducer's `hasLiveTransport`.

Source: `macos/Sources/NoicanMenuBar/AppState.swift`, `AppState.syncFaultPolling`.

Derives the health-poll task from the reducer state: it runs
exactly while a transport is live (including the failed-but-live
window after an engine fault, matching the teardown-bounded
polling this replaces).

## input-digital-silence

Decided 2026-11-30; recorded here because code comments are banned.

Source: `crates/noican-coreaudio/src/observe.rs`, `StreamLevels::input_is_silent`.

A microphone that is live never delivers exact zeros for long: even
in a quiet room its noise floor and dither keep at least one sample
in every 10 ms block off zero. A capture that delivers nothing but
`0.0` (or `-0.0`) for 200 consecutive worker blocks, two seconds, is
therefore a microphone that has stopped hearing: a MacBook's built-in
microphone with the lid closed, a hardware or interface mute, a
revoked microphone permission (macOS keeps calling back with zeros),
or another app holding the device in a mode that mutes it. None of
these stop the callbacks, so neither the input heartbeat nor any
fault sees them, and the virtual microphone carries silence while
the app shows Running.

The test is on the bit pattern after the capture feed has replaced
non-finite samples with zero, and it runs on the resampled engine
blocks: the resampler maps exact zeros to exact zeros, so the rate
does not matter. The count lives with the level meters because it
is the same per-block fold the worker already does, and it resets
with them on worker start and stop. A source that is legitimately
silent, such as another virtual device with nothing playing, also
trips it; that is why it is a notice, not a fault, and why it clears
the moment one nonzero sample arrives.

Source: `crates/noican-engine/src/lib.rs`, `Health::input_silent`.

Reported only while the transport runs; the app's health poll turns
a change into `AppEvent.inputSilenceObserved` (see
`input-silence-notice`).

## latency-reporting

Source: `crates/noican-core/src/stage.rs`, `Stage::latency_samples`.

Total internal latency in samples at [`ENGINE_SAMPLE_RATE`]
(resampling + frame buffering; excludes the model's own algorithmic
lookahead unless the implementation accounts for it).

Source: `crates/noican-core/src/stage.rs`, `FrameProcessor::output_delay`.

Additional algorithmic delay of the model itself, in samples at
[`Self::sample_rate`] (e.g. STFT window minus hop for overlap-add
models, or lookahead frames). Used only for latency reporting and
offline alignment; defaults to zero.

## level-meters

Source: `crates/noican-ffi/src/lib.rs`, `NoicanLevels::input`.

Decayed linear peak (0.0–1.0) of the model input (pre-processing),
measured per 10 ms worker block; 0.0 while the engine is stopped.

Reads one atomic without taking the control lock, so it never blocks —
regardless of what the control plane is doing.

Source: `crates/noican-ffi/src/lib.rs`, `NoicanLevels::output`.

Decayed linear peak (0.0–1.0) of the model output (post-processing),
measured per 10 ms worker block; 0.0 while the engine is stopped.

Reads one atomic without taking the control lock, so it never blocks —
regardless of what the control plane is doing.

## meters-outside-reducer

Source: `macos/Sources/NoicanMenuBar/AppState.swift`, `AppState.inputLevel`.

Peak meters, refreshed by `pollLevels()` only while the popover is
open. Display-only samples of lock-free engine atomics — not state
machine state, so they stay outside the reducer. Independent of
the Preview state: they move whenever the engine runs.

## output-underrun-counting

Source: `crates/noican-coreaudio/src/callback.rs`, `OutputFeed`.

The output side of the render callback: pops the worker's output
ring into the device buffer as dual mono ([`fill_dual_mono`]) and
counts every callback that finds the ring short as an underrun.
The removed aggregate transport, whose ring started empty, counted
only callbacks that delivered no real sample at all after the ring
first produced audio; that rule left with it.

Source: `crates/noican-coreaudio/src/callback.rs`, `OutputFeed::primed_ring`.

Decided 2026-11-28; recorded here because code comments are banned.
The split transport fills its ring with the whole cushion before the
units start, so it has no ramp-up to excuse: a callback that finds
the ring short has run through the cushion, and the listener hears
the zero-fill. A cushion that is slightly too small never starves a
whole callback; it clips the end of one each time the two clocks
drift through the worst phase. The complete-starvation rule reads
zero for exactly that failure, which the simulator shows for a
16 kHz capture with 512-frame callbacks at the shipped 50 ms (see
`split-cushion-experiment`). A feed over a primed ring therefore
counts every callback it could not fill completely. Readings taken
on the split transport before this date used the stricter rule and
are not comparable.

Source: `crates/noican-coreaudio/src/callback.rs`, `OutputFeed::render`.

Renders one callback into `samples` (interleaved, `channels` per
frame); frames the ring cannot serve render silence. Never blocks;
an underrun is counted with a relaxed add (real-time safe).

## output-starvation-fault

Decided 2026-11-30; recorded here because code comments are banned.

Source: `crates/noican-coreaudio/src/callback.rs`, `StarvationWatch`.

Before this, the split transport had three ways to notice that it had
stopped working: the input heartbeat (capture callbacks stop), the
output heartbeat in the pump (render callbacks stop while the worker
runs), and explicit faults (a failed render, an inference error, the
worker thread exiting). A worker that is alive but no longer drains
the capture ring (a hung inference call, a deadlock) fits none of
them: both device callbacks keep running, so every heartbeat stays
green, and the render callback writes silence once the cushion has
drained. The listener hears nothing and the app shows Running; the
underrun counter climbs, but it was a log line only.

The watch sits in the render callback, where the silence is made. It
counts consecutive callbacks that delivered no sample at all, and
faults the transport once that run covers one second of engine-rate
frames and the capture side delivered at least one second of input
during the same run. The second condition keeps a capture dropout
out of it: there the output starves because nothing arrives, which
is the input heartbeat's case (`audio-stall-heartbeat`) and has its
own message. Any callback that delivers even one sample resets the
run, so a worker that is merely slow (partial callbacks, heard as
breaking up) does not fault; that case stays with the underrun log.
A model that outputs zeros is not starvation either: the ring is
full of samples whose value happens to be zero. One second is long
enough that no scheduling hiccup reaches it (the worst observed
stall in the two-hour run was about 14 ms) and short enough that the
user loses one second, not a call.

The watch reads the capture frame counter with a relaxed load and
stores the shared fault flag, so it allocates nothing and never
blocks (`docs/adr/0001-realtime-audio-rules.md#realtime-allocation-ban`).
The fault then surfaces like every other: the 1 Hz health poll
dispatches `AppEvent.engineFaulted`.

Source: `crates/noican-coreaudio/src/pump.rs`, `tests::a_worker_that_stops_draining_faults_after_a_second_of_silence`.

The simulator stands in for a hung worker by running capture and
render callbacks without ever stepping the pump.
