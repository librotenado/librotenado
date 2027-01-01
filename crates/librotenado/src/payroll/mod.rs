// SPDX-License-Identifier: MIT
//! Payroll (spec part 0013): employments, payslips and what an employer withholds and pays on wages – in Germany the
//! wage tax by the BMF's Programmablaufplan and the social insurance.

mod booking;
mod dec;
mod employment;
mod figures;
mod pap2025;
mod pap2026;
mod register;
mod reports;
mod social;
mod wage_tax;

pub use employment::{
    Employment, EmploymentId, GermanEmployment, GermanInsurance, GermanTax, PayItem, PayItemKind, Payslip, PayslipId,
    PensionStart, PrivateInsurance, YearAndMonth,
};
pub use figures::PayrollError;
pub use register::PayrollProblem;
pub use wage_tax::{
    HealthCover, MAX_AMOUNT, PayPeriod, WageTax, WageTaxError, WageTaxFacts, WageTaxStep, Wages, wage_tax,
    wage_tax_is_provisional, wage_tax_steps,
};

#[cfg(test)]
mod tests {
    use super::{PayrollError, WageTaxFacts, Wages, social, wage_tax, wage_tax_is_provisional};
    use crate::Date;

    /// What is known to be missing, and why: what was looked for and is not published. An entry goes when it comes.
    const AWAITED: &[(&str, u16, &str)] = &[
        ("sv.minor_u1", 2027, "not yet read at the Minijob-Zentrale (as of 1 January 2027)"),
        ("sv.minor_u2", 2027, "not yet read at the Minijob-Zentrale (as of 1 January 2027)"),
        ("sv.household_accident", 2027, "not yet read at the Minijob-Zentrale (as of 1 January 2027)"),
        ("pap", 2027, "not published; that of 2026 until then (BMF, 4 December 2026)"),
        ("est", 2027, "the Einkommensteuerreformgesetz 2027 is not enacted (as of 1 January 2027)"),
        ("de-euer", 2027, "the BMF publishes the Anlage EÜR in late summer"),
        ("de-aveuer", 2027, "published with the Anlage EÜR"),
    ];

    /// What a year lacks: values of the payroll, the Programmablaufplan, the tariff of income tax, the forms with a
    /// mapping for each year.
    fn missing(year: u16) -> Vec<String> {
        let mut missing: Vec<String> = match social::year(year, social::Kind::Minor { household: true }) {
            Ok(_) => Vec::new(),
            Err(PayrollError::Values { missing, .. }) => missing.into_iter().map(str::to_owned).collect(),
            Err(_) => vec!["sv".to_owned()],
        };
        let plan = wage_tax(year, super::PayPeriod::Month, &Wages::default(), &WageTaxFacts::default());
        if plan.is_err() || wage_tax_is_provisional(year) {
            missing.push("pap".to_owned());
        }
        if crate::income_tax_tariff(year, 50_000).is_none() {
            missing.push("est".to_owned());
        }
        let reports = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/reports");
        for form in ["de-ustva", "de-ust", "de-lsta", "de-euer", "de-aveuer"] {
            if !reports.join(format!("{form}-{year}.json")).exists() {
                missing.push(form.to_owned());
            }
        }
        missing
    }

    /// What is missing and nobody has entered as awaited, as of a day: of its year, and from 1 October of the year
    /// after.
    fn forgotten(day: Date) -> Vec<(String, u16)> {
        let next = (day.month() >= 10).then_some(day.year() + 1);
        [Some(day.year()), next]
            .into_iter()
            .flatten()
            .flat_map(|year| missing(year).into_iter().map(move |what| (what, year)))
            .filter(|(what, year)| !AWAITED.iter().any(|(a, y, _)| a == what && y == year))
            .collect()
    }

    #[test]
    fn a_year_nobody_thought_of_is_noticed_from_october_on() {
        let day = |text: &str| text.parse::<Date>().unwrap();
        assert_eq!(forgotten(day("2026-10-01")), []);
        assert_eq!(forgotten(day("2027-09-30")), []);
        assert_eq!(forgotten(day("2027-10-01")).len(), 8, "{:?}", forgotten(day("2027-10-01")));
        // Nothing is awaited that is there.
        for (what, year, _) in AWAITED {
            assert!(missing(*year).iter().any(|m| m == what), "{what} {year} is there");
        }
    }

    /// The insolvency levy of 2028 stands in the law already, 0.15 % again; alone it does not make the year known.
    #[test]
    fn one_value_does_not_make_a_year() {
        let day = Date::new(2028, 1, 1).unwrap();
        let law = crate::LawValues::de();
        assert_eq!(law.of_year("sv.insolvency", day).map(|v| v.value.to_string()), Some("0.15".to_owned()));
        assert_eq!(social::year(2028, social::Kind::Insured).err(), Some(PayrollError::Year(2028)));
    }

    /// Run every day by `.github/workflows/advisories.yml` with the day in `RULES_ON`, never with the other tests: a
    /// checkout from before stays as it was.
    #[test]
    #[ignore = "depends on the day: run daily"]
    fn rules_are_there_for_the_year_to_come() {
        let day = std::env::var("RULES_ON").expect("RULES_ON, the day as YYYY-MM-DD");
        let forgotten = forgotten(day.parse().unwrap());
        assert!(forgotten.is_empty(), "missing: {forgotten:?}; add them, or to AWAITED with what was looked for");
    }
}
