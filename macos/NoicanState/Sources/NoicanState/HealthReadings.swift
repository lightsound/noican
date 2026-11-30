extension AppReducer {
    static func engineFaulted(
        _ state: AppModel,
        uptime: Double
    ) -> (state: AppModel, effects: [AppEffect]) {
        guard state.mode != .off, !state.isBusy, let session = state.liveSession else {
            return (state, [])
        }
        if let restart = faultRestart(state, uptime: uptime) {
            return restart
        }
        var state = state
        state.machine = .settled(
            .failed("Audio fault — turn noise cancellation off and on", session: session)
        )
        return (state, [])
    }

    static func inputSilenceObserved(
        _ state: AppModel,
        _ isSilent: Bool
    ) -> (state: AppModel, effects: [AppEffect]) {
        guard state.transportSession != nil, state.isInputSilent != isSilent else {
            return (state, [])
        }
        var state = state
        state.isInputSilent = isSilent
        return (state, [])
    }

    static let faultRestartCooldown: Double = 60

    static func faultRestart(
        _ state: AppModel,
        uptime: Double
    ) -> (state: AppModel, effects: [AppEffect])? {
        guard let session = state.liveRunningSession else {
            return nil
        }
        if let last = state.lastFaultRestartUptime, uptime - last < faultRestartCooldown {
            return nil
        }
        var state = state
        state.lastFaultRestartUptime = uptime
        return startTransition(state, monitor: session.isMonitorArmed, revertInputUID: nil)
    }

    static func clearTransportReadings(_ state: inout AppModel) {
        state.virtualOutputLevel = .nominal
        state.isInputSilent = false
    }
}
