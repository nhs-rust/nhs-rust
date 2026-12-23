//! Fake dm+d release files.

use crate::Fake;
use crate::epd::{Product, product};
use crate::rng::Rng;
use std::io::{self, Write};

/// One XML file of a fake dm+d release, for [`Fake::write_dmd`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DmdFile {
    /// Virtual therapeutic moieties.
    Vtm,
    /// Virtual medicinal products.
    Vmp,
    /// Virtual medicinal product packs.
    Vmpp,
    /// Actual medicinal products.
    Amp,
    /// Actual medicinal product packs.
    Ampp,
    /// Ingredients.
    Ingredient,
    /// Lookup tables for the codes in the other files.
    Lookup,
    /// Barcodes of the actual packs.
    Gtin,
    /// BNF codes (supplementary).
    Bnf,
    /// Historic codes (supplementary).
    History,
}

impl DmdFile {
    /// Every file of a release.
    pub const ALL: &'static [DmdFile] = &[
        Self::Vtm,
        Self::Vmp,
        Self::Vmpp,
        Self::Amp,
        Self::Ampp,
        Self::Ingredient,
        Self::Lookup,
        Self::Gtin,
        Self::Bnf,
        Self::History,
    ];

    /// A file name in the style of the published files, such as
    /// `f_vtm2_3010126.xml`.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Vtm => "f_vtm2_3010126.xml",
            Self::Vmp => "f_vmp2_3010126.xml",
            Self::Vmpp => "f_vmpp2_3010126.xml",
            Self::Amp => "f_amp2_3010126.xml",
            Self::Ampp => "f_ampp2_3010126.xml",
            Self::Ingredient => "f_ingredient2_3010126.xml",
            Self::Lookup => "f_lookup2_3010126.xml",
            Self::Gtin => "f_gtin2_0010126.xml",
            Self::Bnf => "f_bnf1_0010126.xml",
            Self::History => "f_history1_0010126.xml",
        }
    }
}

const PACK_SIZES: [u64; 2] = [28, 84];
const SUPPLIERS: [&str; 6] = [
    "Example Ashfield Pharma Ltd",
    "Example Briarwood Generics Ltd",
    "Example Cedarholm Healthcare Ltd",
    "Example Dunmoor Laboratories Ltd",
    "Example Elmstead Medicines Ltd",
    "Example Foxley Pharma Ltd",
];

const TABLET: usize = 0;
const CAPSULE: usize = 1;
const MILLIGRAM: usize = 2;

/// Placeholder identifiers. The third and second digits from the end of a SNOMED
/// CT identifier give its type, and `99` is not a type, so none of these is real.
fn id(range: u64, index: usize) -> u64 {
    999_000_000_000_990 + range * 100_000_000_000 + index as u64 * 1_000
}
fn vtm(medicine: usize) -> u64 {
    id(1, medicine)
}
fn old_vmp(medicine: usize) -> u64 {
    id(2, medicine)
}
fn ingredient(medicine: usize) -> u64 {
    id(3, medicine)
}
fn vmpp(medicine: usize, pack: usize) -> u64 {
    id(4, medicine * 2 + pack)
}
fn amp(medicine: usize, brand: usize) -> u64 {
    id(5, medicine * 2 + brand)
}
fn ampp(medicine: usize, brand: usize, pack: usize) -> u64 {
    id(6, medicine * 4 + brand * 2 + pack)
}
fn supplier(index: usize) -> u64 {
    id(7, index)
}
/// Units and forms share [`TABLET`] and [`CAPSULE`].
fn unit(index: usize) -> u64 {
    id(8, index)
}
fn form(index: usize) -> u64 {
    id(8, 10 + index)
}
fn oral() -> u64 {
    id(8, 20)
}

/// A barcode that starts 952, which GS1 keeps for examples, with a valid check
/// digit, padded to 14 digits.
fn gtin(serial: usize) -> String {
    let stem = format!("952{serial:09}");
    let sum: u32 = stem
        .bytes()
        .rev()
        .zip([3, 1].into_iter().cycle())
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    format!("0{stem}{}", (10 - sum % 10) % 10)
}

impl Fake {
    /// The most medicines that [`Fake::write_dmd`] can write.
    pub const MAX_MEDICINES: usize = 999_999;

    /// Write one file of a fake dm+d release with `medicines` medicines.
    ///
    /// Each medicine is one VTM and one VMP, with two pack sizes and two
    /// suppliers, so it has two VMPPs, two AMPs, and four AMPPs. To make a
    /// release, write every file in [`DmdFile::ALL`] with the same seed and
    /// number of medicines.
    ///
    /// The first six medicines are those in the rows of [`Fake::write_epd`],
    /// with the same codes, names, and prices. The seed decides the suppliers.
    /// Every eighth medicine has a historic code, and every eighth actual pack is
    /// discontinued.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`], and writes nothing, if there are
    /// more than [`Fake::MAX_MEDICINES`]. A release with none is well-formed, but
    /// `nhs-dmd` rejects it.
    ///
    /// ```
    /// use nhs_fake::{DmdFile, Fake};
    ///
    /// # let dir = tempfile::tempdir()?;
    /// for file in DmdFile::ALL {
    ///     let out = std::fs::File::create(dir.path().join(file.file_name()))?;
    ///     Fake::new(42).write_dmd(*file, 10, std::io::BufWriter::new(out))?;
    /// }
    /// let release = nhs_dmd::Release::from_dir(&dir)?;
    /// assert_eq!(release.vmp.vmps.items.len(), 10);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn write_dmd<W: Write>(
        &self,
        file: DmdFile,
        medicines: usize,
        mut writer: W,
    ) -> io::Result<()> {
        if medicines > Self::MAX_MEDICINES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("there are at most {} fake medicines", Self::MAX_MEDICINES),
            ));
        }
        let w = &mut writer;
        writeln!(w, r#"<?xml version="1.0" encoding="utf-8"?>"#)?;
        match file {
            DmdFile::Vtm => section(w, "VIRTUAL_THERAPEUTIC_MOIETIES", |w| {
                each(medicines, |m| {
                    let name = product(m).substance;
                    writeln!(w, "<VTM><VTMID>{}</VTMID><NM>{name}</NM></VTM>", vtm(m))
                })
            }),
            DmdFile::Vmp => vmp_file(w, medicines),
            DmdFile::Vmpp => vmpp_file(w, medicines),
            DmdFile::Amp => self.amp_file(w, medicines),
            DmdFile::Ampp => self.ampp_file(w, medicines),
            DmdFile::Ingredient => section(w, "INGREDIENT_SUBSTANCES", |w| {
                each(medicines, |m| {
                    let name = product(m).substance;
                    writeln!(
                        w,
                        "<ING><ISID>{}</ISID><NM>{name}</NM></ING>",
                        ingredient(m)
                    )
                })
            }),
            DmdFile::Lookup => lookup_file(w),
            DmdFile::Gtin => section(w, "GTIN_DETAILS", |w| {
                section(w, "AMPPS", |w| each(medicines, |m| gtins(w, m)))
            }),
            DmdFile::Bnf => section(w, "BNF_DETAILS", |w| {
                section(w, "VMPS", |w| {
                    each(medicines, |m| {
                        let id = product(m).vmp;
                        let code = m + 1;
                        writeln!(w, "<VMP><VPID>{id}</VPID><BNF>ZZ{code:06}</BNF></VMP>")
                    })
                })
            }),
            DmdFile::History => section(w, "HISTORY", |w| {
                section(w, "VMPS", |w| {
                    each(medicines, |m| {
                        if !has_old_code(m) {
                            return Ok(());
                        }
                        writeln!(
                            w,
                            "<VMP><IDCURRENT>{}</IDCURRENT><IDPREVIOUS>{}</IDPREVIOUS>\
                             <STARTDT>2015-01-01</STARTDT><ENDDT>2019-12-31</ENDDT></VMP>",
                            product(m).vmp,
                            old_vmp(m)
                        )
                    })
                })
            }),
        }?;
        writer.flush()
    }

    /// The two suppliers of a medicine, which always differ.
    fn suppliers(&self, medicine: usize) -> [usize; 2] {
        let mut rng = Rng::new(self.seed, 30, medicine as u64);
        let count = SUPPLIERS.len() as u64;
        let first = rng.below(count);
        let second = (first + 1 + rng.below(count - 1)) % count;
        [first as usize, second as usize]
    }

    fn amp_file(&self, w: &mut impl Write, medicines: usize) -> io::Result<()> {
        section(w, "ACTUAL_MEDICINAL_PRODUCTS", |w| {
            section(w, "AMPS", |w| {
                each(medicines, |m| {
                    let Product { vmp, name, .. } = product(m);
                    for (brand, by) in self.suppliers(m).into_iter().enumerate() {
                        writeln!(
                            w,
                            "<AMP><APID>{}</APID><VPID>{vmp}</VPID><NM>{name}</NM>\
                             <DESC>{name} ({})</DESC><SUPPCD>{}</SUPPCD>\
                             <LIC_AUTHCD>0001</LIC_AUTHCD>\
                             <AVAIL_RESTRICTCD>0001</AVAIL_RESTRICTCD></AMP>",
                            amp(m, brand),
                            SUPPLIERS[by],
                            supplier(by)
                        )?;
                    }
                    Ok(())
                })
            })?;
            section(w, "LICENSED_ROUTE", |w| {
                each(medicines, |m| {
                    for brand in 0..2 {
                        writeln!(
                            w,
                            "<LIC_ROUTE><APID>{}</APID><ROUTECD>{}</ROUTECD></LIC_ROUTE>",
                            amp(m, brand),
                            oral()
                        )?;
                    }
                    Ok(())
                })
            })
        })
    }

    fn ampp_file(&self, w: &mut impl Write, medicines: usize) -> io::Result<()> {
        section(w, "ACTUAL_MEDICINAL_PROD_PACKS", |w| {
            section(w, "AMPPS", |w| {
                each(medicines, |m| {
                    let Product { name, unit, .. } = product(m);
                    let suppliers = self.suppliers(m);
                    actual_packs(|brand, pack| {
                        let discontinued = if is_discontinued(m, brand, pack) {
                            "<DISCCD>0001</DISCCD><DISCDT>2025-06-30</DISCDT>"
                        } else {
                            ""
                        };
                        writeln!(
                            w,
                            "<AMPP><APPID>{}</APPID><NM>{name} ({}) {} {unit}</NM>\
                             <VPPID>{}</VPPID><APID>{}</APID>\
                             <LEGAL_CATCD>0001</LEGAL_CATCD>{discontinued}</AMPP>",
                            ampp(m, brand, pack),
                            SUPPLIERS[suppliers[brand]],
                            PACK_SIZES[pack],
                            vmpp(m, pack),
                            amp(m, brand)
                        )
                    })
                })
            })?;
            section(w, "MEDICINAL_PRODUCT_PRICE", |w| {
                each(medicines, |m| {
                    actual_packs(|brand, pack| {
                        writeln!(
                            w,
                            "<PRICE_INFO><APPID>{}</APPID><PRICE>{}</PRICE>\
                             <PRICEDT>2025-04-01</PRICEDT>\
                             <PRICE_BASISCD>0001</PRICE_BASISCD></PRICE_INFO>",
                            ampp(m, brand, pack),
                            product(m).unit_pence * PACK_SIZES[pack]
                        )
                    })
                })
            })
        })
    }
}

/// Write `<name>`, then `body`, then `</name>`.
fn section<W: Write>(
    w: &mut W,
    name: &str,
    body: impl FnOnce(&mut W) -> io::Result<()>,
) -> io::Result<()> {
    writeln!(w, "<{name}>")?;
    body(w)?;
    writeln!(w, "</{name}>")
}

fn each(medicines: usize, item: impl FnMut(usize) -> io::Result<()>) -> io::Result<()> {
    (0..medicines).try_for_each(item)
}

/// Call `item` with the brand and pack size of each actual pack of a medicine.
fn actual_packs(mut item: impl FnMut(usize, usize) -> io::Result<()>) -> io::Result<()> {
    [(0, 0), (0, 1), (1, 0), (1, 1)]
        .into_iter()
        .try_for_each(|(brand, pack)| item(brand, pack))
}

fn is_discontinued(medicine: usize, brand: usize, pack: usize) -> bool {
    (medicine * 4 + brand * 2 + pack) % 8 == 7
}

fn dose_form(product: &Product) -> usize {
    if product.unit == "tablet" {
        TABLET
    } else {
        CAPSULE
    }
}

fn has_old_code(medicine: usize) -> bool {
    medicine % 8 == 7
}

fn vmp_file(w: &mut impl Write, medicines: usize) -> io::Result<()> {
    section(w, "VIRTUAL_MED_PRODUCTS", |w| {
        section(w, "VMPS", |w| {
            each(medicines, |m| {
                let p = product(m);
                let old = if has_old_code(m) {
                    format!(
                        "<VPIDDT>2020-01-01</VPIDDT><VPIDPREV>{}</VPIDPREV>",
                        old_vmp(m)
                    )
                } else {
                    String::new()
                };
                let dose = unit(dose_form(&p));
                writeln!(
                    w,
                    "<VMP><VPID>{}</VPID>{old}<VTMID>{}</VTMID><NM>{}</NM>\
                     <BASISCD>0001</BASISCD><PRES_STATCD>0001</PRES_STATCD>\
                     <DF_INDCD>1</DF_INDCD><UDFS>1.000</UDFS><UDFS_UOMCD>{dose}</UDFS_UOMCD>\
                     <UNIT_DOSE_UOMCD>{dose}</UNIT_DOSE_UOMCD></VMP>",
                    p.vmp,
                    vtm(m),
                    p.name
                )
            })
        })?;
        section(w, "VIRTUAL_PRODUCT_INGREDIENT", |w| {
            each(medicines, |m| {
                let p = product(m);
                writeln!(
                    w,
                    "<VPI><VPID>{}</VPID><ISID>{}</ISID><BASIS_STRNTCD>0001</BASIS_STRNTCD>\
                     <STRNT_NMRTR_VAL>{}.000</STRNT_NMRTR_VAL>\
                     <STRNT_NMRTR_UOMCD>{}</STRNT_NMRTR_UOMCD></VPI>",
                    p.vmp,
                    ingredient(m),
                    p.milligrams,
                    unit(MILLIGRAM)
                )
            })
        })?;
        section(w, "DRUG_FORM", |w| {
            each(medicines, |m| {
                let p = product(m);
                writeln!(
                    w,
                    "<DFORM><VPID>{}</VPID><FORMCD>{}</FORMCD></DFORM>",
                    p.vmp,
                    form(dose_form(&p))
                )
            })
        })?;
        section(w, "DRUG_ROUTE", |w| {
            each(medicines, |m| {
                writeln!(
                    w,
                    "<DROUTE><VPID>{}</VPID><ROUTECD>{}</ROUTECD></DROUTE>",
                    product(m).vmp,
                    oral()
                )
            })
        })?;
        section(w, "CONTROL_DRUG_INFO", |w| {
            each(medicines, |m| {
                writeln!(
                    w,
                    "<CONTROL_INFO><VPID>{}</VPID><CATCD>0000</CATCD></CONTROL_INFO>",
                    product(m).vmp
                )
            })
        })
    })
}

fn vmpp_file(w: &mut impl Write, medicines: usize) -> io::Result<()> {
    section(w, "VIRTUAL_MED_PRODUCT_PACK", |w| {
        section(w, "VMPPS", |w| {
            each(medicines, |m| {
                let p = product(m);
                let uom = unit(dose_form(&p));
                for (pack, size) in PACK_SIZES.into_iter().enumerate() {
                    writeln!(
                        w,
                        "<VMPP><VPPID>{}</VPPID><NM>{} {size} {}</NM><VPID>{}</VPID>\
                         <QTYVAL>{size}.00</QTYVAL><QTY_UOMCD>{uom}</QTY_UOMCD></VMPP>",
                        vmpp(m, pack),
                        p.name,
                        p.unit,
                        p.vmp
                    )?;
                }
                Ok(())
            })
        })?;
        section(w, "DRUG_TARIFF_INFO", |w| {
            each(medicines, |m| {
                for (pack, size) in PACK_SIZES.into_iter().enumerate() {
                    writeln!(
                        w,
                        "<DTINFO><VPPID>{}</VPPID><PAY_CATCD>0001</PAY_CATCD>\
                         <PRICE>{}</PRICE><DT>2025-04-01</DT></DTINFO>",
                        vmpp(m, pack),
                        product(m).unit_pence * size
                    )?;
                }
                Ok(())
            })
        })
    })
}

/// Every barcode of a medicine's packs. A discontinued pack also has an earlier one.
fn gtins(w: &mut impl Write, medicine: usize) -> io::Result<()> {
    actual_packs(|brand, pack| {
        let serial = (medicine * 4 + brand * 2 + pack) * 2;
        let (earlier, start) = if is_discontinued(medicine, brand, pack) {
            let earlier = format!(
                "<GTINDATA><GTIN>{}</GTIN><STARTDT>2015-01-01</STARTDT>\
                 <ENDDT>2019-12-31</ENDDT></GTINDATA>",
                gtin(serial + 1)
            );
            (earlier, "2020-01-01")
        } else {
            (String::new(), "2015-01-01")
        };
        writeln!(
            w,
            "<AMPP><AMPPID>{}</AMPPID>{earlier}\
             <GTINDATA><GTIN>{}</GTIN><STARTDT>{start}</STARTDT></GTINDATA></AMPP>",
            ampp(medicine, brand, pack),
            gtin(serial)
        )
    })
}

/// The codes that the other files use, with invented descriptions.
fn lookup_file(w: &mut impl Write) -> io::Result<()> {
    let one = |code: &str, text: &str| vec![(code.to_owned(), text.to_owned())];
    let ids = |items: &[(u64, &str)]| {
        items
            .iter()
            .map(|(id, text)| (id.to_string(), (*text).to_owned()))
            .collect::<Vec<_>>()
    };
    let suppliers: Vec<_> = SUPPLIERS
        .iter()
        .enumerate()
        .map(|(i, name)| (supplier(i), *name))
        .collect();
    let tables = [
        ("COMBINATION_PACK_IND", vec![]),
        ("BASIS_OF_NAME", one("0001", "Example basis of name")),
        (
            "VIRTUAL_PRODUCT_PRES_STATUS",
            one("0001", "Example: suitable for prescribing"),
        ),
        (
            "CONTROL_DRUG_CATEGORY",
            one("0000", "Example: not controlled"),
        ),
        (
            "LICENSING_AUTHORITY",
            one("0001", "Example licensing authority"),
        ),
        (
            "UNIT_OF_MEASURE",
            ids(&[
                (unit(TABLET), "tablet"),
                (unit(CAPSULE), "capsule"),
                (unit(MILLIGRAM), "mg"),
            ]),
        ),
        (
            "FORM",
            ids(&[(form(TABLET), "Tablet"), (form(CAPSULE), "Capsule")]),
        ),
        ("ROUTE", ids(&[(oral(), "Oral")])),
        (
            "DT_PAYMENT_CATEGORY",
            one("0001", "Example payment category"),
        ),
        ("SUPPLIER", ids(&suppliers)),
        ("BASIS_OF_STRNTH", one("0001", "Example basis of strength")),
        ("DISCONTINUED_IND", one("0001", "Example: discontinued")),
        ("DF_INDICATOR", one("1", "Example: discrete doses")),
        ("PRICE_BASIS", one("0001", "Example price basis")),
        ("LEGAL_CATEGORY", one("0001", "Example legal category")),
        (
            "AVAILABILITY_RESTRICTION",
            one("0001", "Example: no restriction"),
        ),
    ];
    section(w, "LOOKUP", |w| {
        for (name, items) in &tables {
            section(w, name, |w| {
                for (code, text) in items {
                    writeln!(w, "<INFO><CD>{code}</CD><DESC>{text}</DESC></INFO>")?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })
}
