//! The debugger's lifecycle as a pure state machine, independent of threads and UI. The session
//! thread and the toolbar both ask it what is allowed, so a button is enabled exactly when the
//! command would be accepted.

use super::commands::DebugCommand;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DebugState {
    /// No session.
    #[default]
    Idle,
    /// A session exists and has not started running the script yet.
    Preparing,
    Running,
    /// A pause was requested and the script has not reached a safepoint yet.
    Pausing,
    /// Stopped at a safepoint; the script's state is stable and can be inspected.
    Paused,
    /// A stop was requested and the script has not unwound yet.
    Stopping,
    /// The script ran to its end, or was stopped.
    Completed,
    /// The session could not start, or the script failed and the user is done with it.
    Failed,
}

/// What happened to the session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trigger {
    Start,
    Began,
    PauseRequested,
    Stopped,
    Resumed,
    StopRequested,
    Finished,
    Errored,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{from:?} cannot take {trigger:?}")]
pub struct InvalidTransition {
    pub from: DebugState,
    pub trigger: Trigger,
}

impl DebugState {
    pub fn on(self, trigger: Trigger) -> Result<Self, InvalidTransition> {
        use DebugState::*;
        use Trigger::*;
        let next = match (self, trigger) {
            (Idle | Completed | Failed, Start) => Preparing,
            (Preparing, Began) => Running,
            (Running, PauseRequested) => Pausing,
            (Running | Pausing, Stopped) => Paused,
            (Paused, Resumed) => Running,
            (Pausing, Resumed) => Running,
            (Preparing | Running | Pausing | Paused, StopRequested) => Stopping,
            (Stopping, StopRequested) => Stopping,
            (Running | Pausing | Stopping, Finished) => Completed,
            (Preparing | Running | Pausing | Paused | Stopping, Errored) => Failed,
            (Paused, Finished) => Completed,
            (from, trigger) => return Err(InvalidTransition { from, trigger }),
        };
        Ok(next)
    }

    pub fn is_active(self) -> bool {
        matches!(
            self,
            Self::Preparing | Self::Running | Self::Pausing | Self::Paused | Self::Stopping
        )
    }

    /// Whether `command` is accepted now. `paused_on_error` is true when the stop is a runtime
    /// error: the script cannot go on, so only inspecting, stopping and restarting remain.
    pub fn allows(self, command: DebugCommand, paused_on_error: bool) -> bool {
        use DebugCommand::*;
        match command {
            Continue | StepInto | StepOver | StepOut => self == Self::Paused && !paused_on_error,
            Pause => self == Self::Running,
            Stop => matches!(
                self,
                Self::Preparing | Self::Running | Self::Pausing | Self::Paused
            ),
            Restart => matches!(
                self,
                Self::Running | Self::Pausing | Self::Paused | Self::Completed | Self::Failed
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DebugState::*;
    use Trigger::*;

    fn walk(start: DebugState, triggers: &[Trigger]) -> DebugState {
        triggers
            .iter()
            .fold(start, |state, trigger| state.on(*trigger).unwrap())
    }

    #[test]
    fn a_session_runs_pauses_resumes_and_completes() {
        assert_eq!(
            walk(Idle, &[Start, Began, Stopped, Resumed, Finished]),
            Completed
        );
    }

    #[test]
    fn stop_is_accepted_from_every_active_state_and_twice() {
        for state in [Preparing, Running, Pausing, Paused] {
            let stopping = state.on(StopRequested).unwrap();
            assert_eq!(stopping, Stopping);
            assert_eq!(stopping.on(StopRequested), Ok(Stopping));
            assert_eq!(stopping.on(Finished), Ok(Completed));
        }
    }

    #[test]
    fn commands_are_enabled_only_where_they_would_be_accepted() {
        use DebugCommand::*;
        for command in [Continue, StepInto, StepOver, StepOut] {
            assert!(Paused.allows(command, false));
            assert!(!Paused.allows(command, true), "{command:?} after an error");
            for state in [
                Idle, Preparing, Running, Pausing, Stopping, Completed, Failed,
            ] {
                assert!(!state.allows(command, false), "{command:?} in {state:?}");
            }
        }
        assert!(Running.allows(Pause, false));
        assert!(!Paused.allows(Pause, false));
        assert!(Paused.allows(Stop, true));
        assert!(!Idle.allows(Stop, false));
        assert!(!Stopping.allows(Stop, false));
        assert!(Paused.allows(Restart, true));
        assert!(Completed.allows(Restart, false));
        assert!(!Idle.allows(Restart, false));
    }
}
