use crate::{Decimal, Error, Row};
use csv::StringRecord;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Column positions, found from the header row.
#[derive(Debug, Clone)]
struct Columns {
    year_month: usize,
    practice_code: usize,
    practice_name: Option<usize>,
    chemical_substance_code: Option<usize>,
    presentation_code: usize,
    presentation_name: Option<usize>,
    snomed_code: Option<usize>,
    items: usize,
    quantity: usize,
    total_quantity: usize,
    adq_usage: Option<usize>,
    nic: usize,
    actual_cost: usize,
    unidentified: Option<usize>,
}

impl Columns {
    fn from_header(header: &StringRecord, line: u64) -> Result<Self, Error> {
        let find = |names: &[&str]| -> Result<Option<usize>, Error> {
            let mut positions = header
                .iter()
                .enumerate()
                .filter(|(_, h)| names.iter().any(|n| h.trim().eq_ignore_ascii_case(n)))
                .map(|(i, _)| i);
            let first = positions.next();
            if let (Some(a), Some(b)) = (first, positions.next()) {
                return Err(Error::InvalidValue {
                    line,
                    column: "header",
                    value: format!("duplicate {} in columns {} and {}", names[0], a + 1, b + 1),
                });
            }
            Ok(first)
        };
        let need = |names: &[&'static str]| find(names)?.ok_or(Error::MissingColumn(names[0]));
        let year_month = need(&["YEAR_MONTH"])?;
        let practice_code = need(&["PRACTICE_CODE"])?;
        let presentation_code = need(&["BNF_PRESENTATION_CODE", "BNF_CODE"])?;
        let retired = header[presentation_code]
            .trim()
            .eq_ignore_ascii_case("BNF_CODE");
        // BNF_CHEMICAL_SUBSTANCE changed from a code to a description.
        // Check for duplicate aliases even for the description we discard.
        let chemical_substance_code = if retired {
            find(&["CHEMICAL_SUBSTANCE_BNF_DESCR"])?;
            find(&["BNF_CHEMICAL_SUBSTANCE_CODE", "BNF_CHEMICAL_SUBSTANCE"])?
        } else {
            find(&["BNF_CHEMICAL_SUBSTANCE", "CHEMICAL_SUBSTANCE_BNF_DESCR"])?;
            find(&["BNF_CHEMICAL_SUBSTANCE_CODE"])?
        };
        Ok(Self {
            year_month,
            practice_code,
            practice_name: find(&["PRACTICE_NAME"])?,
            chemical_substance_code,
            presentation_code,
            presentation_name: find(&["BNF_PRESENTATION_NAME", "BNF_DESCRIPTION"])?,
            snomed_code: find(&["SNOMED_CODE"])?,
            items: need(&["ITEMS"])?,
            quantity: need(&["QUANTITY"])?,
            total_quantity: need(&["TOTAL_QUANTITY"])?,
            adq_usage: find(&["ADQ_USAGE", "ADQUSAGE"])?,
            nic: need(&["NIC"])?,
            actual_cost: need(&["ACTUAL_COST"])?,
            unidentified: find(&["UNIDENTIFIED"])?,
        })
    }
}

/// A streaming EPD reader: an iterator of [`Row`]s that holds one row at a time.
///
/// The first row must be the header; columns are found by name.
pub struct Reader<R> {
    csv: csv::Reader<nhs_core::CsvInput<R>>,
    columns: Columns,
    width: usize,
    record: StringRecord,
}

impl Reader<File> {
    /// Open an EPD CSV file.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::new(File::open(path)?)
    }
}

impl<R: Read> Reader<R> {
    /// Read the header row from `reader`. `reader` need not be buffered.
    pub fn new(reader: R) -> Result<Self, Error> {
        let mut csv = csv::ReaderBuilder::new()
            .has_headers(true)
            // `read_row` checks the length, after skipping blank rows.
            .flexible(true)
            .buffer_capacity(1 << 20)
            .from_reader(nhs_core::CsvInput::new(reader));
        let header = csv.headers()?.clone();
        let width = header.len();
        let end = csv.position();
        let line = csv
            .get_ref()
            .start_line_fields(end.byte(), end.line(), header.iter());
        let columns = Columns::from_header(&header, line)?;
        Ok(Self {
            csv,
            columns,
            width,
            record: StringRecord::new(),
        })
    }

    /// The header row.
    pub fn headers(&mut self) -> Result<&StringRecord, Error> {
        Ok(self.csv.headers()?)
    }

    /// Read the next row, or `None` at the end of the file. Blank rows are skipped.
    ///
    /// After an error in one row, the next call reads the row after it.
    pub fn read_row(&mut self) -> Result<Option<Row>, Error> {
        loop {
            if !self.csv.read_record(&mut self.record)? {
                return Ok(None);
            }
            if !self.record.iter().all(|f| f.trim().is_empty()) {
                break;
            }
        }
        let r = &self.record;
        let c = &self.columns;
        let line = || {
            let end = self.csv.position();
            self.csv
                .get_ref()
                .start_line_fields(end.byte(), end.line(), r.iter())
        };
        if r.len() != self.width {
            return Err(Error::ColumnCount {
                line: line(),
                expected: self.width,
                found: r.len(),
            });
        }
        let get = |i: usize| r[i].trim();
        let opt = |i: Option<usize>| i.map(get).unwrap_or("");
        let invalid = |column: &'static str, value: &str| Error::InvalidValue {
            line: line(),
            column,
            value: value.to_owned(),
        };
        let need = |i: usize, column: &'static str| match get(i) {
            "" => Err(invalid(column, "")),
            v => Ok(v.to_owned()),
        };
        let dec = |i: usize, column: &'static str| {
            let v = get(i);
            parse_decimal(v).ok_or_else(|| invalid(column, v))
        };
        let ym = get(c.year_month);
        let items_s = get(c.items);
        let snomed = opt(c.snomed_code);
        Ok(Some(Row {
            year_month: ym.parse().map_err(|_| invalid("YEAR_MONTH", ym))?,
            practice_code: need(c.practice_code, "PRACTICE_CODE")?,
            practice_name: opt(c.practice_name).to_owned(),
            bnf_chemical_substance_code: opt(c.chemical_substance_code).to_owned(),
            bnf_presentation_code: need(c.presentation_code, "BNF_PRESENTATION_CODE")?,
            bnf_presentation_name: opt(c.presentation_name).to_owned(),
            snomed_code: if snomed.is_empty() {
                None
            } else {
                Some(snomed.parse().map_err(|_| invalid("SNOMED_CODE", snomed))?)
            },
            items: parse_count(items_s).ok_or_else(|| invalid("ITEMS", items_s))?,
            quantity: dec(c.quantity, "QUANTITY")?,
            total_quantity: dec(c.total_quantity, "TOTAL_QUANTITY")?,
            adq_usage: match c.adq_usage.map(get) {
                None | Some("") => None,
                Some(v) => Some(parse_decimal(v).ok_or_else(|| invalid("ADQ_USAGE", v))?),
            },
            nic: dec(c.nic, "NIC")?,
            actual_cost: dec(c.actual_cost, "ACTUAL_COST")?,
            unidentified: match opt(c.unidentified) {
                "Y" | "y" => true,
                "N" | "n" | "" => false,
                v => return Err(invalid("UNIDENTIFIED", v)),
            },
        }))
    }
}

// Decimal's FromStr rounds excess precision. Report it as a bad field instead.
fn parse_decimal(value: &str) -> Option<Decimal> {
    // Decimal permits Rust-style digit separators. EPD fields are plain numbers.
    if value.contains('_') {
        return None;
    }
    Decimal::from_str_exact(value).ok().or_else(|| {
        let (base, exponent) = value.split_once(['e', 'E'])?;
        // from_scientific strips '-' before parsing an unsigned exponent,
        // whose parser also accepts a leading '+'. Allow only one sign.
        let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Decimal::from_str_exact(base).ok()?;
        Decimal::from_scientific(value).ok()
    })
}

/// A whole number, allowing a trailing `.` or `.0` as the EPD sometimes writes.
fn parse_count(s: &str) -> Option<u64> {
    let whole = match s.split_once('.') {
        Some((w, frac)) if frac.bytes().all(|b| b == b'0') => w,
        Some(_) => return None,
        None => s,
    };
    whole.parse().ok()
}

impl<R: Read> Iterator for Reader<R> {
    type Item = Result<Row, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        self.read_row().transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::parse_count;

    #[test]
    fn counts() {
        assert_eq!(parse_count("2"), Some(2));
        assert_eq!(parse_count("2."), Some(2));
        assert_eq!(parse_count("2.00"), Some(2));
        assert_eq!(parse_count("2.5"), None);
        assert_eq!(parse_count(""), None);
        assert_eq!(parse_count("-1"), None);
    }
}
