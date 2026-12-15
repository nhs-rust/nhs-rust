use nhs_epd::{Decimal, Reader, YearMonth};
use proptest::prelude::*;

proptest! {
    #[test]
    fn month_parser_only_accepts_the_two_layouts(input in ".{0,10}") {
        if let Ok(month) = input.parse::<YearMonth>() {
            let canonical = month.to_string();
            prop_assert!(input.trim() == canonical || input.trim() == canonical.replace('-', ""));
            prop_assert!((1..=12).contains(&month.month()));
        }
    }

    #[test]
    fn both_layouts_preserve_dates_counts_and_costs(
        year in 0..=9999u16, month in 1..=12u8,
        items in any::<u32>(), cost in -1_000_000..1_000_000i64,
    ) {
        let nic = Decimal::new(cost, 5);
        for (separator, code) in [("-", "BNF_PRESENTATION_CODE"), ("", "BNF_CODE")] {
            let csv = format!("nic,ITEMS,ACTUAL_COST,QUANTITY,TOTAL_QUANTITY,{code},PRACTICE_CODE,YEAR_MONTH\n{nic},{items}.00,0,1.,{items},X,Y99001,{year:04}{separator}{month:02}\n");
            let mut reader = Reader::new(csv.as_bytes()).unwrap();
            let row = reader.next().unwrap().unwrap();
            prop_assert_eq!(row.year_month.year(), year);
            prop_assert_eq!(row.year_month.month(), month);
            prop_assert_eq!(row.items, u64::from(items));
            prop_assert_eq!(row.nic, nic);
            prop_assert!(reader.next().is_none());
        }
    }

    #[test]
    fn year_month_first_and_last_day_round_trip(year in 0..=9999u16, month in 1..=12u8) {
        let ym = YearMonth::new(year, month).unwrap();
        let first = ym.first_day().unwrap();
        let last = ym.last_day().unwrap();
        prop_assert!(first <= last);
        prop_assert!(ym.contains(first));
        prop_assert!(ym.contains(last));
        prop_assert_eq!(YearMonth::try_from(first).unwrap(), ym);
        prop_assert_eq!(YearMonth::try_from(last).unwrap(), ym);
    }
}
