#[path = "../examples/cost_by_product/report.rs"]
mod report;

use nhs_dmd::Release;
use nhs_epd::Reader;
use nhs_ods::read_gp_practices;

#[test]
fn joins_both_product_types_and_keeps_unmatched_costs() {
    let practices = "Y99001,OPEN,,,,,,,,,,\nY99002,CLOSED,,,,,,,,,,,C\n";
    let directory = read_gp_practices(practices.as_bytes())
        .unwrap()
        .into_iter()
        .collect();
    let release = Release {
        vmp: nhs_dmd::from_str(
            "<VIRTUAL_MED_PRODUCTS><VMPS><VMP>
                <VPID>101</VPID><NM>Example, tablets</NM>
                <BASISCD>0001</BASISCD><PRES_STATCD>0001</PRES_STATCD>
            </VMP></VMPS></VIRTUAL_MED_PRODUCTS>",
        )
        .unwrap(),
        amp: nhs_dmd::from_str(
            "<ACTUAL_MEDICINAL_PRODUCTS><AMPS><AMP>
                <APID>102</APID><VPID>101</VPID><NM>Brand</NM><DESC>Example brand</DESC>
                <SUPPCD>123</SUPPCD><LIC_AUTHCD>0001</LIC_AUTHCD>
                <AVAIL_RESTRICTCD>0001</AVAIL_RESTRICTCD>
            </AMP></AMPS></ACTUAL_MEDICINAL_PRODUCTS>",
        )
        .unwrap(),
        ..Release::default()
    };
    let input = "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST,SNOMED_CODE
202609,Y99001,X,1,1,1,0.1,0.09,101
202609,Y99001,X,1,1,1,0.2,0.18,101
202609,Y99002,Y,1,1,1,1,0.9,102
202609,Y99999,Z,1,1,1,2,1.8,999
202609,-,A,1,1,1,3,2.7,
202609,-,B,1,1,1,4,3.6,";
    let mut out = Vec::new();
    report::write(
        Reader::new(input.as_bytes()).unwrap(),
        &directory,
        &release,
        &mut out,
    )
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "YEAR_MONTH,PRACTICE_STATUS,SNOMED_CODE,BNF_FALLBACK,PRODUCT_TYPE,PRODUCT_NAME,NIC,ACTUAL_COST
2026-09,closed,102,,AMP,Brand,1,0.9
2026-09,open,101,,VMP,\"Example, tablets\",0.3,0.27
2026-09,unknown,,A,unknown,,3,2.7
2026-09,unknown,,B,unknown,,4,3.6
2026-09,unknown,999,,unknown,,2,1.8
");
}

#[test]
fn uses_month_relative_ods_status_and_resolves_historic_dmd_codes() {
    let practices = "Y99001,CLOSING SURGERY,,,,,,,,,19900101,20261031,C\n";
    let directory = read_gp_practices(practices.as_bytes())
        .unwrap()
        .into_iter()
        .collect();
    let release = Release {
        vmp: nhs_dmd::from_str(
            "<VIRTUAL_MED_PRODUCTS><VMPS><VMP>
                <VPID>200000001</VPID><VPIDPREV>200000000</VPIDPREV><NM>Examplamol 500mg tablets</NM>
                <BASISCD>0001</BASISCD><PRES_STATCD>0001</PRES_STATCD>
            </VMP></VMPS></VIRTUAL_MED_PRODUCTS>",
        )
        .unwrap(),
        ..Release::default()
    };
    let input = "YEAR_MONTH,PRACTICE_CODE,BNF_PRESENTATION_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST,SNOMED_CODE
2026-09,Y99001,X,1,1,1,1.00,0.90,200000000
2026-11,Y99001,X,1,1,1,2.00,1.80,200000000
";
    let mut out = Vec::new();
    report::write(
        Reader::new(input.as_bytes()).unwrap(),
        &directory,
        &release,
        &mut out,
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "YEAR_MONTH,PRACTICE_STATUS,SNOMED_CODE,BNF_FALLBACK,PRODUCT_TYPE,PRODUCT_NAME,NIC,ACTUAL_COST
2026-09,open,200000000,,VMP,Examplamol 500mg tablets,1.00,0.90
2026-11,closed,200000000,,VMP,Examplamol 500mg tablets,2.00,1.80
"
    );
}

#[test]
fn both_cost_columns_reject_rounding_and_overflow() {
    for cost in [
        "9999999999999999999999999999",
        "79228162514264337593543950335",
    ] {
        for values in [format!("{cost},0"), format!("0,{cost}")] {
            let input = format!(
                "YEAR_MONTH,PRACTICE_CODE,BNF_CODE,QUANTITY,ITEMS,TOTAL_QUANTITY,NIC,ACTUAL_COST\n202609,AAA,X,1,1,1,{values}\n202609,AAA,X,1,1,1,0.01,0.01\n"
            );
            let mut out = Vec::new();
            let result = report::write(
                Reader::new(input.as_bytes()).unwrap(),
                &Default::default(),
                &Release::default(),
                &mut out,
            );
            assert!(result.is_err());
            assert!(out.is_empty());
        }
    }
}
