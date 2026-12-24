//! `nhs fake`.

use clap::ValueEnum;
use nhs_fake::{DmdFile, Fake, OrganisationKind};
use std::fs::{self, File};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Args {
    /// What to generate
    #[arg(value_enum, default_value_t = Kind::Epraccur)]
    kind: Kind,
    /// Number of rows (medicines for dmd, NHS numbers for nhs-number, GP
    /// practices for epcncorepartnerdetails)
    #[arg(short = 'n', long, default_value_t = 10)]
    count: usize,
    /// Repeat an earlier run exactly, given its seed and the same options
    /// [default: random, and printed to standard error]
    #[arg(long)]
    seed: Option<u64>,
    /// Reporting month for prescribing rows
    #[arg(long, value_name = "YYYY-MM", default_value = "2026-09", value_parser = month)]
    month: (u16, u8),
    /// GP practices that prescribing rows are spread over
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..))]
    practices: u32,
    /// Output file, or a directory for `dmd` and `all` [default: standard output]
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
    /// Primary care networks (ODS CSV)
    Epcn,
    /// The network that each GP practice belongs to (ODS CSV)
    Epcncorepartnerdetails,
    /// English Prescribing Dataset rows (CSV)
    Epd,
    /// A dm+d release, as XML files in the --output directory
    Dmd,
    /// NHS numbers, one per line
    NhsNumber,
    /// Every kind above, as files in the --output directory (dm+d in `dmd`)
    All,
}

const FILES: [(Kind, &str); 9] = [
    (Kind::Epraccur, "epraccur.csv"),
    (Kind::Etr, "etr.csv"),
    (Kind::Wlhb, "wlhb.csv"),
    (Kind::Eccg, "eccg.csv"),
    (Kind::Eauth, "eauth.csv"),
    (Kind::Epcn, "epcn.csv"),
    (Kind::Epcncorepartnerdetails, "epcncorepartnerdetails.csv"),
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
    let (most, what) = match args.kind {
        Kind::NhsNumber | Kind::All => (Fake::NHS_NUMBER_COUNT, "NHS numbers"),
        Kind::Dmd => (Fake::MAX_MEDICINES, "medicines"),
        _ => (usize::MAX, "rows"),
    };
    if args.count > most {
        return Err(invalid(format!("there are only {most} fake {what}")));
    }
    if matches!(args.kind, Kind::Dmd | Kind::All) {
        return directory(&args);
    }
    match &args.output {
        Some(path) => {
            let out = create(path, args.force)?;
            generate(&args, &seeded(args.seed), args.kind, out)
        }
        None => {
            let out = BufWriter::new(io::stdout().lock());
            generate(&args, &seeded(args.seed), args.kind, out)
        }
    }
}

/// The generator for this seed, or for a random one, which is then reported so
/// that the run can be repeated. Call this once nothing can refuse the run.
fn seeded(seed: Option<u64>) -> Fake {
    Fake::new(seed.unwrap_or_else(|| {
        // The standard library seeds this from the operating system. 32 bits
        // are plenty for test data, and are easier to type again.
        let seed = RandomState::new().hash_one(()) >> 32;
        // Before the data, so that it is known even if the run is cut short.
        // Failing to say it is no reason to fail the run.
        let _ = writeln!(io::stderr(), "random seed; to repeat it: --seed {seed}");
        seed
    }))
}

/// Write the kinds that need more than one file.
fn directory(args: &Args) -> io::Result<()> {
    let all = args.kind == Kind::All;
    let dir = args.output.as_deref().ok_or_else(|| {
        let kind = if all { "all" } else { "dmd" };
        invalid(format!("`fake {kind}` needs --output DIR"))
    })?;
    let dmd_dir = if all { dir.join("dmd") } else { dir.to_owned() };
    let files = if all { &FILES[..] } else { &[] };
    let files: Vec<_> = files.iter().map(|(k, name)| (*k, dir.join(name))).collect();
    let dmd: Vec<_> = DmdFile::ALL
        .iter()
        .map(|file| (*file, dmd_dir.join(file.file_name())))
        .collect();

    fs::create_dir_all(&dmd_dir)?;
    // Check every file first, so a refusal writes nothing.
    let mut paths = files.iter().map(|f| &f.1).chain(dmd.iter().map(|f| &f.1));
    if !args.force
        && let Some(path) = paths.find(|path| path.exists())
    {
        return Err(exists(path));
    }
    let fake = seeded(args.seed);
    for (kind, path) in files {
        generate(args, &fake, kind, create(&path, args.force)?)?;
        eprintln!("wrote {}", path.display());
    }
    for (file, path) in dmd {
        let out = create(&path, args.force)?;
        fake.write_dmd(file, args.count, out)?;
        eprintln!("wrote {}", path.display());
    }
    Ok(())
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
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

fn generate<W: Write>(args: &Args, fake: &Fake, kind: Kind, mut out: W) -> io::Result<()> {
    let kind = match kind {
        Kind::Epraccur => OrganisationKind::GpPractice,
        Kind::Etr => OrganisationKind::NhsTrust,
        Kind::Wlhb => OrganisationKind::LocalHealthBoard,
        Kind::Eccg => OrganisationKind::SubIcbLocation,
        Kind::Eauth => OrganisationKind::NhsEnglandRegion,
        Kind::Epcn => OrganisationKind::PrimaryCareNetwork,
        Kind::Epcncorepartnerdetails => return fake.write_network_memberships(args.count, out),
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
        Kind::Dmd | Kind::All => unreachable!("`directory` writes these"),
    };
    fake.write_ods(kind, args.count, out)
}
