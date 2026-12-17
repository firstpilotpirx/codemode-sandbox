//! What a script printed.

/// The beginning of a script's output, up to a limit, and the length of all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintedOutputValueObject {
    kept: Vec<u8>,
    limit: usize,
    total_bytes: usize,
}

impl PrintedOutputValueObject {
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            kept: Vec::new(),
            limit,
            total_bytes: 0,
        }
    }

    /// Adds the next piece: kept up to the limit, only counted after it.
    pub fn push(&mut self, bytes: &[u8]) {
        let room = self.limit - self.kept.len();
        self.kept.extend(bytes.iter().take(room));
        self.total_bytes = self.total_bytes.saturating_add(bytes.len());
    }

    /// The kept part; a cut never splits a character.
    #[must_use]
    pub fn text(&self) -> String {
        let split = if self.is_cut() {
            split_end(&self.kept)
        } else {
            0
        };
        String::from_utf8_lossy(&self.kept[..self.kept.len() - split]).into_owned()
    }

    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }

    #[must_use]
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.total_bytes > self.limit
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.total_bytes == 0
    }
}

/// The bytes at the end that only begin a character.
fn split_end(bytes: &[u8]) -> usize {
    let end = bytes
        .utf8_chunks()
        .last()
        .map_or(&[][..], |chunk| chunk.invalid());
    if only_begins_character(end) {
        end.len()
    } else {
        0
    }
}

fn only_begins_character(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_err_and(|error| error.error_len().is_none())
}

#[cfg(test)]
#[path = "printed_output_value_object_test.rs"]
mod printed_output_value_object_test;
