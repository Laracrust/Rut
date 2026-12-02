//! Well-known RUTs fixed by the SII for testing and tax reporting.

use crate::rut::Rut;

/// A fixed, well-known RUT reserved by the SII (Chilean IRS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StaticRut {
    /// "Empresa Ficticia Ltda" corporate receiver (`"77.777.777-7"`) from SII XML schema examples
    /// for B2B invoices (Tipo 33) and credit/debit note validation suites (Tipo 56, Tipo 61).
    TestCorporateReceiver,
    /// Secondary "Empresa Ficticia Ltda" corporate receiver (`"88.888.888-8"`) from SII suites.
    TestCorporateReceiverSecondary,
    /// "Consumidor Final" (`"66.666.666-6"`) for invoices to anonymous local consumers.
    GenericConsumer,
    /// "Receptor extranjero" (`"55.555.555-5"`) for exports to entities without a Chilean RUT.
    ForeignEntity,
    /// "Inversion extranjera" / "RUN de visado" (`"44.444.444-4"`) for foreign income attribution
    /// and foreign workers under visa processing.
    ForeignInvestor,
    /// "Plataforma Digital" (`"44.444.447-9"`) for digital creators monetizing anonymous subscribers.
    DigitalContentMonetization,
    /// "Servicio de Impuestos Internos" (`"60.803.000-K"`), the Chilean Internal Revenue Service.
    TaxAuthority,
    /// "Tesoreria General de la Republica" (`"60.805.000-0"`), the Chilean General Treasury.
    NationalTreasury,
    /// "Subsecretaria de Hacienda" (`"60.801.000-9"`), the Undersecretariat of Finance.
    FinanceUndersecretariat,
    /// "Servicio de Registro Civil e Identificacion" (`"61.002.000-3"`), the Civil Registry Service.
    CivilRegistry,
    /// "Direccion de Presupuestos" (`"60.802.000-4"`), the Budget Directorate (DIPRES).
    BudgetOffice,
    /// "Servicio Nacional de Aduanas" (`"60.804.000-5"`), the National Customs Service.
    CustomsService,
}

impl StaticRut {
    /// Returns the fixed strict-format RUT string, such as `"60.803.000-K"`.
    #[must_use]
    pub fn value(&self) -> &'static str {
        match self {
            Self::TestCorporateReceiver => "77.777.777-7",
            Self::TestCorporateReceiverSecondary => "88.888.888-8",
            Self::GenericConsumer => "66.666.666-6",
            Self::ForeignEntity => "55.555.555-5",
            Self::ForeignInvestor => "44.444.444-4",
            Self::DigitalContentMonetization => "44.444.447-9",
            Self::TaxAuthority => "60.803.000-K",
            Self::NationalTreasury => "60.805.000-0",
            Self::FinanceUndersecretariat => "60.801.000-9",
            Self::CivilRegistry => "61.002.000-3",
            Self::BudgetOffice => "60.802.000-4",
            Self::CustomsService => "60.804.000-5",
        }
    }

    /// Builds the [`Rut`] value for this reserved SII entry.
    ///
    /// Constructs directly with [`Rut::new`] without parsing [`Self::value`], while still applying
    /// [`crate::globals::is_uppercase`] normalization so [`Self::TaxAuthority`] yields `"k"` when
    /// uppercase mode is disabled.
    #[must_use]
    pub fn to_rut(&self) -> Rut {
        match self {
            Self::TestCorporateReceiver => Rut::new(77_777_777, '7'),
            Self::TestCorporateReceiverSecondary => Rut::new(88_888_888, '8'),
            Self::GenericConsumer => Rut::new(66_666_666, '6'),
            Self::ForeignEntity => Rut::new(55_555_555, '5'),
            Self::ForeignInvestor => Rut::new(44_444_444, '4'),
            Self::DigitalContentMonetization => Rut::new(44_444_447, '9'),
            Self::TaxAuthority => Rut::new(60_803_000, 'K'),
            Self::NationalTreasury => Rut::new(60_805_000, '0'),
            Self::FinanceUndersecretariat => Rut::new(60_801_000, '9'),
            Self::CivilRegistry => Rut::new(61_002_000, '3'),
            Self::BudgetOffice => Rut::new(60_802_000, '4'),
            Self::CustomsService => Rut::new(60_804_000, '5'),
        }
    }
}
