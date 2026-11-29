# Hardware test: Composite input/output microphone

Part of the [macOS Build and Hardware Test Plan](../macos-hardware-test.md).

## Composite input/output microphone (headphone-equipped USB microphone)

A microphone that has output channels of its own — a USB microphone
with a headphone jack such as the Shure MV7+, or an audio interface —
must not receive Noican's output on those channels, and recordings
from the virtual microphone must carry audio. The transport opens an
output-only AUHAL on the virtual output device alone, so the
microphone's outputs are never part of the device Noican renders to;
this procedure confirms that on hardware. (The aggregate transport,
where such a microphone's outputs preceded the virtual output and
once swallowed the engine output, was removed on 2026-11-29; its
procedure and records are in the history of this file and under
`docs/acceptance/`.)

1. Connect the composite device. Note its input rate and its output
   channel count (Audio MIDI Setup).
2. Plug wired headphones into the *device's own* headphone jack, and
   make a different device (the built-in output, or other headphones)
   the system default output.
3. Select the composite device as the microphone, select `Passthrough`
   or `DeepFilterNet3 48k`, then select On. The engine must reach
   `Running`. Read the routing line from Console (subsystem
   `com.lightsound.noican`, category `engine-diagnostics`, or the
   `log stream` command from
   [output-underrun-diagnostics.md](output-underrun-diagnostics.md)):
   `Split output routing: virtual output channels N, render format
   requested N ch, …`. N must be the virtual output's channel count (1
   with the current Noican driver), whatever the microphone's own
   output channel count is. Record the line verbatim.
4. Record 30+ seconds of speech from the Noican virtual microphone in
   QuickTime (or CleanShot / OBS). The recording must be non-silent,
   intelligible, and — at 100% strength — processed (materially differs
   from a raw-microphone control).
5. While recording, listen on the headphones plugged into the
   microphone's own jack: **nothing from Noican** may come out of them
   (the device's own hardware monitoring, if it has any, is unrelated
   and may be audible — distinguish it by muting the device's monitor
   control).
6. Select Preview: the processed voice must play on the system default
   output, the recording must continue unaffected, and the microphone's
   own headphone jack must still stay silent.
7. Switch models while recording (bounded fade only) and watch Console
   for the underrun line — a light model must log zero underruns.
8. Switch to the built-in microphone while running: after the brief
   busy state, recordings from the virtual microphone must still carry
   audio. Switch back to the composite device: audio must return.
9. *(If available)* Repeat 3–4 with an audio interface that has more
   than two outputs.

## Acceptance checklist (composite input/output microphone)

Run the composite input/output microphone procedure above; the build
passes when:

1. **Recordings carry audio**: with a headphone-equipped USB microphone
   (or an interface with outputs) as the input, a QuickTime recording
   from the Noican virtual microphone contains the processed speech —
   not silence. Record the device, its input/output channel counts, and
   the `Split output routing` line.
2. **Nothing leaks to the microphone's own outputs**: Noican's output
   is inaudible on headphones plugged into the microphone's own jack,
   in both On and Preview.
3. **Every channel fed**: the recording carries the same signal on
   every virtual-microphone channel — `channels: 1` on the current
   1-channel Noican driver (two identical channels if QuickTime widens
   it), measured with the
   ["Level integrity" script](level-integrity.md).
4. **Everything else as before**: Preview, model switching, meters, and
   the underrun diagnostics behave as with the built-in microphone.
