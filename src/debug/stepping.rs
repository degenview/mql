//! When a running script next stops, given how it was told to go on.

use super::commands::Resume;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepMode {
    /// Stop only at breakpoints, errors and pause requests.
    Run,
    /// Stop at the next statement.
    Into,
    /// Stop at the next statement run at `depth` or shallower.
    Over { depth: usize },
    /// Stop at the next statement run shallower than `depth`.
    Out { depth: usize },
}

impl StepMode {
    /// The mode a resume asks for, from a stop at `depth`. `None` for a stop request.
    pub fn after(resume: Resume, depth: usize) -> Option<Self> {
        Some(match resume {
            Resume::Continue => Self::Run,
            Resume::Into => Self::Into,
            Resume::Over => Self::Over { depth },
            Resume::Out => Self::Out { depth },
            Resume::Stop => return None,
        })
    }

    /// Whether a statement about to run at `depth` is a stop.
    pub fn stops(self, depth: usize) -> bool {
        match self {
            Self::Run => false,
            Self::Into => true,
            Self::Over { depth: from } => depth <= from,
            Self::Out { depth: from } => depth < from,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_stops_everywhere_and_run_nowhere() {
        assert!(StepMode::Into.stops(5));
        assert!(!StepMode::Run.stops(1));
    }

    #[test]
    fn over_skips_deeper_frames_but_stops_in_the_caller() {
        let over = StepMode::Over { depth: 2 };
        assert!(!over.stops(3));
        assert!(over.stops(2));
        assert!(over.stops(1));
    }

    #[test]
    fn out_waits_for_a_shallower_frame() {
        let out = StepMode::Out { depth: 2 };
        assert!(!out.stops(2));
        assert!(!out.stops(3));
        assert!(out.stops(1));
    }

    #[test]
    fn a_stop_resume_has_no_mode() {
        assert_eq!(StepMode::after(Resume::Stop, 1), None);
        assert_eq!(
            StepMode::after(Resume::Over, 3),
            Some(StepMode::Over { depth: 3 })
        );
    }
}
