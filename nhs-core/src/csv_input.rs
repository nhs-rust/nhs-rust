use std::io::{self, Read};

/// Input for the CSV readers. The csv crate records the position *before*
/// skipping empty lines and the LF of a CRLF pair. Work back from the end
/// instead. Only the most recent buffer is needed, even for very long rows.
pub struct CsvInput<R> {
    inner: R,
    offset: u64,
    last: Vec<u8>,
    previous_cr: bool,
    earlier_crs: u64,
    lone_crs: Vec<usize>,
}

impl<R> CsvInput<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            offset: 0,
            last: Vec::new(),
            previous_cr: false,
            earlier_crs: 0,
            lone_crs: Vec::new(),
        }
    }

    /// Pass the reader's position after the record and its untrimmed fields.
    pub fn start_line(&self, byte: u64, line: u64, fields: &str) -> u64 {
        self.start_line_fields(byte, line, [fields])
    }

    /// Count quoted line endings per field, so a CR at the end of one
    /// field cannot combine with an LF at the start of the next.
    pub fn start_line_fields<'a>(
        &self,
        byte: u64,
        line: u64,
        fields: impl IntoIterator<Item = &'a str>,
    ) -> u64 {
        // csv counts LF bytes. A record terminated by CR (including CRLF)
        // or EOF has no final LF in the consumed bytes.
        let consumed = byte.saturating_sub(self.offset) as usize;
        let ended_with_lf = self
            .last
            .get(..consumed)
            .is_some_and(|s| s.ends_with(b"\n"));
        let crs = self.earlier_crs + self.lone_crs.partition_point(|&i| i < consumed) as u64;
        let embedded = fields
            .into_iter()
            .map(|field| {
                let bytes = field.as_bytes();
                bytes
                    .iter()
                    .enumerate()
                    .filter(|&(i, b)| {
                        *b == b'\n' || (*b == b'\r' && bytes.get(i + 1) != Some(&b'\n'))
                    })
                    .count() as u64
            })
            .sum::<u64>();
        line + crs - u64::from(ended_with_lf) - embedded
    }
}

impl<R: Read> Read for CsvInput<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        // Clear the buffer even at EOF. A final LF inside an unclosed
        // quoted field is data, not a record terminator.
        self.offset += self.last.len() as u64;
        // Count a lone CR only once the following byte is consumed.
        // A trailing CR may still be the first byte of a split CRLF.
        self.earlier_crs += self.lone_crs.len() as u64;
        self.lone_crs.clear();
        for (i, &b) in buf[..n].iter().enumerate() {
            if self.previous_cr && b != b'\n' {
                self.lone_crs.push(i);
            }
            self.previous_cr = b == b'\r';
        }
        if n == 0 && self.previous_cr {
            self.earlier_crs += 1;
            self.previous_cr = false;
        }
        self.last.clear();
        self.last.extend_from_slice(&buf[..n]);
        Ok(n)
    }
}
