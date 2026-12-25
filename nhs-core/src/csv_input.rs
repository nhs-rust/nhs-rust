use std::io::{self, Read};

/// Input for the CSV readers. The csv crate records the position *before*
/// skipping empty lines and the LF of a CRLF pair. Work back from the end
/// instead. Only the most recent buffer is needed, even for very long rows.
pub struct CsvInput<R> {
    inner: R,
    offset: u64,
    last: Vec<u8>,
}

impl<R> CsvInput<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            offset: 0,
            last: Vec::new(),
        }
    }

    /// Pass the reader's position after the record and its untrimmed fields.
    pub fn start_line(&self, byte: u64, line: u64, fields: &str) -> u64 {
        // csv counts LF bytes. A record terminated by CR (including CRLF)
        // or EOF has no final LF in the consumed bytes.
        let consumed = byte.saturating_sub(self.offset) as usize;
        let ended_with_lf = self
            .last
            .get(..consumed)
            .is_some_and(|s| s.ends_with(b"\n"));
        line - u64::from(ended_with_lf) - fields.matches('\n').count() as u64
    }
}

impl<R: Read> Read for CsvInput<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        // Clear the buffer even at EOF. A final LF inside an unclosed
        // quoted field is data, not a record terminator.
        self.offset += self.last.len() as u64;
        self.last.clear();
        self.last.extend_from_slice(&buf[..n]);
        Ok(n)
    }
}
