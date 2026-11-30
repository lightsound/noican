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

@Suite("Automatic restart after an engine fault")
struct FaultRestartTests {
    @Test("The first fault rebuilds the running session in the same mode")
    func firstFaultRestarts() {
        for mode in [EngineMode.on, .preview] {
            let running = runningModel(mode: mode)
            let (state, effects) = step(running, .engineFaulted(uptime: 500))
            let attempt = StartAttempt(
                modelID: "dfn3", inputUID: builtInMic.uid, monitor: mode == .preview
            )
            #expect(effects == [.stopEngine, .startEngine(attempt)], "\(mode)")
            #expect(state.mode == mode)
            #expect(state.lastFaultRestartUptime == 500)
            #expect(state.engineErrorMessage == nil)

            let recovered = drive(state, [.startCompleted(error: nil)])
            #expect(recovered.transportSession?.inputUID == builtInMic.uid)
        }
    }

    @Test("A Preview disarmed by a feedback trip stays disarmed through the restart")
    func tripDisarmSurvivesRestart() {
        let disarmed = drive(runningModel(mode: .preview), [
            .monitorTripped, .monitorChangeCompleted(error: nil)
        ])
        #expect(disarmed.mode == .preview)
        #expect(disarmed.liveRunningSession?.isMonitorArmed == false)
        let (state, effects) = step(disarmed, .engineFaulted(uptime: 500))
        let attempt = StartAttempt(modelID: "dfn3", inputUID: builtInMic.uid, monitor: false)
        #expect(effects == [.stopEngine, .startEngine(attempt)])
        let recovered = drive(state, [.startCompleted(error: nil)])
        #expect(recovered.liveRunningSession?.isMonitorArmed == false)
    }

    @Test("A second fault inside the cooldown settles as failed")
    func secondFaultFails() {
        let restarting = drive(runningModel(), [.engineFaulted(uptime: 500)])
        let running = drive(restarting, [.startCompleted(error: nil)])
        let (state, effects) = step(running, .engineFaulted(uptime: 500 + AppReducer.faultRestartCooldown - 1))
        #expect(effects.isEmpty)
        #expect(state.engineErrorMessage == "Audio fault — turn noise cancellation off and on")
        #expect(state.hasLiveTransport)
    }

    @Test("A fault after the cooldown restarts again")
    func faultAfterCooldownRestarts() {
        let restarting = drive(runningModel(), [.engineFaulted(uptime: 500)])
        let running = drive(restarting, [.startCompleted(error: nil)])
        let (state, effects) = step(running, .engineFaulted(uptime: 500 + AppReducer.faultRestartCooldown))
        #expect(effects.first == .stopEngine)
        #expect(state.isBusy)
    }

    @Test("A failed restart reports the start error and does not loop")
    func failedRestartSettles() {
        let restarting = drive(runningModel(), [.engineFaulted(uptime: 500)])
        let failed = drive(restarting, [.startCompleted(error: "device gone")])
        #expect(failed.engineErrorMessage == "device gone")
        let (state, effects) = step(failed, .engineFaulted(uptime: 501))
        #expect(effects.isEmpty)
        #expect(state == failed)
    }
}
