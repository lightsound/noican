# 0004. Output routing

Status: Accepted

Moved from code comments on 2026-11-21 (the delete-comment pass).
The original wording is preserved under each topic; the file and
symbol each comment was attached to are noted above its text and
checked by `scripts/adr-links.py`. Until 2026-11-29 this record was
named "Aggregate output routing" and also held the decisions of the
aggregate transport; they left with its code and are in the history
of this file.

## aggregate-transport-removal

Source: `macos/Sources/NoicanMenuBar/AppState.swift`, `AppState.startEngine`.

Decided 2026-11-29 by the owner: the aggregate transport (a private
Aggregate Device of microphone and virtual output behind one AUHAL)
is removed, and every microphone is captured through the split
transport.

The reasons are measurements on hardware. On the aggregate transport
the audio reaching the virtual microphone broke after 37 and after
61 minutes in two runs and went silent some 15 to 20 minutes later,
with no counter or fault in the app, while the split transport ran
75 minutes clean twice
(`docs/acceptance/2026-11-29-aggregate-long-run-failure-and-split-control.md`).
The drift compensation the aggregate requested for the virtual
output read back as off after creation, and turning it on through
the sub-device property did not stop the delay from slipping at
the full difference of the two device clocks
(`docs/acceptance/2026-11-29-aggregate-drift-compensation-check.md`).
A cheap repair was therefore not in sight, and keeping a second
transport that is known to fail costs every change two code paths.

What the removal gives up: the aggregate transport delivered the
microphone about 41 ms earlier than the split transport at a 50 ms
cushion and used less CPU
(`docs/acceptance/2026-11-29-split-cushion-delay-sweep.md`). The
split cushion for 48 kHz microphones was lowered to 35 ms to win
part of that back (`docs/adr/0003-coreaudio-transport.md`, section
`split-cushion-experiment`). A candidate that was not tried is to
steer the virtual device's own clock so that no resampling cushion
is needed.

A start now always asks the virtual output, and a microphone that
advertises it, to run at 48 kHz, reads the microphone's live nominal
rate, and hands both devices to the split transport. A rate the
split transport cannot convert, or one that cannot be read, is
refused by the engine's capture-rate validation; the aggregate
path's own refusal message for that case is gone with it.

Source: `macos/Sources/NoicanMenuBar/CoreAudioDevices.swift`, `AudioDeviceCatalog.ensure48k`.

Switches `device` to 48 kHz (polling the asynchronous change), or
throws when it cannot run there. The virtual output must be held at
the 48 kHz engine rate for consumers. A microphone that advertises
48 kHz is asked to run there best effort: without it a device left
at a telephony rate by another app would be captured narrow-band
although it can do better; a refusal is ignored and the device is
captured at the rate it has.

## split-render-channels

Source: `crates/noican-coreaudio/src/routing.rs`, `split_render_channels`.

The split transport (`macos::split`) has no aggregate and no map:
its output-only AUHAL sits on the virtual output device alone, so
AUHAL's identity map is already right. It renders dual mono — one
client channel per virtual-output channel — and until PR #29 its
render format was hard-wired to two channels, i.e. to the 0.1.0
driver. [`split_render_channels`] replaces that constant with the
channel count read from the device, so a 1-channel virtual output
(the Noican driver from 0.2.0 on, shaped like Krisp's or `JoyCast`'s)
gets a mono client format and a 2-channel one (stock `BlackHole` 2ch,
the 0.1.0 driver) keeps its stereo one; whether AUHAL would even
accept a 2-channel client format on a 1-channel device is unverified,
and matching the device removes the question.

Where the count comes from was decided against these criteria: no FFI
change (the `noican_engine_start_native` signature is a three-file
contract — `noican.h`, `RustEngine.swift`, `noican-ffi` — and the
Swift call site lives in a file at its lint length limit); as few
Core Audio behaviours as possible that hardware has not already
shown; every virtual output (1 ch, 2 ch, stock `BlackHole` 2ch)
served by the same code; a refusal, never a silent fallback, when
the count is unusable; and the real-time rules of the output
callback untouched.

The alternatives below were weighed while the aggregate transport
still existed and are kept as written.

- **Read it on the Rust side from the output-only AUHAL** — the
  device-side stream format of the output element, once the current
  device is set (`kAudioUnitScope_Output`, element 0; TN2091: the
  device format, never writable, so the client format cannot leak
  into the read). This is the exact read the aggregate path already
  performs on its unit (`device_output_channels`), where hardware has
  shown it to return the device's total output channel count
  (2026-09-05, 2- and 4-channel aggregates). No FFI change; the
  value describes the very device the unit is bound to; one call, and
  its only unverified aspect is that the same property behaves the
  same on an output-only unit — which hardware acceptance pins
  (`docs/macos-hardware-test.md`, native-rate section: the `Split
  output routing` line). **Chosen.**
- **Pass it from Swift through the FFI**, as the aggregate path does
  (`AudioDeviceCatalog.liveOutputChannelCount` after the 48 kHz
  switch). Rejected: it costs the three-file FFI change, and the
  number it carries is not a *composed* layout that needs checking
  against the device — on this path the virtual output *is* the
  device, so the Swift value and the AUHAL read would describe the
  same single device through two Core Audio APIs. The aggregate path's
  double check guards a derived position (microphone outputs ahead of
  the virtual output); nothing is derived here. The read-back after
  `AudioUnitInitialize` recorded in the routing description gives the
  same diagnostic value without the extra channel.
- **Both: Swift passes the count and Rust cross-checks it against the
  AUHAL read** (the aggregate pattern verbatim). Superset of the two
  above in cost — the FFI change *and* the AUHAL read — and the
  cross-check can only turn a start that would work into a refusal
  (a disagreement between two readings of one device is a Core Audio
  fault, not a layout the app can act on). Rejected.
- **Read `kAudioDevicePropertyStreamConfiguration` on the device ID
  from Rust** (the property the Swift catalog uses). Same result as
  the chosen option with a second, larger block of unsafe property
  code (a variable-size `AudioBufferList`), where the AUHAL read is a
  fixed-size struct through a helper that already exists. Rejected.
- **Set no client format and take AUHAL's default.** The default
  stream format of an audio unit is non-interleaved 32-bit float
  (Audio Unit Programming Guide, "Commonly Used Properties") — one
  buffer per channel — while the output callback writes a single
  interleaved buffer; it would silence every channel but the first,
  and AUHAL's default channel count on a freshly bound device is not
  documented. Rejected.
- **Keep a mono client format and let AUHAL fan out.** AUHAL does
  not: the identity map sends client channel 0 to device channel 0
  and leaves the rest silent — the left-ear-only result PR #26
  measured on the aggregate path. Rejected.

No candidate dominating the chosen one was found: every alternative
either adds the FFI change, adds unsafe code, or adds an unverified
AUHAL behaviour without removing the one read the chosen option
makes.

## audio-stall-detection

Source: `macos/NoicanState/Sources/NoicanState/AppEvent.swift`, `AppEvent.audioStalled`.

The health poll saw no frames for three consecutive seconds while
running (unplugged mic, coreaudiod restart, post-sleep stall).

## dual-mono-rendering

Source: `crates/noican-coreaudio/src/callback.rs`, `fill_dual_mono`.

Writes one mono engine sample per frame into an interleaved render
buffer, duplicated into all of the frame's `channels` (dual mono).

This is the shape both render callbacks (split output, preview
monitor) produce. `next` supplies the samples, one
call per frame; a frame it cannot serve (`None`) renders silence. A
zero channel count is treated as mono, as in [`render_geometry`].
Returns whether any frame received a real sample.

## loopback-device-exclusion

Source: `macos/Sources/NoicanMenuBar/CoreAudioDevices.swift`, `AudioDeviceCatalog.isNoicanVirtualDevice`.

True for a loopback device Noican can route into: stock BlackHole
2ch (the Phase 0 device) or the Noican-branded driver. It registers
input channels too, but selecting it as the microphone would only
feed the loopback back into itself, so pickers must exclude it.

Keep in sync with the Rust preview-monitor policy
(`classify_monitor_target` in crates/noican-coreaudio/src/monitor.rs),
which matches the same UIDs and additionally rejects any
virtual/aggregate transport.

Source: `macos/Sources/NoicanMenuBar/CoreAudioDevices.swift`, `AudioDeviceCatalog.isSelectableInput`.

True for devices that make sense as the physical microphone. Virtual
devices (JoyCast, other loopbacks — they report the `virt` transport
type) and aggregates are excluded: routing another virtual mic into
Noican would double-process or loop audio.

## split-output-routing

Source: `crates/noican-coreaudio/src/macos/split.rs`, `build_output_half`.

Builds the output half of the split transport: an output-only AUHAL
on the virtual output with the render callback attached and the unit
initialized, ready to be started. Also returns the routing
description for [`Runtime::routing_description`]: the virtual
output's reported channel count, the render format set from it, and
that format read back after `AudioUnitInitialize`.

Source: `crates/noican-coreaudio/src/macos/split.rs`, `describe_applied_render_format`.

Reads the client render format back for the start-time diagnostics,
after `AudioUnitInitialize` — the point where AUHAL reconciles the
client format with the device. Never fails the
start: an unreadable format is reported as such.

Source: `crates/noican-coreaudio/src/macos/split.rs`, `configure_output_auhal`.

Output-only AUHAL on the virtual output: input disabled, mono 48 kHz
engine samples rendered as interleaved packed float with **one
client channel per virtual-output channel**. Returns that channel
count. The control plane switches the virtual output device itself
to 48 kHz before starting this transport (it feeds consumers and
must stay at the engine rate), so no device-side rate conversion is
involved.

The channel count is read from the device-side format of the output
element once the current device is set
([`device_output_channels`]) and validated by
[`split_render_channels`] (a device reporting no output channels
refuses the start; there is no fallback width). The decision record
for reading it here rather than receiving it from the control plane
is in section `split-render-channels`. That the read behaves on an
output-only unit is what the hardware `Split output routing` log
line pins (docs/macos-hardware-test.md).

No channel map is needed here: this unit sits on the virtual output device
alone, so AUHAL's identity map already lands client channel `i` on
the virtual output's channel `i` for every channel the device has —
a microphone's own output channels never appear in front of them on
this transport. The render callback sizes its per-frame duplication
from the buffer AUHAL hands it, so the callback code is the same for
any width.

## split-output-stall-detection

Source: `crates/noican-coreaudio/src/pump.rs`, `OUTPUT_STALL_BLOCKS`.

Consecutive engine blocks the output callback may stay silent before
the worker flags a fault (3 s of processed capture at 10 ms blocks,
matching the control plane's stall horizon). The capture callback
keeps the frame heartbeat advancing when the output device is dead,
so the output side carries its own pulse
counter and the worker faults when it stops moving while capture is
alive. Watching the callback pulse — not ring occupancy — keeps a
transient ring-filling hiccup from latching a false fault: a full
ring drains only at the servo's ppm trickle, but a live callback
keeps pulsing regardless.

Source: `crates/noican-coreaudio/src/macos/split.rs`, `OutputContext::pulses`.

Heartbeat: render callbacks delivered since start (relaxed
atomic add is real-time safe). The worker watches it to detect a
virtual-output side that stopped calling back (see
[`OUTPUT_STALL_BLOCKS`]).

Source: `crates/noican-coreaudio/src/pump.rs`, `ClockBridge::follow`.

Output-side heartbeat (see OUTPUT_STALL_BLOCKS): blocks
only run while capture delivers, so a pulse counter that
stops moving here means the output callback went silent
while the microphone is still alive.

Source: `crates/noican-coreaudio/src/macos/split.rs`, `output_render_callback`.

Heartbeat for the worker's output-side stall watch (relaxed
atomic add: real-time safe, like the capture frame counter).

## transport-routing-diagnostics

Source: `crates/noican-ffi/src/lib.rs`, `noican_engine_routing_description`.

Diagnostic: how the running transport routes the engine output into
the virtual output.

The description carries the output channel count AUHAL reports for
the virtual output device, the render format sized from it, and
that format read back after initialize. Copies the description as UTF-8 and returns
the required byte count including the terminating NUL; returns 0
while stopped or for a null handle. Takes the control mutex (meant
for the one-time start log, not the poll path).

# Safety

`handle` must be null or a live engine handle. A non-null `buffer`
must be writable for `capacity` bytes.

Source: `macos/Sources/NoicanMenuBar/RustEngine.swift`, `RustEngine.routingDescription`.

Diagnostic: how the running transport routes the engine output
into the virtual output — the virtual output's reported channel
count, the render format sized from it, and its read-back — or nil
while
stopped. Reads the control mutex — for the one-time start log
only.

## virtual-output-routing-fail-closed

Source: `crates/noican-coreaudio/src/lib.rs`, `CoreAudioError::OutputRouting`.

The engine output could not be routed to the virtual output's
channels: the virtual output device reports no output channels to
size the render format from (see [`routing`]). Refusing to start is deliberate — a
guessed width could be refused by AUHAL, or misdescribe the
device, and leave the virtual microphone silent.
