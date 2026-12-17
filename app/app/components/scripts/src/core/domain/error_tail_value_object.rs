//! The end of a script's error stream.

/// The bytes kept of the error stream.
pub const ERROR_TAIL_BYTES: usize = 8 * 1024;

/// UTF-8 marks every byte of a character after its first by these two bits.
const CONTINUATION_MASK: u8 = 0b1100_0000;
const CONTINUATION_MARK: u8 = 0b1000_0000;

/// The last [`ERROR_TAIL_BYTES`] of what a script wrote to its error stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorTailValueObject {
    kept: Vec<u8>,
    is_cut: bool,
}

impl ErrorTailValueObject {
    /// Adds the next piece and forgets the oldest bytes past the limit.
    pub fn push(&mut self, bytes: &[u8]) {
        self.kept.extend(bytes);
        let surplus = self.kept.len().saturating_sub(ERROR_TAIL_BYTES);
        self.kept.drain(..surplus);
        self.is_cut |= surplus > 0;
    }

    /// The kept part; a cut never splits a character.
    #[must_use]
    pub fn text(&self) -> String {
        let split = if self.is_cut {
            split_start(&self.kept)
        } else {
            0
        };
        String::from_utf8_lossy(&self.kept[split..]).into_owned()
    }
}

/// The bytes at the start that only end a character.
fn split_start(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .take_while(|&&byte| byte & CONTINUATION_MASK == CONTINUATION_MARK)
        .count()
}

#[cfg(test)]
#[path = "error_tail_value_object_test.rs"]
mod error_tail_value_object_test;
