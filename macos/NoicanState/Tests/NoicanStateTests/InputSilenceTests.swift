import Testing

@testable import NoicanState

@Suite("Input silence notice")
struct InputSilenceReducerTests {
    @Test("A silent input names the session's microphone and clears when signal returns")
    func showAndClear() {
        let running = runningModel()
        let (shown, effects) = step(running, .inputSilenceObserved(true))
        #expect(effects.isEmpty)
        #expect(shown.inputSilenceNotice?.contains(builtInMic.name) == true)
        #expect(shown.inputSilenceNotice?.contains("\n") == false)
        #expect(shown.machine == running.machine)
        #expect(shown.statusText == "Running")
        #expect(!shown.isModeUnfulfilled)

        let cleared = drive(shown, [.inputSilenceObserved(false)])
        #expect(cleared.inputSilenceNotice == nil)
        #expect(cleared == running)
    }

    @Test("Readings are ignored without a live transport")
    func ignoredWithoutTransport() {
        for model in [readyModel(), drive(readyModel(), [tap(.on)])] {
            let (state, effects) = step(model, .inputSilenceObserved(true))
            #expect(state == model)
            #expect(effects.isEmpty)
        }
    }

    @Test("Any engine teardown clears the notice")
    func clearedOnTeardown() {
        let shown = drive(runningModel(), [.inputSilenceObserved(true)])
        #expect(shown.inputSilenceNotice != nil)

        let off = drive(shown, [tap(.off, isEngineRunning: true)])
        #expect(!off.isInputSilent)
        #expect(off.inputSilenceNotice == nil)

        let stalled = drive(shown, [.audioStalled])
        #expect(stalled.inputSilenceNotice == nil)

        let rebuilding = drive(shown, [.microphoneSelected(usbMic.uid)])
        #expect(rebuilding.isBusy)
        #expect(rebuilding.inputSilenceNotice == nil)
    }
}
