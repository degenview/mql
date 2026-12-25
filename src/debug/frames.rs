//! The debugger's own call stack.
//!
//! The interpreter keeps a frame per user-function call; while a debugger is attached, each call
//! reports its function and call site here so a stopped script can show who called whom and what
//! each caller's variables were.

use crate::span::Span;

/// Where a frame is, as the editor wants it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Location {
    /// One-based.
    pub line: usize,
    /// One-based.
    pub column: usize,
    /// Byte offset in the source file of the statement.
    pub offset: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FrameKind {
    /// A user function, method or event handler.
    Function(String),
}

/// A frame as shown to the person debugging.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameInfo {
    /// Position from the bottom of the stack: 0 is the outermost event handler.
    pub index: usize,
    pub kind: FrameKind,
    /// "OnCalculate()", "f()".
    pub label: String,
    pub location: Option<Location>,
    pub call_site: Option<Span>,
}

#[derive(Clone, Debug)]
pub(crate) struct Frame {
    pub kind: FrameKind,
    pub label: String,
    /// The call expression in the caller that made this frame; `None` for a host call.
    pub call_site: Option<Span>,
    /// The statement this frame is about to run or is in the middle of.
    pub location: Option<Location>,
}

impl Frame {
    pub(crate) fn of(index: usize, frame: &Frame) -> FrameInfo {
        FrameInfo {
            index,
            kind: frame.kind.clone(),
            label: frame.label.clone(),
            location: frame.location,
            call_site: frame.call_site,
        }
    }
}
