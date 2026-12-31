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
    #[arg(value_enum, default_value_t = Kind::NhsEnglandGpPractices)]
    kind: Kind,
    /// Number of rows (medicines for nhs-uk-dictionary-of-medicines-and-devices,
    /// NHS numbers for nhs-numbers, GP practices for
    /// nhs-england-primary-care-network-memberships). Fixed code lists are
    /// always written whole [default: 10]
    #[arg(short = 'n', long = "count", value_name = "COUNT")]
    requested_count: Option<usize>,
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
    /// Output file, or a directory for `nhs-uk-dictionary-of-medicines-and-devices`
    /// and `all` [default: standard output]
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Overwrite existing files
    #[arg(long)]
    force: bool,
}

pub const ODS_HELP: &str = "\
About ODS (Organisation Data Service):
  What it is:
    The Organisation Data Service (ODS) is the official directory of UK health
    and social care organisations (NHS England, with NHS Wales, NHS Scotland,
    and Health and Social Care in Northern Ireland records). It assigns each
    organisation a unique ODS code (such as A81001 for a GP practice, RJ1 for
    an NHS trust, or 7A1 for a Welsh local health board) alongside its name,
    address, kind, status, and open/close dates.

  Where it comes from:
    Real ODS exports are published by NHS England Digital under the Open
    Government Licence v3.0 via ODS Data Search and Export
    (https://www.odsdatasearchandexport.nhs.uk/), as well as the ORD XML and
    FHIR R4 APIs. This command contains no real NHS or ODS data.

  Why it matters:
    Other NHS datasets (such as the English Prescribing Dataset) identify
    organisations only by their ODS code. Without ODS, you cannot turn a code
    into an organisation's name, type, commissioning relationship, or whether
    it was open on a given date.

  How we use it:
    `nhs fake` generates synthetic, deterministic CSV files matching the
    published ODS export layouts (epraccur.csv, edispensary.csv, etr.csv,
    ets.csv, wlhb.csv, wlhbsite.csv, eccg.csv, eauth.csv, epcn.csv, and
    epcncorepartnerdetails.csv) using invented Z-prefixed codes. With the same
    --seed, fake prescribing rows join cleanly to fake GP practices, networks,
    health boards, and trusts so you can test `nhs ods` and `nhs-ods` offline
    without real NHS data.";

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Kind {
    /// NHS England GP practices (epraccur.csv layout)
    NhsEnglandGpPractices,
    /// NHS England and Wales dispensaries and community pharmacies (edispensary.csv layout)
    NhsEnglandAndWalesDispensaries,
    /// NHS England trusts (etr.csv layout)
    NhsEnglandTrusts,
    /// NHS Wales local health boards (wlhb.csv layout)
    NhsWalesLocalHealthBoards,
    /// NHS England trust sites with operating trust codes (ets.csv layout)
    NhsEnglandTrustSites,
    /// NHS Wales local health board sites (wlhbsite.csv layout)
    NhsWalesLocalHealthBoardSites,
    /// NHS England Sub-ICB locations (eccg.csv layout)
    NhsEnglandSubIcbLocations,
    /// NHS England regions (eauth.csv layout)
    NhsEnglandRegions,
    /// NHS England primary care networks (epcn.csv layout)
    NhsEnglandPrimaryCareNetworks,
    /// NHS England primary care network memberships (epcncorepartnerdetails.csv layout)
    NhsEnglandPrimaryCareNetworkMemberships,
    /// NHS England prescribing dataset rows (epd.csv layout)
    NhsEnglandPrescribingDataset,
    /// NHS Wales NWSSP GP prescribing dataset rows (GPData CSV layout)
    NhsWalesPrescribingDataset,
    /// NHS Wales NWSSP prescribing chemical substance lookup (ChemSubstance CSV layout)
    NhsWalesPrescribingChemicalSubstances,
    /// NHS Wales NWSSP prescribing practice address lookup (Address CSV layout)
    NhsWalesPrescribingAddresses,
    /// NHS Wales Data Dictionary organisation reference code list (CSV)
    NhsWalesDataDictionaryOrganisations,
    /// NHS Wales Data Dictionary Main Specialty and Treatment Function reference codes (CSV)
    NhsWalesDataDictionarySpecialties,
    /// NHS Wales Data Dictionary Administrative Category reference code list (CSV)
    NhsWalesDataDictionaryAdministrativeCategories,
    /// NHS Wales Data Dictionary Ethnic Group reference code list (CSV)
    NhsWalesDataDictionaryEthnicGroups,
    /// NHS Wales Data Dictionary Primary Care Cluster and health geography code list (CSV)
    NhsWalesDataDictionaryHealthGeographies,
    /// UK Dictionary of Medicines and Devices (dm+d) XML release in --output DIR
    NhsUkDictionaryOfMedicinesAndDevices,
    /// NHS numbers, one per line
    NhsNumbers,
    /// Every kind above in --output DIR. Include at least six dm+d medicines
    /// and enough organisation records for --practices
    All,
}

const FILES: [(Kind, &str); 20] = [
    (Kind::NhsEnglandGpPractices, "epraccur.csv"),
    (Kind::NhsEnglandAndWalesDispensaries, "edispensary.csv"),
    (Kind::NhsEnglandTrusts, "etr.csv"),
    (Kind::NhsWalesLocalHealthBoards, "wlhb.csv"),
    (Kind::NhsEnglandTrustSites, "ets.csv"),
    (Kind::NhsWalesLocalHealthBoardSites, "wlhbsite.csv"),
    (Kind::NhsEnglandSubIcbLocations, "eccg.csv"),
    (Kind::NhsEnglandRegions, "eauth.csv"),
    (Kind::NhsEnglandPrimaryCareNetworks, "epcn.csv"),
    (
        Kind::NhsEnglandPrimaryCareNetworkMemberships,
        "epcncorepartnerdetails.csv",
    ),
    (Kind::NhsEnglandPrescribingDataset, "epd.csv"),
    (Kind::NhsWalesPrescribingDataset, "wpd.csv"),
    (
        Kind::NhsWalesPrescribingChemicalSubstances,
        "wpd-chem-substance.csv",
    ),
    (Kind::NhsWalesPrescribingAddresses, "wpd-address.csv"),
    (
        Kind::NhsWalesDataDictionaryOrganisations,
        "wales-dd-organisations.csv",
    ),
    (
        Kind::NhsWalesDataDictionarySpecialties,
        "wales-dd-specialties.csv",
    ),
    (
        Kind::NhsWalesDataDictionaryAdministrativeCategories,
        "wales-dd-administrative-categories.csv",
    ),
    (
        Kind::NhsWalesDataDictionaryEthnicGroups,
        "wales-dd-ethnic-groups.csv",
    ),
    (
        Kind::NhsWalesDataDictionaryHealthGeographies,
        "wales-dd-health-geographies.csv",
    ),
    (Kind::NhsNumbers, "nhs-numbers.txt"),
];

fn month(s: &str) -> Result<(u16, u8), String> {
    let digits = |s: &str, len| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    s.split_once('-')
        .filter(|(y, m)| digits(y, 4) && digits(m, 2))
        .and_then(|(y, m)| Some((y.parse().ok()?, m.parse().ok()?)))
        .filter(|(_, m)| (1..=12).contains(m))
        .ok_or_else(|| "expected a month such as 2026-09".to_owned())
}

impl Args {
    fn count(&self) -> usize {
        self.requested_count.unwrap_or(10)
    }
}

pub fn run(args: Args) -> io::Result<()> {
    if args.requested_count.is_some()
        && matches!(
            args.kind,
            Kind::NhsWalesPrescribingChemicalSubstances
                | Kind::NhsWalesDataDictionaryAdministrativeCategories
                | Kind::NhsWalesDataDictionaryEthnicGroups
        )
    {
        let _ = writeln!(
            io::stderr(),
            "--count does not apply to this fixed list; writing all of it"
        );
    }
    // Check first, so that a refusal writes nothing.
    let (most, what) = match args.kind {
        Kind::NhsNumbers | Kind::All => (Fake::NHS_NUMBER_COUNT, "NHS numbers"),
        Kind::NhsUkDictionaryOfMedicinesAndDevices => (Fake::MAX_MEDICINES, "medicines"),
        Kind::NhsEnglandPrescribingDataset | Kind::NhsWalesPrescribingDataset => {
            (usize::MAX, "rows")
        }
        _ => (Fake::MAX_ORGANISATIONS, "organisations"),
    };
    if matches!(args.kind, Kind::NhsUkDictionaryOfMedicinesAndDevices) && args.count() == 0 {
        return Err(invalid(
            "a dm+d release requires at least one medicine".to_owned(),
        ));
    }
    if args.count() > most {
        return Err(invalid(format!("there are only {most} fake {what}")));
    }
    if matches!(
        args.kind,
        Kind::NhsUkDictionaryOfMedicinesAndDevices | Kind::All
    ) {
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
    if matches!(
        args.kind,
        Kind::NhsEnglandPrescribingDataset | Kind::NhsWalesPrescribingDataset | Kind::All
    ) {
        fake.validate_epd(
            args.month.0,
            args.month.1,
            args.practices as usize,
            args.count(),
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
        let kind = if all {
            "all"
        } else {
            "nhs-uk-dictionary-of-medicines-and-devices"
        };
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
        args.count().max(Fake::EPD_MEDICINES)
    } else {
        args.count()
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
        let mut builder = tempfile::Builder::new();
        // A temporary file is private unless asked otherwise, and this one
        // becomes the output, so ask for the mode of a new file (less umask).
        #[cfg(unix)]
        builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o666));
        let temp = builder
            .tempfile_in(path.parent().unwrap_or(Path::new(".")))
            .map_err(error)?;
        save(temp.as_file()).map_err(error)?;
        // A file being replaced keeps its permissions.
        if let Ok(old) = path.symlink_metadata()
            && old.is_file()
        {
            temp.as_file()
                .set_permissions(old.permissions())
                .map_err(error)?;
        }
        temp.persist(path).map_err(|e| error(e.error))?;
        Ok(())
    } else {
        // A second writer might have created it after the initial check.
        save(&File::create_new(path).map_err(error)?).map_err(error)
    }
}

fn generate<W: Write>(args: &Args, fake: &Fake, kind: Kind, mut out: W) -> io::Result<()> {
    // Keep practices, memberships, networks, Welsh boards and their commissioners
    // in step. Three in five reference organisations are boards, and there is one
    // board in use for every five practices.
    let count = if args.kind == Kind::All
        && matches!(
            kind,
            Kind::NhsEnglandGpPractices
                | Kind::NhsEnglandPrimaryCareNetworkMemberships
                | Kind::NhsEnglandPrimaryCareNetworks
                | Kind::NhsEnglandSubIcbLocations
                | Kind::NhsWalesLocalHealthBoards
                | Kind::NhsWalesPrescribingAddresses
                | Kind::NhsWalesDataDictionaryOrganisations
        ) {
        args.count().max(args.practices as usize)
    } else {
        args.count()
    };
    let kind = match kind {
        Kind::NhsEnglandGpPractices => OrganisationKind::GpPractice,
        Kind::NhsEnglandAndWalesDispensaries => OrganisationKind::Dispensary,
        Kind::NhsEnglandTrusts => OrganisationKind::NhsTrust,
        Kind::NhsWalesLocalHealthBoards => OrganisationKind::LocalHealthBoard,
        Kind::NhsEnglandTrustSites => OrganisationKind::NhsTrustSite,
        Kind::NhsWalesLocalHealthBoardSites => OrganisationKind::LocalHealthBoardSite,
        Kind::NhsEnglandSubIcbLocations => OrganisationKind::SubIcbLocation,
        Kind::NhsEnglandRegions => OrganisationKind::NhsEnglandRegion,
        Kind::NhsEnglandPrimaryCareNetworks => OrganisationKind::PrimaryCareNetwork,
        Kind::NhsEnglandPrimaryCareNetworkMemberships => {
            return fake.write_network_memberships(count, out);
        }
        Kind::NhsEnglandPrescribingDataset => {
            let (year, month) = args.month;
            return fake.write_epd(year, month, args.practices as usize, args.count(), out);
        }
        Kind::NhsWalesPrescribingDataset => {
            let (year, month) = args.month;
            return fake.write_wpd(year, month, args.practices as usize, args.count(), out);
        }
        Kind::NhsWalesPrescribingChemicalSubstances => {
            return fake.write_wpd_chemical_substances(out);
        }
        Kind::NhsWalesPrescribingAddresses => {
            let (year, month) = args.month;
            return fake.write_wpd_addresses(year, month, count, out);
        }
        Kind::NhsWalesDataDictionaryOrganisations => {
            return fake.write_wales_dd_organisations(count, out);
        }
        Kind::NhsWalesDataDictionarySpecialties => {
            return fake.write_wales_dd_specialties(count, out);
        }
        Kind::NhsWalesDataDictionaryAdministrativeCategories => {
            return fake.write_wales_dd_administrative_categories(out);
        }
        Kind::NhsWalesDataDictionaryEthnicGroups => {
            return fake.write_wales_dd_ethnic_groups(out);
        }
        Kind::NhsWalesDataDictionaryHealthGeographies => {
            return fake.write_wales_dd_health_geographies(count, out);
        }
        Kind::NhsNumbers => {
            for number in fake.nhs_numbers().take(args.count()) {
                writeln!(out, "{number}")?;
            }
            return out.flush();
        }
        Kind::NhsUkDictionaryOfMedicinesAndDevices | Kind::All => {
            unreachable!("`directory` writes these")
        }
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
