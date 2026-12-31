use crate::{ChemicalSubstance, Decimal, Error, PracticeAddress, Row};
use csv::StringRecord;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Find a unique column matching any of `names` (ASCII case-insensitive).
fn find_col(header: &StringRecord, line: u64, names: &[&str]) -> Result<Option<usize>, Error> {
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
}

fn need_col(header: &StringRecord, line: u64, names: &[&'static str]) -> Result<usize, Error> {
    find_col(header, line, names)?.ok_or(Error::MissingColumn(names[0]))
}

/// Column positions for `GPDataYYYYMM.csv`, found from the header row.
#[derive(Debug, Clone)]
struct Columns {
    health_board: usize,
    locality: Option<usize>,
    practice_code: usize,
    bnf_code: usize,
    bnf_name: Option<usize>,
    items: usize,
    nic: usize,
    actual_cost: usize,
    quantity: usize,
    ddd: Option<usize>,
    adq: Option<usize>,
    period: usize,
}

impl Columns {
    fn from_header(header: &StringRecord, line: u64) -> Result<Self, Error> {
        Ok(Self {
            health_board: need_col(header, line, &["HB", "HealthBoard"])?,
            locality: find_col(header, line, &["Locality"])?,
            practice_code: need_col(header, line, &["PracticeID", "PracticeCode", "Practice"])?,
            bnf_code: need_col(header, line, &["BNFCode", "BNF_CODE"])?,
            bnf_name: find_col(header, line, &["BNFName", "BNFDescription", "BNF_NAME"])?,
            items: need_col(header, line, &["Items"])?,
            nic: need_col(header, line, &["NIC"])?,
            actual_cost: need_col(header, line, &["ActCost", "ActualCost", "ACTUAL_COST"])?,
            quantity: need_col(header, line, &["Quantity"])?,
            ddd: find_col(header, line, &["DDD"])?,
            adq: find_col(header, line, &["ADQ"])?,
            period: need_col(header, line, &["Period", "YearMonth", "YEAR_MONTH"])?,
        })
    }
}

/// A streaming reader for NWSSP Welsh GP prescribing (`GPDataYYYYMM.csv`):
/// an iterator of [`Row`]s that holds one row at a time.
///
/// The first row must be the header; columns are found by name.
pub struct Reader<R> {
    csv: csv::Reader<nhs_core::CsvInput<R>>,
    columns: Columns,
    width: usize,
    record: StringRecord,
}

impl Reader<File> {
    /// Open an NWSSP GP prescribing CSV file.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::new(File::open(path)?)
    }
}

impl<R: Read> Reader<R> {
    /// Read the header row from `reader`. `reader` need not be buffered.
    pub fn new(reader: R) -> Result<Self, Error> {
        let mut csv = csv::ReaderBuilder::new()
            .has_headers(true)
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
        let opt_dec = |i: Option<usize>, column: &'static str| match i.map(get) {
            None | Some("") => Ok(None),
            Some(v) => parse_decimal(v).map(Some).ok_or_else(|| invalid(column, v)),
        };
        let period_s = get(c.period);
        let items_s = get(c.items);
        Ok(Some(Row {
            health_board: need(c.health_board, "HB")?,
            locality: opt(c.locality).to_owned(),
            practice_code: need(c.practice_code, "PracticeID")?,
            bnf_code: need(c.bnf_code, "BNFCode")?,
            bnf_name: opt(c.bnf_name).to_owned(),
            items: parse_count(items_s).ok_or_else(|| invalid("Items", items_s))?,
            nic: dec(c.nic, "NIC")?,
            actual_cost: dec(c.actual_cost, "ActCost")?,
            quantity: dec(c.quantity, "Quantity")?,
            ddd: opt_dec(c.ddd, "DDD")?,
            adq: opt_dec(c.adq, "ADQ")?,
            period: period_s.parse().map_err(|_| invalid("Period", period_s))?,
        }))
    }
}

impl<R: Read> Iterator for Reader<R> {
    type Item = Result<Row, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        self.read_row().transpose()
    }
}

/// Read the companion NWSSP chemical substance lookup file (`ChemSubstance.csv`).
pub fn read_chemical_substances<R: Read>(reader: R) -> Result<Vec<ChemicalSubstance>, Error> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(nhs_core::CsvInput::new(reader));
    let header = csv.headers()?.clone();
    let width = header.len();
    let end = csv.position();
    let header_line = csv
        .get_ref()
        .start_line_fields(end.byte(), end.line(), header.iter());
    let code_col = need_col(
        &header,
        header_line,
        &["BNFChemical", "ChemSub", "BNFCode", "Code"],
    )?;
    let name_col = need_col(
        &header,
        header_line,
        &["Chemical", "ChemName", "Name", "ChemicalName"],
    )?;

    let mut out = Vec::new();
    let mut record = StringRecord::new();
    while csv.read_record(&mut record)? {
        if record.iter().all(|f| f.trim().is_empty()) {
            continue;
        }
        let end = csv.position();
        let line = csv
            .get_ref()
            .start_line_fields(end.byte(), end.line(), record.iter());
        if record.len() != width {
            return Err(Error::ColumnCount {
                line,
                expected: width,
                found: record.len(),
            });
        }
        let code = record[code_col].trim();
        if code.is_empty() {
            return Err(Error::InvalidValue {
                line,
                column: "BNFChemical",
                value: String::new(),
            });
        }
        let name = record[name_col].trim();
        if name.is_empty() {
            return Err(Error::InvalidValue {
                line,
                column: "Chemical",
                value: String::new(),
            });
        }
        out.push(ChemicalSubstance {
            code: code.to_owned(),
            name: name.to_owned(),
        });
    }
    Ok(out)
}

/// Read the companion NWSSP practice address lookup file (`Address.csv`).
///
/// Published files have no practice name column, so
/// [`PracticeAddress::practice_name`] is empty and the name, when NWSSP has one,
/// is in [`PracticeAddress::street`].
pub fn read_practice_addresses<R: Read>(reader: R) -> Result<Vec<PracticeAddress>, Error> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(nhs_core::CsvInput::new(reader));
    let header = csv.headers()?.clone();
    let width = header.len();
    let end = csv.position();
    let header_line = csv
        .get_ref()
        .start_line_fields(end.byte(), end.line(), header.iter());

    let period_col = find_col(&header, header_line, &["Period", "YearMonth"])?;
    let practice_col = need_col(&header, header_line, &["PracticeID", "PracticeCode"])?;
    let name_col = find_col(
        &header,
        header_line,
        &["SurgeryName", "PracticeName", "Name"],
    )?;
    let locality_col = find_col(&header, header_line, &["Locality"])?;
    let street_col = find_col(&header, header_line, &["Street", "Address1"])?;
    let area_col = find_col(&header, header_line, &["Area", "Address2"])?;
    let posttown_col = find_col(&header, header_line, &["Posttown", "Town", "Address3"])?;
    let county_col = find_col(&header, header_line, &["County", "Address4"])?;
    let postcode_col = find_col(&header, header_line, &["Postcode"])?;
    let hb_col = find_col(&header, header_line, &["HB", "HealthBoard"])?;
    // Published files give the practice name, if at all, as the first address line.
    if name_col.is_none() && street_col.is_none() {
        return Err(Error::MissingColumn("Street"));
    }

    let mut out = Vec::new();
    let mut record = StringRecord::new();
    while csv.read_record(&mut record)? {
        if record.iter().all(|f| f.trim().is_empty()) {
            continue;
        }
        let end = csv.position();
        let line = csv
            .get_ref()
            .start_line_fields(end.byte(), end.line(), record.iter());
        if record.len() != width {
            return Err(Error::ColumnCount {
                line,
                expected: width,
                found: record.len(),
            });
        }
        let get = |i: usize| record[i].trim();
        let opt = |i: Option<usize>| i.map(get).unwrap_or("");
        let practice_code = get(practice_col);
        let period = match period_col.map(get) {
            None | Some("") => None,
            Some(v) => Some(v.parse().map_err(|_| Error::InvalidValue {
                line,
                column: "Period",
                value: v.to_owned(),
            })?),
        };
        out.push(PracticeAddress {
            period,
            practice_code: practice_code.to_owned(),
            practice_name: opt(name_col).to_owned(),
            locality: opt(locality_col).to_owned(),
            street: opt(street_col).to_owned(),
            area: opt(area_col).to_owned(),
            posttown: opt(posttown_col).to_owned(),
            county: opt(county_col).to_owned(),
            postcode: opt(postcode_col).to_owned(),
            health_board: opt(hb_col).to_owned(),
        });
    }
    Ok(out)
}

// Decimal's FromStr rounds excess precision. Report it as a bad field instead.
fn parse_decimal(value: &str) -> Option<Decimal> {
    if value.contains('_') {
        return None;
    }
    Decimal::from_str_exact(value).ok().or_else(|| {
        let (base, exponent) = value.split_once(['e', 'E'])?;
        let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Decimal::from_str_exact(base).ok()?;
        Decimal::from_scientific(value).ok()
    })
}

/// A whole number, allowing a trailing `.` or `.0`.
fn parse_count(s: &str) -> Option<u64> {
    let whole = match s.split_once('.') {
        Some((w, frac)) if frac.bytes().all(|b| b == b'0') => w,
        Some(_) => return None,
        None => s,
    };
    whole.parse().ok()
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
