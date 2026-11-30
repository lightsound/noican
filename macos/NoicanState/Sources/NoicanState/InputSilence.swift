extension AppReducer {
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

    static func clearTransportReadings(_ state: inout AppModel) {
        state.virtualOutputLevel = .nominal
        state.isInputSilent = false
    }
}
