use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn nhs(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nhs"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn fake_alone_prints_gp_practices() {
    let out = nhs(&["fake"]);
    assert!(out.status.success(), "{out:?}");
    let rows = nhs_ods::read_gp_practices(out.stdout.as_slice()).unwrap();
    assert_eq!(rows.len(), 10);
}

/// The seed that a run without `--seed` says it used.
fn reported_seed(out: &Output) -> String {
    let message = String::from_utf8_lossy(&out.stderr);
    let (_, rest) = message.split_once("--seed ").expect("no seed reported");
    rest.lines().next().unwrap().to_owned()
}

#[test]
fn each_run_is_random_and_its_seed_repeats_it() {
    for kind in [
        "nhs-england-gp-practices",
        "nhs-england-and-wales-dispensaries",
        "nhs-england-trusts",
        "nhs-wales-local-health-boards",
        "nhs-england-trust-sites",
        "nhs-wales-local-health-board-sites",
        "nhs-england-sub-icb-locations",
        "nhs-england-regions",
        "nhs-england-primary-care-networks",
        "nhs-england-primary-care-network-memberships",
        "nhs-england-prescribing-dataset",
        "nhs-wales-prescribing-dataset",
        "nhs-wales-prescribing-chemical-substances",
        "nhs-wales-prescribing-addresses",
        "nhs-wales-data-dictionary-organisations",
        "nhs-wales-data-dictionary-specialties",
        "nhs-wales-data-dictionary-administrative-categories",
        "nhs-wales-data-dictionary-ethnic-groups",
        "nhs-wales-data-dictionary-health-geographies",
        "nhs-numbers",
    ] {
        let first = nhs(&["fake", kind, "-n", "50"]);
        assert!(first.status.success(), "{first:?}");
        let seed = reported_seed(&first);
        let again = nhs(&["fake", kind, "-n", "50", "--seed", &seed]);
        assert!(again.status.success(), "{again:?}");
        assert!(first.stdout == again.stdout, "{kind} --seed {seed}");
        // Nothing to say when the seed was given, except that a fixed list
        // has no use for the count.
        let said = String::from_utf8_lossy(&again.stderr);
        assert!(
            said.is_empty() || said.starts_with("--count does not apply"),
            "{again:?}"
        );
    }
    // Two of three runs could share a seed by chance once in a billion times.
    let runs = [(); 3].map(|()| nhs(&["fake"]));
    let seeds = runs.each_ref().map(reported_seed);
    assert!(
        seeds[0] != seeds[1] && seeds[1] != seeds[2] && seeds[0] != seeds[2],
        "{seeds:?}"
    );
    assert_ne!(runs[0].stdout, runs[1].stdout);
}

/// Every file under `dir`, by its path from there.
fn files_in(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = PathBuf::from(path.file_name().unwrap());
        if path.is_dir() {
            files.extend(files_in(&path).into_iter().map(|(k, v)| (name.join(k), v)));
        } else {
            files.insert(name, std::fs::read(&path).unwrap());
        }
    }
    files
}

#[test]
fn a_reported_seed_repeats_every_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let first = nhs(&["fake", "all", "-n", "30", "-o", &path("first")]);
    assert!(first.status.success(), "{first:?}");
    let seed = reported_seed(&first);
    let args = ["fake", "all", "-n", "30", "--seed", &seed, "-o"];
    assert!(
        nhs(&[&args[..], &[&path("again")]].concat())
            .status
            .success()
    );
    let files = files_in(&dir.path().join("first"));
    assert!(files.len() > 9, "{:?}", files.keys());
    assert!(
        files == files_in(&dir.path().join("again")),
        "--seed {seed}"
    );

    // A refusal does not report a seed, because no data has it.
    let refused = nhs(&["fake", "all", "-o", &path("first")]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&refused.stderr).contains("--seed"));
}

#[test]
fn all_writes_readable_files_and_will_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let out = nhs(&["fake", "all", "-n", "20", "--output", path]);
    assert!(out.status.success(), "{out:?}");
    let epd = nhs_epd::Reader::from_path(dir.path().join("epd.csv")).unwrap();
    assert_eq!(epd.map(Result::unwrap).count(), 20);
    let wpd = nhs_wpd::Reader::from_path(dir.path().join("wpd.csv")).unwrap();
    assert_eq!(wpd.map(Result::unwrap).count(), 20);
    let wpd_chems = nhs_wpd::read_chemical_substances(
        std::fs::File::open(dir.path().join("wpd-chem-substance.csv")).unwrap(),
    )
    .unwrap();
    assert_eq!(wpd_chems.len(), 6);
    let wpd_addrs = nhs_wpd::read_practice_addresses(
        std::fs::File::open(dir.path().join("wpd-address.csv")).unwrap(),
    )
    .unwrap();
    assert_eq!(wpd_addrs.len(), 20);
    for dd_file in [
        "wales-dd-organisations.csv",
        "wales-dd-specialties.csv",
        "wales-dd-administrative-categories.csv",
        "wales-dd-ethnic-groups.csv",
        "wales-dd-health-geographies.csv",
    ] {
        let content = std::fs::read_to_string(dir.path().join(dd_file)).unwrap();
        // The shortest is the published list of four administrative categories.
        assert!(content.lines().count() >= 5, "{dd_file}");
    }
    let numbers = std::fs::read_to_string(dir.path().join("nhs-numbers.txt")).unwrap();
    assert_eq!(numbers.lines().count(), 20);

    let release = nhs_dmd::Release::from_dir(dir.path().join("dmd")).unwrap();
    assert_eq!(release.vmp.vmps.items.len(), 20);

    let memberships = std::fs::File::open(dir.path().join("epcncorepartnerdetails.csv")).unwrap();
    let memberships = nhs_ods::read_network_memberships(memberships).unwrap();
    assert_eq!(memberships[0].network.as_str(), "ZP0001");

    let again = nhs(&["fake", "all", "--output", path]);
    assert!(!again.status.success());
    assert!(String::from_utf8_lossy(&again.stderr).contains("--force"));
    assert!(
        nhs(&["fake", "all", "--force", "--output", path])
            .status
            .success()
    );
}

#[test]
fn bad_arguments_fail() {
    for args in [
        &[
            "fake",
            "nhs-england-prescribing-dataset",
            "--month",
            "2026-13",
        ][..],
        &[
            "fake",
            "nhs-england-prescribing-dataset",
            "--practices",
            "0",
        ],
        &["fake", "all"],
        &["fake", "nhs-uk-dictionary-of-medicines-and-devices"],
        &["fake", "patients"],
    ] {
        assert!(!nhs(args).status.success(), "{args:?}");
    }
    // Former short names are rejected after renaming to descriptive kebab-case.
    for retired in [
        "epraccur",
        "etr",
        "wlhb",
        "ets",
        "wlhbsite",
        "eccg",
        "eauth",
        "epcn",
        "epcncorepartnerdetails",
        "epd",
        "dmd",
        "nhs-number",
    ] {
        let out = nhs(&["fake", retired]);
        assert_eq!(out.status.code(), Some(2), "{retired}");
    }
}

#[test]
fn a_closed_pipe_is_not_an_error() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nhs"))
        .args([
            "fake",
            "nhs-england-prescribing-dataset",
            "-n",
            "100000",
            "--seed",
            "1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}

#[test]
fn months_are_checked_and_used() {
    let out = nhs(&[
        "fake",
        "nhs-england-prescribing-dataset",
        "-n",
        "3",
        "--month",
        "2024-02",
    ]);
    assert!(out.status.success(), "{out:?}");
    let rows: Vec<_> = nhs_epd::Reader::new(out.stdout.as_slice())
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|r| r.year_month.to_string() == "2024-02"));
    for month in [
        "2026-00",
        "2026-9",
        "26-09",
        "202609",
        "2026-09-01",
        "+026-09",
    ] {
        let out = nhs(&["fake", "nhs-england-prescribing-dataset", "--month", month]);
        assert_eq!(out.status.code(), Some(2), "{month}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("2026-09"),
            "{month}"
        );
    }
}

#[test]
fn too_many_nhs_numbers_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("numbers.txt");
    let all = dir.path().join("all");
    for (kind, output) in [("nhs-numbers", &file), ("all", &all)] {
        let out = nhs(&["fake", kind, "-n", "909092", "-o", output.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("909091"));
        assert!(!output.exists(), "{kind}");
    }
    let out = nhs(&["fake", "nhs-numbers", "-n", "909091"]);
    assert!(out.status.success());
    assert_eq!(out.stdout.iter().filter(|&&b| b == b'\n').count(), 909_091);
}

#[test]
fn a_single_file_is_kept_unless_forced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("etr.csv");
    let path = file.to_str().unwrap();
    std::fs::write(&file, "keep me").unwrap();
    let out = nhs(&["fake", "nhs-england-trusts", "-o", path]);
    assert_eq!(out.status.code(), Some(1));
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        message.contains(path) && message.contains("--force"),
        "{message}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep me");

    assert!(
        nhs(&[
            "fake",
            "nhs-england-trusts",
            "--force",
            "-n",
            "1",
            "-o",
            path
        ])
        .status
        .success()
    );
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.starts_with("\"ZT001\"") && text.lines().count() == 1,
        "{text}"
    );

    // Other errors name the file and do not suggest --force.
    let missing = dir.path().join("no/such/dir.csv");
    let out = nhs(&[
        "fake",
        "nhs-england-trusts",
        "-o",
        missing.to_str().unwrap(),
    ]);
    let message = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        message.contains("dir.csv") && !message.contains("--force"),
        "{message}"
    );
}

#[test]
fn no_arguments_prints_help() {
    let out = nhs(&[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("Usage: nhs"), "{help}");
    assert!(help.contains("fake") && help.contains("ods"), "{help}");
}

#[test]
fn ods_with_no_arguments_prints_help() {
    let out = nhs(&["ods"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("Usage: nhs ods"), "{help}");
    assert!(help.contains("Exits"), "{help}");

    // With an option, a code is still required.
    let out = nhs(&["ods", "--dir", "."]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
}

#[test]
fn fake_help_places_ods_explanation_at_the_end() {
    let out = nhs(&["fake", "--help"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    let (before_about_ods, about_ods) = help
        .split_once("About ODS (Organisation Data Service):")
        .expect("missing About ODS section in `nhs fake --help`");
    assert!(
        !before_about_ods.contains("ODS"),
        "expected no mention of ODS before the About ODS section:\n{before_about_ods}"
    );
    assert!(before_about_ods.contains("Options:"), "{before_about_ods}");
    for expected in [
        "What it is:",
        "Where it comes from:",
        "NHS England Digital",
        "Why it matters:",
        "How we use it:",
    ] {
        assert!(
            about_ods.contains(expected),
            "missing {expected:?} in:\n{about_ods}"
        );
    }
}

const PRACTICES: &str = "\
Y99001,EXAMPLE SURGERY,Y56,QWE,1 HIGH STREET,,TOWN,,,AB1 2CD,19740401,,ACTIVE
Y99002,FORMER SURGERY,Y56,QWE,2 HIGH STREET,,TOWN,,,AB1 2CE,19740401,20200331,INACTIVE
Y99003,\"ODD\tNAME\",Y56,QWE,3 HIGH STREET,,TOWN,,,AB1 2CF,,,ACTIVE
Y99004,CLOSING SURGERY,Y56,QWE,4 HIGH STREET,,TOWN,,,AB1 2CG,19740401,99990101,ACTIVE
";

#[test]
fn ods_looks_codes_up() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("epraccur.csv"), PRACTICES).unwrap();
    let path = dir.path().to_str().unwrap();

    let out = nhs(&["ods", "--dir", path, "y99001", "Y99002", "Y99003", "Y99004"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "Y99001\topen\t1974-04-01\t\tGP practice\tEXAMPLE SURGERY\n\
         Y99002\tclosed\t1974-04-01\t2020-03-31\tGP practice\tFORMER SURGERY\n\
         Y99003\topen\t\t\tGP practice\tODD NAME\n\
         Y99004\topen\t1974-04-01\t9999-01-01\tGP practice\tCLOSING SURGERY\n"
    );

    // The close date is the last open day.
    for (day, state) in [("2020-03-31", "open"), ("2020-04-01", "closed")] {
        let out = nhs(&["ods", "--dir", path, "--on", day, "Y99002"]);
        let line = String::from_utf8(out.stdout).unwrap();
        assert_eq!(line.split('\t').nth(1), Some(state), "{day}");
    }
}

#[test]
fn ods_prints_every_code_then_fails_if_one_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("epraccur.csv"), PRACTICES).unwrap();
    let path = dir.path().to_str().unwrap();
    let out = nhs(&["ods", "--dir", path, "Z\u{1b}Z", "Y99001"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Z Z\tunknown\t\t\t\t");
    assert!(lines[1].starts_with("Y99001\topen\t"), "{text}");
}

#[test]
fn ods_reads_what_fake_writes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    assert!(nhs(&["fake", "all", "-o", path]).status.success());
    let mut codes = Vec::new();
    for name in [
        "epraccur",
        "edispensary",
        "etr",
        "wlhb",
        "ets",
        "wlhbsite",
        "eccg",
        "eauth",
        "epcn",
    ] {
        let text = std::fs::read_to_string(dir.path().join(format!("{name}.csv"))).unwrap();
        let code = text.split(',').next().unwrap().trim_matches('"');
        codes.push(code.to_owned());
    }
    let mut args = vec!["ods", "--dir", path];
    args.extend(codes.iter().map(String::as_str));
    let out = nhs(&args);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let kinds: Vec<_> = text
        .lines()
        .map(|l| l.split('\t').nth(4).unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "GP practice",
            "dispensary",
            "NHS trust",
            "local health board",
            "NHS trust site",
            "local health board site",
            "Sub-ICB location",
            "NHS England region",
            "primary care network"
        ]
    );
}

#[test]
fn standalone_site_exports_match_the_bundle_and_work_without_parents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let bundle = dir.path().join("bundle");
    assert!(
        nhs(&["fake", "all", "--seed", "1", "-o", bundle.to_str().unwrap()])
            .status
            .success()
    );
    for (kind, file, code) in [
        ("nhs-england-trust-sites", "ets.csv", "ZH008"),
        (
            "nhs-wales-local-health-board-sites",
            "wlhbsite.csv",
            "ZB008",
        ),
    ] {
        let out = nhs(&["fake", kind, "--seed", "1"]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, std::fs::read(bundle.join(file)).unwrap());
        std::fs::write(dir.path().join(file), &out.stdout).unwrap();
        for (date, state) in [("2015-01-01", "open"), ("2026-01-01", "closed")] {
            let out = nhs(&["ods", "--dir", path, "--on", date, code]);
            assert!(out.status.success(), "{out:?}");
            assert!(
                String::from_utf8(out.stdout)
                    .unwrap()
                    .starts_with(&format!("{code}\t{state}\t"))
            );
        }
        let refused = nhs(&["fake", "all", "--seed", "2", "-o", path]);
        assert_eq!(refused.status.code(), Some(1));
        assert!(!dir.path().join("epraccur.csv").exists());
        assert_eq!(std::fs::read(dir.path().join(file)).unwrap(), out.stdout);
        std::fs::remove_file(dir.path().join(file)).unwrap();
    }
}

#[test]
fn ods_errors_name_the_problem() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let fails = |args: &[&str], status, needle: &str| {
        let out = nhs(args);
        assert_eq!(out.status.code(), Some(status), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.contains(needle), "{message}");
    };
    fails(&["ods", "--dir", path, "Y99001"], 1, "epraccur.csv");
    fails(&["ods", "--dir", path], 2, "CODE");
    fails(
        &["ods", "--dir", path, "--on", "2026-13-01", "A1"],
        2,
        "--on",
    );
    std::fs::write(dir.path().join("etr.csv"), "RZZ01,SHORT ROW\n").unwrap();
    fails(&["ods", "--dir", path, "RZZ01"], 1, "etr.csv: line 1");
}

#[test]
fn dmd_writes_a_release_and_will_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let out_dir = dir.path().join("release");
    let path = out_dir.to_str().unwrap();
    let out = nhs(&[
        "fake",
        "nhs-uk-dictionary-of-medicines-and-devices",
        "-n",
        "0",
        "--force",
        "-o",
        path,
    ]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("at least one medicine"));
    assert!(!out_dir.exists());
    let out = nhs(&[
        "fake",
        "nhs-uk-dictionary-of-medicines-and-devices",
        "-n",
        "1000000",
        "-o",
        path,
    ]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(!out_dir.exists());

    let out = nhs(&[
        "fake",
        "nhs-uk-dictionary-of-medicines-and-devices",
        "-n",
        "3",
        "-o",
        path,
    ]);
    assert!(out.status.success(), "{out:?}");
    let release = nhs_dmd::Release::from_dir(&out_dir).unwrap();
    assert_eq!(release.ampp.ampps.items.len(), 12);

    // One file that is already there stops all of them.
    let vtm = out_dir.join("f_vtm2_3010126.xml");
    std::fs::remove_file(&vtm).unwrap();
    let out = nhs(&[
        "fake",
        "nhs-uk-dictionary-of-medicines-and-devices",
        "-n",
        "4",
        "-o",
        path,
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--force"));
    assert!(!vtm.exists());
    assert!(
        nhs(&[
            "fake",
            "nhs-uk-dictionary-of-medicines-and-devices",
            "--force",
            "-o",
            path,
        ])
        .status
        .success()
    );
}

#[test]
fn invalid_epd_requests_leave_outputs_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("epd.csv");
    std::fs::write(&old, "keep me").unwrap();
    for kind in ["nhs-england-prescribing-dataset", "all"] {
        for destination in [
            dir.path().join("new"),
            if kind == "nhs-england-prescribing-dataset" {
                old.clone()
            } else {
                dir.path().to_owned()
            },
        ] {
            for (option, value) in [("--month", "1970-01"), ("--practices", "4294967295")] {
                let out = nhs(&[
                    "fake",
                    kind,
                    "--seed",
                    "1",
                    option,
                    value,
                    "--force",
                    "-o",
                    destination.to_str().unwrap(),
                ]);
                assert_eq!(out.status.code(), Some(1), "{out:?}");
                assert_eq!(
                    files_in(dir.path()),
                    BTreeMap::from([(PathBuf::from("epd.csv"), b"keep me".to_vec())])
                );
                assert!(!dir.path().join("new").exists());
                assert!(!dir.path().join("dmd").exists());
            }
        }
    }
}

#[test]
fn all_includes_the_practices_and_medicines_used() {
    use nhs_ods::OrganisationKind::*;
    for (count, practices) in [(1, 5), (10, 20)] {
        let dir = tempfile::tempdir().unwrap();
        let out = nhs(&[
            "fake",
            "all",
            "--seed",
            "1",
            "-n",
            &count.to_string(),
            "--practices",
            &practices.to_string(),
            "-o",
            dir.path().to_str().unwrap(),
        ]);
        assert!(out.status.success(), "{out:?}");
        let open = |name| std::fs::File::open(dir.path().join(name)).unwrap();
        let mut ods = nhs_ods::Directory::new();
        for (kind, file) in [
            (GpPractice, "epraccur.csv"),
            (NhsTrust, "etr.csv"),
            (PrimaryCareNetwork, "epcn.csv"),
            (SubIcbLocation, "eccg.csv"),
        ] {
            ods.extend(nhs_ods::read_standard(open(file), kind).unwrap());
        }
        let sites = nhs_ods::read_nhs_trust_sites_with_operators(open("ets.csv")).unwrap();
        assert_eq!(sites.len(), count);
        for entry in sites {
            assert_eq!(
                ods.get(entry.operator.as_ref().unwrap()).unwrap().kind,
                NhsTrust
            );
        }
        for m in nhs_ods::read_network_memberships(open("epcncorepartnerdetails.csv")).unwrap() {
            assert_eq!(ods.get(&m.practice).unwrap().kind, GpPractice);
            let network = ods.get(&m.network).unwrap();
            assert_eq!(
                ods.get(network.commissioner.as_ref().unwrap())
                    .unwrap()
                    .kind,
                SubIcbLocation
            );
        }
        let release = nhs_dmd::Release::from_dir(dir.path().join("dmd")).unwrap();
        let index = release.index();
        let rows: Vec<_> = nhs_epd::Reader::new(open("epd.csv"))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows.len(), count);
        for row in rows {
            assert_eq!(
                ods.get(&row.practice_ods_code().unwrap()).unwrap().name,
                row.practice_name
            );
            assert_eq!(
                index
                    .vmp(nhs_dmd::VmpId(row.snomed_code.unwrap()))
                    .unwrap()
                    .name,
                row.bnf_presentation_name
            );
        }
    }
}

#[test]
fn ods_reports_an_unusable_directory() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let out = nhs(&["ods", "--dir", file.path().to_str().unwrap(), "ZZ0001"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("epraccur.csv"));
}

#[test]
fn a_directory_in_place_of_a_file_stops_the_bundle_before_writing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("epd.csv")).unwrap();
    let out = nhs(&["fake", "all", "--force", "-o", dir.path().to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("epd.csv"));
    assert!(!dir.path().join("epraccur.csv").exists());
}

#[test]
fn a_file_in_place_of_the_output_directory_is_preserved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bundle");
    std::fs::write(&path, "keep me").unwrap();
    for kind in ["all", "nhs-uk-dictionary-of-medicines-and-devices"] {
        let out = nhs(&["fake", kind, "--force", "-o", path.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");
        let message = String::from_utf8_lossy(&out.stderr);
        assert!(message.contains(path.to_str().unwrap()), "{message}");
    }
}

#[cfg(unix)]
#[test]
fn force_leaves_a_symlink_and_its_target_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("epd.csv");
    let target = dir.path().join("original");
    std::fs::write(&target, "keep me").unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    let out = nhs(&[
        "fake",
        "nhs-england-prescribing-dataset",
        "--force",
        "-o",
        path.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(std::fs::read_link(path).unwrap(), target);
    assert_eq!(std::fs::read_to_string(target).unwrap(), "keep me");
}

#[cfg(unix)]
#[test]
fn forcing_keeps_the_permissions_of_the_file_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let write = |path: &Path| {
        let out = nhs(&["fake", "--force", "-o", path.to_str().unwrap()]);
        assert!(out.status.success(), "{out:?}");
    };
    for wanted in [0o644, 0o640] {
        let file = dir.path().join(format!("{wanted:o}.csv"));
        std::fs::write(&file, "old").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(wanted)).unwrap();
        write(&file);
        assert_eq!(mode(&file), wanted);
    }
    // A new file gets the usual mode, not that of a private temporary file.
    let usual = dir.path().join("usual");
    std::fs::write(&usual, "").unwrap();
    let new = dir.path().join("new.csv");
    write(&new);
    assert_eq!(mode(&new), mode(&usual));
}

#[test]
fn a_count_for_a_fixed_list_is_reported_as_unused() {
    for kind in [
        "nhs-wales-prescribing-chemical-substances",
        "nhs-wales-data-dictionary-administrative-categories",
        "nhs-wales-data-dictionary-ethnic-groups",
    ] {
        let out = nhs(&["fake", kind, "--seed", "1", "-n", "1"]);
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("--count does not apply"),
            "{kind}: {out:?}"
        );
        let quiet = nhs(&["fake", kind, "--seed", "1"]);
        assert_eq!(quiet.stdout, out.stdout);
        assert!(quiet.stderr.is_empty(), "{quiet:?}");
    }
}

#[test]
fn all_lists_every_board_that_welsh_prescribing_uses() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let args = [
        "fake",
        "all",
        "--seed",
        "1",
        "-n",
        "10",
        "--practices",
        "200",
        "-o",
        path,
    ];
    assert!(nhs(&args).status.success());
    let codes = |name: &str, column: usize| -> std::collections::BTreeSet<String> {
        std::fs::read_to_string(dir.path().join(name))
            .unwrap()
            .lines()
            .skip(1)
            .map(|line| line.split(',').nth(column).unwrap().to_owned())
            .collect()
    };
    let used = codes("wpd.csv", 0);
    let listed = codes("wales-dd-organisations.csv", 0);
    let missing: Vec<_> = used.difference(&listed).collect();
    assert!(missing.is_empty(), "{missing:?}");
}
