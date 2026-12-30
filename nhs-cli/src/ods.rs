//! `nhs ods`.

use nhs_ods::{Date, Directory, Lookup, OrganisationKind, read_standard};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// ODS codes, such as A81001
    #[arg(required = true, value_name = "CODE")]
    codes: Vec<String>,
    /// Directory that holds the ODS CSV exports
    #[arg(short, long, value_name = "DIR", default_value = ".")]
    dir: PathBuf,
    /// Say whether each organisation was open on this date [default: today, UTC]
    #[arg(long, value_name = "YYYY-MM-DD")]
    on: Option<Date>,
}

const FILES: [(OrganisationKind, &str); 9] = [
    (OrganisationKind::GpPractice, "epraccur.csv"),
    (OrganisationKind::Dispensary, "edispensary.csv"),
    (OrganisationKind::NhsTrust, "etr.csv"),
    (OrganisationKind::LocalHealthBoard, "wlhb.csv"),
    (OrganisationKind::NhsTrustSite, "ets.csv"),
    (OrganisationKind::LocalHealthBoardSite, "wlhbsite.csv"),
    (OrganisationKind::SubIcbLocation, "eccg.csv"),
    (OrganisationKind::NhsEnglandRegion, "eauth.csv"),
    (OrganisationKind::PrimaryCareNetwork, "epcn.csv"),
];

/// Print a line for each code. Fails if any code is unknown, after printing them all.
pub fn run(args: Args) -> io::Result<ExitCode> {
    let ods = load(&args.dir)?;
    let date = args.on.unwrap_or_else(today);
    let mut out = io::stdout().lock();
    let mut code = ExitCode::SUCCESS;
    for asked in &args.codes {
        let found = ods.lookup_on(asked, date);
        let state = match found {
            Lookup::Open(_) => "open",
            Lookup::Closed(_) => "closed",
            Lookup::Unknown => "unknown",
        };
        if let Some(o) = found.organisation() {
            let day = |d: Option<Date>| d.map_or_else(String::new, |d| d.to_string());
            writeln!(
                out,
                "{}\t{state}\t{}\t{}\t{}\t{}",
                o.code,
                day(o.open_date),
                day(o.close_date),
                o.kind,
                plain(&o.name)
            )?;
        } else {
            writeln!(out, "{}\t{state}\t\t\t\t", plain(asked))?;
            code = ExitCode::FAILURE;
        }
    }
    Ok(code)
}

/// Read every export that is in `dir`.
fn load(dir: &Path) -> io::Result<Directory> {
    let mut ods = Directory::new();
    let mut files = 0;
    for (kind, name) in FILES {
        let path = dir.join(name);
        let invalid = |e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {e}", path.display()),
            )
        };
        match File::open(&path) {
            Ok(file) => ods.extend(read_standard(file, kind).map_err(invalid)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
        }
        files += 1;
    }
    if files == 0 {
        let names = FILES.map(|(_, name)| name).join(", ");
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "no ODS exports in {}; expected any of {names}",
                dir.display()
            ),
        ));
    }
    Ok(ods)
}

fn today() -> Date {
    jiff::tz::TimeZone::UTC
        .to_datetime(jiff::Timestamp::now())
        .date()
}

/// Text that cannot break the line, or the terminal.
fn plain(s: &str) -> String {
    s.replace(char::is_control, " ")
}
