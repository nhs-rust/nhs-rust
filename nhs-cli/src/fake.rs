//! `nhs fake`.

use clap::ValueEnum;
use nhs_fake::{Fake, OrganisationKind};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Args {
    /// What to generate
    #[arg(value_enum, default_value_t = Kind::Epraccur)]
    kind: Kind,
    /// Number of rows (NHS numbers for nhs-number)
    #[arg(short = 'n', long, default_value_t = 10)]
    count: usize,
    /// The same seed always gives the same data
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Reporting month for prescribing rows
    #[arg(long, value_name = "YYYY-MM", default_value = "2026-09", value_parser = month)]
    month: (u16, u8),
    /// GP practices that prescribing rows are spread over
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..))]
    practices: u32,
    /// Output file, or a directory for `all` [default: standard output]
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Overwrite existing files
    #[arg(long)]
    force: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Kind {
    /// GP practices (ODS CSV)
    Epraccur,
    /// NHS trusts (ODS CSV)
    Etr,
    /// Welsh local health boards (ODS CSV)
    Wlhb,
    /// Sub-ICB locations (ODS CSV)
    Eccg,
    /// NHS England regions (ODS CSV)
    Eauth,
    /// English Prescribing Dataset rows (CSV)
    Epd,
    /// NHS numbers, one per line
    NhsNumber,
    /// Every kind above, as files in the --output directory
    All,
}

const FILES: [(Kind, &str); 7] = [
    (Kind::Epraccur, "epraccur.csv"),
    (Kind::Etr, "etr.csv"),
    (Kind::Wlhb, "wlhb.csv"),
    (Kind::Eccg, "eccg.csv"),
    (Kind::Eauth, "eauth.csv"),
    (Kind::Epd, "epd.csv"),
    (Kind::NhsNumber, "nhs-numbers.txt"),
];

fn month(s: &str) -> Result<(u16, u8), String> {
    let digits = |s: &str, len| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    s.split_once('-')
        .filter(|(y, m)| digits(y, 4) && digits(m, 2))
        .and_then(|(y, m)| Some((y.parse().ok()?, m.parse().ok()?)))
        .filter(|(_, m)| (1..=12).contains(m))
        .ok_or_else(|| "expected a month such as 2026-09".to_owned())
}

pub fn run(args: Args) -> io::Result<()> {
    // Check first, so that a refusal writes nothing.
    if matches!(args.kind, Kind::NhsNumber | Kind::All) && args.count > Fake::NHS_NUMBER_COUNT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("there are only {} fake NHS numbers", Fake::NHS_NUMBER_COUNT),
        ));
    }
    if args.kind == Kind::All {
        return all(&args);
    }
    match &args.output {
        Some(path) => generate(&args, args.kind, create(path, args.force)?),
        None => generate(&args, args.kind, BufWriter::new(io::stdout().lock())),
    }
}

fn all(args: &Args) -> io::Result<()> {
    let dir = args.output.as_deref().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "`fake all` needs --output DIR")
    })?;
    fs::create_dir_all(dir)?;
    // Check every file first, so a refusal writes nothing.
    if !args.force
        && let Some((_, name)) = FILES.iter().find(|(_, name)| dir.join(name).exists())
    {
        return Err(exists(&dir.join(name)));
    }
    for (kind, name) in FILES {
        let path = dir.join(name);
        generate(args, kind, create(&path, args.force)?)?;
        eprintln!("wrote {}", path.display());
    }
    Ok(())
}

fn exists(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("{} exists; use --force to overwrite", path.display()),
    )
}

fn create(path: &Path, force: bool) -> io::Result<BufWriter<File>> {
    let mut options = File::options();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    match options.open(path) {
        Ok(file) => Ok(BufWriter::new(file)),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(exists(path)),
        Err(e) => Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
    }
}

fn generate<W: Write>(args: &Args, kind: Kind, mut out: W) -> io::Result<()> {
    let fake = Fake::new(args.seed);
    let kind = match kind {
        Kind::Epraccur => OrganisationKind::GpPractice,
        Kind::Etr => OrganisationKind::NhsTrust,
        Kind::Wlhb => OrganisationKind::LocalHealthBoard,
        Kind::Eccg => OrganisationKind::SubIcbLocation,
        Kind::Eauth => OrganisationKind::NhsEnglandRegion,
        Kind::Epd => {
            let (year, month) = args.month;
            return fake.write_epd(year, month, args.practices as usize, args.count, out);
        }
        Kind::NhsNumber => {
            for number in fake.nhs_numbers().take(args.count) {
                writeln!(out, "{number}")?;
            }
            return out.flush();
        }
        Kind::All => unreachable!("`all` is split into the other kinds"),
    };
    fake.write_ods(kind, args.count, out)
}
