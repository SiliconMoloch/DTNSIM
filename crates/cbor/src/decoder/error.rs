#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    InputEndedTooEarly,
    ReservedAI,
    UnexpectedBreak,
    BreakInsteadOfMapValue,
    InvalidIndefiniteStringChunk,
    InvalidUtf8,
    TooDeepNesting,
}
