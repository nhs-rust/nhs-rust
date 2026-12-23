use nhs_dmd::{Concept, Release};
use nhs_fake::{DmdFile, Fake};
use std::collections::HashSet;

fn xml(seed: u64, file: DmdFile, medicines: usize) -> String {
    let mut out = Vec::new();
    Fake::new(seed)
        .write_dmd(file, medicines, &mut out)
        .unwrap();
    String::from_utf8(out).unwrap()
}

fn release(seed: u64, medicines: usize) -> Release {
    let dir = tempfile::tempdir().unwrap();
    for file in DmdFile::ALL {
        std::fs::write(
            dir.path().join(file.file_name()),
            xml(seed, *file, medicines),
        )
        .unwrap();
    }
    Release::from_dir(&dir).unwrap()
}

#[test]
fn a_release_reads_back_and_its_parts_join() {
    let release = release(1, 16);
    assert_eq!(release.vtm.items.len(), 16);
    assert_eq!(release.vmp.vmps.items.len(), 16);
    assert_eq!(release.vmpp.vmpps.items.len(), 32);
    assert_eq!(release.amp.amps.items.len(), 32);
    assert_eq!(release.ampp.ampps.items.len(), 64);
    assert_eq!(release.ingredient.items.len(), 16);

    let index = release.index();
    for vmp in &release.vmp.vmps.items {
        assert!(index.vtm(vmp.vtm_id.unwrap()).is_some(), "{}", vmp.name);
        assert!(index.bnf_for_vmp(vmp.id).is_some(), "{}", vmp.name);
    }
    for item in &release.vmp.ingredients.items {
        assert!(index.ingredient(item.ingredient_id).is_some());
    }
    for vmpp in &release.vmpp.vmpps.items {
        assert!(index.vmp(vmpp.vmp_id).is_some(), "{}", vmpp.name);
    }
    for amp in &release.amp.amps.items {
        assert!(index.vmp(amp.vmp_id).is_some(), "{}", amp.name);
    }
    for ampp in &release.ampp.ampps.items {
        let amp = index.amp(ampp.amp_id).unwrap();
        let vmpp = index.vmpp(ampp.vmpp_id).unwrap();
        assert_eq!(amp.vmp_id, vmpp.vmp_id, "{}", ampp.name);
    }
    let discontinued = release.ampp.ampps.items.iter();
    assert_eq!(
        discontinued
            .filter(|p| p.discontinued_code.is_some())
            .count(),
        8
    );
}

#[test]
fn every_code_is_in_the_lookup_file() {
    let release = release(2, 12);
    let lookup = &release.lookup;
    for vmp in &release.vmp.vmps.items {
        let name = lookup.basis_of_name.description(&vmp.basis_code.0);
        assert!(name.is_some());
        let unit = vmp.unit_dose_uom.unwrap().to_string();
        assert!(lookup.unit_of_measure.description(&unit).is_some());
    }
    for item in &release.vmp.ingredients.items {
        let unit = item.strength_numerator_uom.unwrap().to_string();
        assert_eq!(lookup.unit_of_measure.description(&unit), Some("mg"));
    }
    for item in &release.vmp.drug_forms.items {
        let form = item.form_id.to_string();
        assert!(lookup.form.description(&form).is_some());
    }
    for item in &release.vmp.drug_routes.items {
        let route = item.route_id.to_string();
        assert_eq!(lookup.route.description(&route), Some("Oral"));
    }
    for vmpp in &release.vmpp.vmpps.items {
        let unit = vmpp.quantity_uom.unwrap().to_string();
        let unit = lookup.unit_of_measure.description(&unit).unwrap();
        assert!(vmpp.name.ends_with(unit), "{}", vmpp.name);
    }
    for amp in &release.amp.amps.items {
        let supplier = lookup.supplier.description(&amp.supplier_id.to_string());
        let supplier = supplier.unwrap();
        assert!(amp.description.ends_with(&format!("({supplier})")));
    }
}

#[test]
fn identifiers_are_distinct_and_not_real() {
    let release = release(3, 200);
    let mut ids: Vec<u64> = Vec::new();
    ids.extend(release.vtm.items.iter().map(|i| i.id.0));
    ids.extend(release.vmpp.vmpps.items.iter().map(|i| i.id.0));
    ids.extend(release.amp.amps.items.iter().map(|i| i.id.0));
    ids.extend(release.ampp.ampps.items.iter().map(|i| i.id.0));
    ids.extend(release.ingredient.items.iter().map(|i| i.id.0));
    // The two digits before the last give the type of a SNOMED CT identifier.
    assert!(ids.iter().all(|id| id / 10 % 100 == 99));
    ids.extend(release.vmp.vmps.items.iter().map(|i| i.id.0));
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
}

#[test]
fn historic_codes_and_barcodes_resolve() {
    let release = release(4, 8);
    let index = release.index();
    let old = &release.history.as_ref().unwrap().vmps.items;
    assert_eq!(old.len(), 1);
    match index.resolve_concept(old[0].id_previous) {
        Some(Concept::Vmp(vmp)) => assert_eq!(vmp.id.0, old[0].id_current),
        other => panic!("{other:?}"),
    }

    let mut seen = HashSet::new();
    for pack in &release.gtin.as_ref().unwrap().ampps.items {
        for gtin in &pack.gtins {
            assert!(gtin.gtin.starts_with("0952"), "{}", gtin.gtin);
            assert!(seen.insert(&gtin.gtin), "{} repeats", gtin.gtin);
            let sum: u32 = gtin
                .gtin
                .chars()
                .map(|c| c.to_digit(10).unwrap())
                .zip([3, 1].into_iter().cycle())
                .map(|(digit, weight)| digit * weight)
                .sum();
            assert_eq!(sum % 10, 0, "{}", gtin.gtin);
            let found = index.ampps_by_gtin(&gtin.gtin);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].id, pack.ampp_id);
        }
    }
    // 32 packs, 4 of them with an earlier barcode.
    assert_eq!(seen.len(), 36);
}

#[test]
fn prescribing_rows_join_to_medicines() {
    let release = release(5, 6);
    let index = release.index();
    let mut epd = Vec::new();
    Fake::new(5).write_epd(2026, 9, 4, 100, &mut epd).unwrap();
    for row in nhs_epd::Reader::new(epd.as_slice()).unwrap() {
        let row = row.unwrap();
        let Some(Concept::Vmp(vmp)) = index.resolve_concept(row.snomed_code.unwrap()) else {
            panic!("{:?} is not a VMP", row.snomed_code);
        };
        assert_eq!(vmp.name, row.bnf_presentation_name);
    }
}

#[test]
fn the_seed_decides_the_suppliers() {
    assert_eq!(xml(7, DmdFile::Amp, 20), xml(7, DmdFile::Amp, 20));
    assert_ne!(xml(7, DmdFile::Amp, 20), xml(8, DmdFile::Amp, 20));
    assert_eq!(xml(7, DmdFile::Vmp, 20), xml(8, DmdFile::Vmp, 20));
}

#[test]
fn output_for_a_seed_does_not_change_between_releases() {
    // People keep fixtures made with a seed, so a change here is a breaking one.
    let xml = xml(42, DmdFile::Ampp, 1);
    assert_eq!(
        xml.lines().nth(3).unwrap(),
        "<AMPP><APPID>999600000000990</APPID><NM>Examplamol 500mg tablets (Example Cedarholm Healthcare Ltd) 28 tablet</NM><VPPID>999400000000990</VPPID><APID>999500000000990</APID><LEGAL_CATCD>0001</LEGAL_CATCD></AMPP>"
    );
}

#[test]
fn too_many_medicines_writes_nothing() {
    let mut out = Vec::new();
    let result = Fake::new(1).write_dmd(DmdFile::Vtm, Fake::MAX_MEDICINES + 1, &mut out);
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    assert!(out.is_empty());
}

/// A disk with room for some bytes, which then is full.
struct Disk {
    room: usize,
}

impl std::io::Write for Disk {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let written = data.len().min(self.room);
        self.room -= written;
        if written == 0 && !data.is_empty() {
            return Err(std::io::ErrorKind::StorageFull.into());
        }
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_full_disk_is_an_error_wherever_it_happens() {
    let fake = Fake::new(1);
    for file in DmdFile::ALL {
        let size = xml(1, *file, 1).len();
        for room in 0..size {
            let result = fake.write_dmd(*file, 1, Disk { room });
            let kind = result.unwrap_err().kind();
            assert_eq!(kind, std::io::ErrorKind::StorageFull, "{file:?} {room}");
        }
        fake.write_dmd(*file, 1, Disk { room: size }).unwrap();
    }
}
