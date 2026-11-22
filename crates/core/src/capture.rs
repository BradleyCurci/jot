use std::collections::VecDeque;

#[derive(Debug)]
pub struct OutputBuffer {
    pub lines: VecDeque<Line>,
    pub total_bytes: usize,
    pub max_lines: usize,
    pub max_bytes: usize,
}

#[derive(Debug)]
pub struct Line {
    pub stream: Stream,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

impl OutputBuffer {
    pub const DEFAULT_MAX_LINES: usize = 2_000;
    pub const DEFAULT_MAX_BYTES: usize = 256 * 1024;

    pub fn new(max_lines: usize, max_bytes: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            total_bytes: 0,
            max_lines,
            max_bytes,
        }
    }

    // push line from stream to buffer
    pub fn push(&mut self, stream: Stream, raw: &[u8]) {
        if self.max_lines == 0 || self.max_bytes == 0 {
            return;
        }

        let mut text = Self::clean(raw);
        if text.len() > self.max_bytes {
            let mut start = text.len() - self.max_bytes;
            while !text.is_char_boundary(start) {
                start += 1;
            }
            text = text[start..].to_owned();
        }

        self.total_bytes += text.len();
        self.lines.push_back(Line { stream, text });
        self.evict();
    }

    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn clean(raw: &[u8]) -> String {
        let decoded = String::from_utf8_lossy(raw);
        let mut cleaned = String::with_capacity(decoded.len());
        let mut chars = decoded.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch != '\x1b' {
                cleaned.push(ch);
                continue;
            }

            match chars.next() {
                Some('[') => {
                    for ch in chars.by_ref() {
                        if ('@'..='~').contains(&ch) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(ch) = chars.next() {
                        if ch == '\x07' {
                            break;
                        }
                        if ch == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            }
        }

        cleaned.trim_end_matches(['\r', '\n']).to_owned()
    }

    pub fn evict(&mut self) {
        while self.lines.len() > self.max_lines || self.total_bytes > self.max_bytes {
            let Some(line) = self.lines.pop_front() else {
                self.total_bytes = 0;
                break;
            };
            self.total_bytes -= line.text.len();
        }
    }
}

impl Default for OutputBuffer {
    fn default() -> Self {
        Self::new(Self::DEFAULT_MAX_LINES, Self::DEFAULT_MAX_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::{OutputBuffer, Stream};

    #[test]
    fn hundred_thousand_lines_to_buffer() {
        let mut buffer = OutputBuffer::default();
        for i in 0..100_000 {
            let line = format!("Line {i}\n");
            buffer.push(Stream::Stdout, line.as_bytes());

            assert!(buffer.len() <= OutputBuffer::DEFAULT_MAX_LINES);
            assert!(buffer.total_bytes() <= OutputBuffer::DEFAULT_MAX_BYTES);
        }

        let last = buffer.lines().last().unwrap();
        assert_eq!(last.text, "Line 99999");
    }

    #[test]
    fn push_cleans_text_and_evicts_oldest_lines() {
        let mut buffer = OutputBuffer::new(2, 32);
        assert!(buffer.is_empty());
        buffer.push(Stream::Stdout, b"\x1b[31mfirst\x1b[0m\n");
        assert!(!buffer.is_empty());
        buffer.push(Stream::Stderr, b"second\n");
        buffer.push(Stream::Stdout, b"third\n");

        let lines: Vec<_> = buffer.lines().map(|line| line.text.as_str()).collect();
        assert_eq!(lines, ["second", "third"]);
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.total_bytes(), 11);
    }

    #[test]
    fn clean_removes_trailing_carriage_returns_and_newlines() {
        assert_eq!(
            OutputBuffer::clean(b"first\r\nsecond\n\r"),
            "first\r\nsecond"
        );
    }

    #[test]
    fn push_keeps_only_the_tail_of_an_oversized_line() {
        let mut buffer = OutputBuffer::new(2, 4);
        buffer.push(Stream::Stdout, b"abcdef");

        assert_eq!(buffer.lines().next().unwrap().text, "cdef");
        assert_eq!(buffer.total_bytes(), 4);
    }
}
