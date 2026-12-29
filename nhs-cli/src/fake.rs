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
    /// NHS trust sites with operating trust codes (ODS CSV)
    Ets,
    /// Welsh local health board sites (ODS CSV)
    Wlhbsite,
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
    /// Every kind above in --output DIR. Include at least six dm+d medicines
    /// and enough ODS records for --practices
    All,
}

const FILES: [(Kind, &str); 11] = [
    (Kind::Epraccur, "epraccur.csv"),
    (Kind::Etr, "etr.csv"),
    (Kind::Wlhb, "wlhb.csv"),
    (Kind::Ets, "ets.csv"),
    (Kind::Wlhbsite, "wlhbsite.csv"),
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
        Kind::Epd => (usize::MAX, "rows"),
        _ => (Fake::MAX_ORGANISATIONS, "organisations"),
    };
    if matches!(args.kind, Kind::Dmd) && args.count == 0 {
        return Err(invalid(
            "a dm+d release requires at least one medicine".to_owned(),
        ));
    }
    if args.count > most {
        return Err(invalid(format!("there are only {most} fake {what}")));
    }
    if matches!(args.kind, Kind::Dmd | Kind::All) {
        return directory(&args);
    }
    if let Some(path) = &args.output {
        check_output(path, args.force)?;
    }
    let fake = generator(&args)?;
    match &args.output {
        Some(path) => write_file(path, args.force, |out| {
            generate(&args, &fake, args.kind, out)
        }),
        None => generate(&args, &fake, args.kind, BufWriter::new(io::stdout().lock())),
    }
}

fn generator(args: &Args) -> io::Result<Fake> {
    // Use the same seed to validate the reporting month and generate the files.
    let seed = args
        .seed
        .unwrap_or_else(|| RandomState::new().hash_one(()) >> 32);
    let fake = Fake::new(seed);
    if matches!(args.kind, Kind::Epd | Kind::All) {
        fake.validate_epd(
            args.month.0,
            args.month.1,
            args.practices as usize,
            args.count,
        )?;
    }
    if args.seed.is_none() {
        let _ = writeln!(io::stderr(), "random seed; to repeat it: --seed {seed}");
    }
    Ok(fake)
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

    // Check every file first, so a refusal writes nothing.
    for path in files.iter().map(|f| &f.1).chain(dmd.iter().map(|f| &f.1)) {
        check_output(path, args.force)?;
    }
    let fake = generator(args)?;
    fs::create_dir_all(&dmd_dir)
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", dmd_dir.display())))?;
    for (kind, path) in files {
        write_file(&path, args.force, |out| generate(args, &fake, kind, out))?;
        eprintln!("wrote {}", path.display());
    }
    let medicines = if all {
        args.count.max(Fake::EPD_MEDICINES)
    } else {
        args.count
    };
    for (file, path) in dmd {
        write_file(&path, args.force, |out| {
            fake.write_dmd(file, medicines, out)
        })?;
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

fn check_output(path: &Path, force: bool) -> io::Result<()> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
        Ok(_) if !force => Err(exists(path)),
        Ok(meta) if !meta.is_file() => {
            Err(invalid(format!("{} is not a regular file", path.display())))
        }
        Ok(_) => Ok(()),
    }
}

fn write_file(
    path: &Path,
    force: bool,
    write: impl FnOnce(&mut BufWriter<&File>) -> io::Result<()>,
) -> io::Result<()> {
    let error = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", path.display()));
    let save = |file: &File| {
        let mut out = BufWriter::new(file);
        write(&mut out)?;
        out.flush()
    };
    if force {
        // Keep the old file until the replacement has been flushed successfully.
        let temp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
            .map_err(error)?;
        save(temp.as_file()).map_err(error)?;
        temp.persist(path).map_err(|e| error(e.error))?;
        Ok(())
    } else {
        // A second writer might have created it after the initial check.
        save(&File::create_new(path).map_err(error)?).map_err(error)
    }
}

fn generate<W: Write>(args: &Args, fake: &Fake, kind: Kind, mut out: W) -> io::Result<()> {
    // Keep practices, memberships, networks and their commissioners in step.
    let count = if args.kind == Kind::All
        && matches!(
            kind,
            Kind::Epraccur | Kind::Epcncorepartnerdetails | Kind::Epcn | Kind::Eccg
        ) {
        args.count.max(args.practices as usize)
    } else {
        args.count
    };
    let kind = match kind {
        Kind::Epraccur => OrganisationKind::GpPractice,
        Kind::Etr => OrganisationKind::NhsTrust,
        Kind::Wlhb => OrganisationKind::LocalHealthBoard,
        Kind::Ets => OrganisationKind::NhsTrustSite,
        Kind::Wlhbsite => OrganisationKind::LocalHealthBoardSite,
        Kind::Eccg => OrganisationKind::SubIcbLocation,
        Kind::Eauth => OrganisationKind::NhsEnglandRegion,
        Kind::Epcn => OrganisationKind::PrimaryCareNetwork,
        Kind::Epcncorepartnerdetails => return fake.write_network_memberships(count, out),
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
    fake.write_ods(kind, count, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_replacement_preserves_original_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("epd.csv");
        fs::write(&path, "original").unwrap();
        let result = write_file(&path, true, |out| {
            out.write_all(b"incomplete")?;
            Err(io::Error::other("write failed"))
        });
        assert!(result.unwrap_err().to_string().contains("epd.csv"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn failed_rename_cleans_up_the_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("epd.csv");
        let result = write_file(&path, true, |out| {
            out.write_all(b"replacement")?;
            fs::create_dir(&path)
        });
        assert!(result.unwrap_err().to_string().contains("epd.csv"));
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
