// SPDX-License-Identifier: MIT
//! Reference library of librotenado, the open protocol for accounting data.
//!
//! Version 0.1 covers the base every other part builds on: amounts as exact counts of a currency's smallest unit,
//! calendar dates, bookings that must balance, and events – immutable, ordered by a hybrid logical clock, chained per
//! device and identified by the hash of their canonical encoding – that a set of books is made of. Two sets of events
//! merge by union; what cannot be merged silently is reported, never guessed. Around them: the harmonised chart of
//! accounts with translations of national charts, documents with their originals, and the organisations and persons
//! the books belong to.

/// Deserialises an optional member that, when present, is not `null` – absent is the one form of "none".
pub(crate) fn present<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// Deserialises a map that, when present, is not empty – absent is the one form of "none".
pub(crate) fn non_empty_map<'de, D, K, V>(deserializer: D) -> Result<std::collections::BTreeMap<K, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    K: serde::Deserialize<'de> + Ord,
    V: serde::Deserialize<'de>,
{
    let map = <std::collections::BTreeMap<K, V> as serde::Deserialize>::deserialize(deserializer)?;
    if map.is_empty() { Err(serde::de::Error::custom("an empty map is left out, not written")) } else { Ok(map) }
}

/// Deserialises an optional text that, when present, is neither `null` nor empty – absent is the one form of "none".
pub(crate) fn present_text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let text = <String as serde::Deserialize>::deserialize(deserializer)?;
    if text.is_empty() {
        Err(serde::de::Error::custom("an empty text is left out, not written"))
    } else {
        Ok(Some(text))
    }
}

/// Deserialises a text that is never empty.
pub(crate) fn text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = <String as serde::Deserialize>::deserialize(deserializer)?;
    if text.is_empty() { Err(serde::de::Error::custom("the text is empty")) } else { Ok(text) }
}

/// Deserialises a list that, when present, is not empty – absent is the one form of "none".
pub(crate) fn non_empty<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let items = <Vec<T> as serde::Deserialize>::deserialize(deserializer)?;
    if items.is_empty() { Err(serde::de::Error::custom("an empty list is left out, not written")) } else { Ok(items) }
}

pub(crate) use kernoid_core::{is_uuid, safe_u64};

mod asset;
#[cfg(feature = "pdf")]
mod attached;
mod balance;
pub mod bank_csv;
mod booking;
mod books;
pub mod calculator;
pub mod camt;
mod capital;
mod chart;
mod date;
mod decimal;
mod document;
pub mod en16931;
mod event;
mod filing;
pub mod gobd;
mod income_tax;
mod invoice;
mod law;
mod money;
pub mod mt940;
mod names;
mod object;
mod party;
pub mod payroll;
mod profit_tax;
mod report;
mod statement;
mod tax;
mod xml;

// What every program on kernoid shares: canonical JSON, hashes, objects with their type, clocks and chains. The
// specification describes it in full (parts 0002 and 0003); that the library takes it from kernoid is a detail.
pub use kernoid_core::{
    Bytes, CanonicalError, MAX_SAFE_INTEGER, Object, ObjectError, Sha256Hash, canonicalize,
    log::{ChainProblem, Clock, DeviceId, EventHash, Hlc},
    to_canonical_vec, to_root,
};

/// The SHA-256 hash of a file's bytes or of a state of the books: `sha256:` and 64 lower-case hexadecimal digits. The
/// bytes of a file are stored outside the events, in any store addressed by this hash.
pub type ContentHash = Sha256Hash;

pub use asset::{Asset, AssetFields, AssetId, AssetProblem, AssetState, Depreciation, Disposal};
pub use balance::{BalanceError, Balances};
pub use booking::{AccountId, Basis, Booking, BookingError, Exchange, Posting};
pub use books::{
    BooksId, BooksProblem, Closing, ClosingProblem, Transaction, TransactionId, TransactionProblem, review_transactions,
};
pub use capital::{CapitalAccount, CapitalAccounts, Liability, capital_account_fields};
pub use chart::{Account, AccountKind, Chart, ChartError, ChartTranslation, TranslationError};
pub use date::Date;
pub use decimal::Decimal;
pub use document::{Document, DocumentId, DocumentKind, Original};
pub use event::{
    AccountProblem, BookingProblem, DocumentProblem, Event, EventSet, MatchBy, PartyMatch, PartyProblem, Payload,
};
pub use filing::{
    AdapterError, Derivation, Filer, Filing, FilingId, FilingKind, FilingProblem, FilingState, Receipt, ReportContent,
    Submission, SubmissionError, SubmissionState, SubmissionStatus,
};
pub use income_tax::{IncomeTax, IncomeTaxFacts, income_tax_tariff, solidarity_surcharge};
pub use invoice::{
    AllowanceCharge, Classification, CreditTransfer, Delivery, DirectDebit, Endpoint, Identifier, InvoiceContact,
    InvoiceData, InvoiceLine, InvoiceNote, InvoiceParty, InvoiceReferences, InvoiceSide, InvoiceTotals, ItemAttribute,
    Payment, PaymentCard, Period, PostalAddress, PrecedingInvoice, ProposalAccounts, ProposalError, SupportingDocument,
    ThirdPartyPayment, VatBreakdown, VatCategory, de_tax_code, propose_booking,
};
pub use law::{LawValue, LawValues};
pub use money::{Currency, CurrencyDefinition, CurrencyTable, DefinitionError, FixedRate, Money, Withdrawn};
pub use names::Names;
pub use object::from_root;
pub use party::{
    BankAccount, Configuration, Contact, Country, Invoicing, Organisation, PartyId, Person, RegimeCode, Region,
    Registration, Relation, RelationKind, ReturnPeriod, Role, RoleKind, Series, Shares, TaxId, VatBasis, VatScheme,
};
pub use profit_tax::{
    GroupRole, Holding, ProfitTax, ProfitTaxError, ProfitTaxFacts, TaxSubject, TradeTax, corporation_tax_rate,
    minimum_multiplier,
};
pub use report::{
    CustomerProblem, HgbSize, MappingStatus, ReportMapping, TaxRule, Terms, VatAccounts, VatSettlement, hgb_shortened,
};
pub use statement::{
    Counterparty, EntryDetail, EntryReference, ReadError, ReadStatement, StatementAccount, StatementData,
    StatementEntry, StatementProblem, read_statements,
};
pub use tax::{TaxCode, TaxCodeDefinition, TaxDirection, TaxTable};

/// A value in the protocol that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// A decimal number not in its one form, or with more than [`Decimal::MAX_SCALE`] places.
    #[error("not a decimal number: {0:?}")]
    Decimal(String),
    /// A currency code that is neither three upper-case letters (ISO 4217) nor `x-` and a name.
    #[error("not a currency code: {0:?}")]
    Currency(String),
    /// A date that is not a valid `YYYY-MM-DD`.
    #[error("not a date: {0:?}")]
    Date(String),
    /// A month that is not a valid `YYYY-MM`.
    #[error("not a month: {0:?}")]
    Month(String),
    /// An account identity that is not a UUID in lower case (`8-4-4-4-12` hexadecimal digits).
    #[error("not an account id: {0:?}")]
    Account(String),
    /// A document identity that is not a UUID in lower case.
    #[error("not a document id: {0:?}")]
    Document(String),
    /// An asset identity that is not a UUID in lower case.
    #[error("not an asset id: {0:?}")]
    Asset(String),
    /// A party identity that is not a UUID in lower case.
    #[error("not a party id: {0:?}")]
    Party(String),
    /// A country that is not two upper-case letters (ISO 3166-1 alpha-2).
    #[error("not a country code: {0:?}")]
    Country(String),
    /// A region that is not a country, `-` and one to three upper-case letters or digits (ISO 3166-2).
    #[error("not a region code: {0:?}")]
    Region(String),
    /// A tax code that is not a country in lower case, `-` and a name.
    #[error("not a tax code: {0:?}")]
    TaxCode(String),
    /// A filing identity that is not a UUID in lower case.
    #[error("not a filing id: {0:?}")]
    Filing(String),
    /// An identity of a set of books that is not a UUID in lower case.
    #[error("not a books id: {0:?}")]
    Books(String),
    /// A transaction identity that is not a UUID in lower case.
    #[error("not a transaction id: {0:?}")]
    Transaction(String),
    /// A code of a configuration that is not a country in lower case, `-` and a name.
    #[error("not a configuration code: {0:?}")]
    RegimeCode(String),
    /// An employment identity that is not a UUID in lower case.
    #[error("not an employment id: {0:?}")]
    Employment(String),
    /// A payslip identity that is not a UUID in lower case.
    #[error("not a payslip id: {0:?}")]
    Payslip(String),
}
