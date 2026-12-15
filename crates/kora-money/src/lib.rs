//! Exact 128-bit Fixed-Point Decimal, ISO-4217 Money, and Double-Entry Ledger Engine for Kora.
//! Zero floating-point arithmetic (`f32`/`f64`) anywhere in financial calculations.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundingMode {
    /// IEEE 754 Banker's Rounding (round half to nearest even digit).
    HalfEven,
    /// Commercial rounding (round half away from zero).
    HalfUp,
    /// Truncate toward zero.
    Truncate,
}

/// Exact base-10 fixed-point number stored as `mantissa * 10^(-scale)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decimal {
    mantissa: i128,
    scale: u8,
}

impl Decimal {
    pub const MAX_SCALE: u8 = 18;

    pub fn new(mantissa: i128, scale: u8) -> Result<Self, String> {
        if scale > Self::MAX_SCALE {
            return Err(format!(
                "decimal scale {scale} exceeds max {}",
                Self::MAX_SCALE
            ));
        }
        Ok(Self { mantissa, scale })
    }

    pub fn zero(scale: u8) -> Self {
        Self {
            mantissa: 0,
            scale: scale.min(Self::MAX_SCALE),
        }
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        let s = input.trim();
        if s.is_empty() {
            return Err("empty decimal string".to_string());
        }
        let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = s.strip_prefix('+') {
            (false, r)
        } else {
            (false, s)
        };

        let parts: Vec<&str> = rest.split('.').collect();
        if parts.len() > 2 {
            return Err(format!("invalid decimal format: '{input}'"));
        }
        let int_part = parts[0];
        let frac_part = if parts.len() == 2 { parts[1] } else { "" };
        if int_part.is_empty() && frac_part.is_empty() {
            return Err(format!("invalid decimal format: '{input}'"));
        }
        if !int_part.chars().all(|c| c.is_ascii_digit())
            || !frac_part.chars().all(|c| c.is_ascii_digit())
        {
            return Err(format!("non-digit in decimal: '{input}'"));
        }
        let scale =
            u8::try_from(frac_part.len()).map_err(|_| "decimal scale overflow".to_string())?;
        if scale > Self::MAX_SCALE {
            return Err(format!(
                "decimal scale {scale} exceeds max {}",
                Self::MAX_SCALE
            ));
        }
        let combined = format!("{int_part}{frac_part}");
        let unsigned = combined
            .parse::<i128>()
            .map_err(|e| format!("decimal overflow: {e}"))?;
        let mantissa = if neg { -unsigned } else { unsigned };
        Ok(Self { mantissa, scale })
    }

    pub fn mantissa(&self) -> i128 {
        self.mantissa
    }

    pub fn scale(&self) -> u8 {
        self.scale
    }

    pub fn rescale(&self, target_scale: u8, mode: RoundingMode) -> Result<Self, String> {
        if target_scale > Self::MAX_SCALE {
            return Err(format!("target scale {target_scale} exceeds max"));
        }
        if target_scale == self.scale {
            return Ok(*self);
        }
        if target_scale > self.scale {
            let factor = 10i128.pow((target_scale - self.scale) as u32);
            let m = self
                .mantissa
                .checked_mul(factor)
                .ok_or_else(|| "decimal rescale overflow".to_string())?;
            return Ok(Self {
                mantissa: m,
                scale: target_scale,
            });
        }
        let diff = (self.scale - target_scale) as u32;
        let divisor = 10i128.pow(diff);
        let q = self.mantissa / divisor;
        let r = self.mantissa % divisor;
        let abs_r = r.abs();
        let half = divisor / 2;
        let sign = if self.mantissa < 0 { -1 } else { 1 };

        let adjusted = match mode {
            RoundingMode::Truncate => q,
            RoundingMode::HalfUp => {
                if abs_r >= half && abs_r > 0 {
                    q + sign
                } else {
                    q
                }
            }
            RoundingMode::HalfEven => {
                if abs_r > half || (abs_r == half && abs_r > 0 && q.abs() % 2 == 1) {
                    q + sign
                } else {
                    q
                }
            }
        };
        Ok(Self {
            mantissa: adjusted,
            scale: target_scale,
        })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, String> {
        let s = self.scale.max(rhs.scale);
        let a = self.rescale(s, RoundingMode::Truncate)?;
        let b = rhs.rescale(s, RoundingMode::Truncate)?;
        let m = a
            .mantissa
            .checked_add(b.mantissa)
            .ok_or_else(|| "decimal addition overflow".to_string())?;
        Ok(Self {
            mantissa: m,
            scale: s,
        })
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, String> {
        let s = self.scale.max(rhs.scale);
        let a = self.rescale(s, RoundingMode::Truncate)?;
        let b = rhs.rescale(s, RoundingMode::Truncate)?;
        let m = a
            .mantissa
            .checked_sub(b.mantissa)
            .ok_or_else(|| "decimal subtraction overflow".to_string())?;
        Ok(Self {
            mantissa: m,
            scale: s,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, String> {
        let m = self
            .mantissa
            .checked_mul(rhs.mantissa)
            .ok_or_else(|| "decimal multiplication overflow".to_string())?;
        let scale = self
            .scale
            .checked_add(rhs.scale)
            .ok_or_else(|| "decimal scale overflow".to_string())?;
        if scale > Self::MAX_SCALE {
            return Err("decimal multiplication scale exceeds 18".to_string());
        }
        Ok(Self { mantissa: m, scale })
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.scale == 0 {
            return write!(f, "{}", self.mantissa);
        }
        let neg = self.mantissa < 0;
        let abs = self.mantissa.unsigned_abs();
        let divisor = 10u128.pow(self.scale as u32);
        let int_part = abs / divisor;
        let frac_part = abs % divisor;
        if neg {
            write!(f, "-")?;
        }
        write!(
            f,
            "{int_part}.{frac_part:0width$}",
            width = self.scale as usize
        )
    }
}

/// ISO-4217 currency with standard minor-unit exponent.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Currency {
    pub code: String,
    pub minor_units: u8,
}

impl Currency {
    pub fn from_code(code: &str) -> Result<Self, String> {
        let upper = code.trim().to_ascii_uppercase();
        if upper.len() != 3 || !upper.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(format!("invalid ISO-4217 currency code: '{code}'"));
        }
        let minor_units = match upper.as_str() {
            "JPY" | "KRW" | "VND" | "CLP" => 0,
            "KWD" | "BHD" | "OMR" | "JOD" | "TND" => 3,
            _ => 2,
        };
        Ok(Self {
            code: upper,
            minor_units,
        })
    }

    pub fn usd() -> Self {
        Self::from_code("USD").unwrap()
    }
    pub fn eur() -> Self {
        Self::from_code("EUR").unwrap()
    }
    pub fn jpy() -> Self {
        Self::from_code("JPY").unwrap()
    }
    pub fn kwd() -> Self {
        Self::from_code("KWD").unwrap()
    }
}

/// Exact currency-tagged monetary amount stored in integer minor units (cents/fils/yen).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    pub minor_amount: i128,
    pub currency: Currency,
}

impl Money {
    pub fn from_minor(minor_amount: i128, currency: Currency) -> Self {
        Self {
            minor_amount,
            currency,
        }
    }

    pub fn from_major_str(amount: &str, currency: Currency) -> Result<Self, String> {
        let dec = Decimal::parse(amount)?.rescale(currency.minor_units, RoundingMode::HalfEven)?;
        Ok(Self {
            minor_amount: dec.mantissa(),
            currency,
        })
    }

    pub fn to_decimal(&self) -> Decimal {
        Decimal {
            mantissa: self.minor_amount,
            scale: self.currency.minor_units,
        }
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, String> {
        if self.currency != other.currency {
            return Err(format!(
                "currency mismatch: cannot add {} and {}",
                self.currency.code, other.currency.code
            ));
        }
        let sum = self
            .minor_amount
            .checked_add(other.minor_amount)
            .ok_or_else(|| "money addition overflow".to_string())?;
        Ok(Self::from_minor(sum, self.currency.clone()))
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, String> {
        if self.currency != other.currency {
            return Err(format!(
                "currency mismatch: cannot subtract {} and {}",
                self.currency.code, other.currency.code
            ));
        }
        let diff = self
            .minor_amount
            .checked_sub(other.minor_amount)
            .ok_or_else(|| "money subtraction overflow".to_string())?;
        Ok(Self::from_minor(diff, self.currency.clone()))
    }

    /// Computes basis points (e.g. `1500` = 15.00% VAT) using Banker's Rounding.
    pub fn percentage_bps(&self, basis_points: i128, mode: RoundingMode) -> Result<Self, String> {
        let raw = self
            .minor_amount
            .checked_mul(basis_points)
            .ok_or_else(|| "percentage overflow".to_string())?;
        let dec = Decimal::new(raw, 4)?.rescale(0, mode)?;
        Ok(Self::from_minor(dec.mantissa(), self.currency.clone()))
    }

    /// Allocates money across integer `ratios` without losing or creating a single minor unit.
    pub fn allocate(&self, ratios: &[u64]) -> Result<Vec<Self>, String> {
        if ratios.is_empty() {
            return Err("allocation ratios cannot be empty".to_string());
        }
        let total_ratio: i128 = ratios.iter().map(|&r| r as i128).sum();
        if total_ratio <= 0 {
            return Err("sum of allocation ratios must be > 0".to_string());
        }
        let mut shares = Vec::with_capacity(ratios.len());
        let mut remainder = self.minor_amount;
        for &r in ratios {
            let share = (self.minor_amount * (r as i128)) / total_ratio;
            shares.push(share);
            remainder -= share;
        }
        let step = if remainder >= 0 { 1 } else { -1 };
        let mut idx = 0;
        while remainder != 0 {
            shares[idx] += step;
            remainder -= step;
            idx = (idx + 1) % shares.len();
        }
        Ok(shares
            .into_iter()
            .map(|amt| Self::from_minor(amt, self.currency.clone()))
            .collect())
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.currency.code, self.to_decimal())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntrySide {
    Debit,
    Credit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub account_id: String,
    pub side: EntrySide,
    pub amount: Money,
}

/// Double-entry bookkeeping journal transaction that enforces zero-sum balance per currency.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JournalTransaction {
    pub reference: String,
    pub entries: Vec<LedgerEntry>,
}

impl JournalTransaction {
    pub fn new(reference: impl Into<String>) -> Self {
        Self {
            reference: reference.into(),
            entries: Vec::new(),
        }
    }

    pub fn add_entry(
        mut self,
        account_id: impl Into<String>,
        side: EntrySide,
        amount: Money,
    ) -> Self {
        self.entries.push(LedgerEntry {
            account_id: account_id.into(),
            side,
            amount,
        });
        self
    }

    /// Verifies that every entry is positive and debits == credits for every currency.
    pub fn validate(&self) -> Result<(), String> {
        if self.entries.len() < 2 {
            return Err("journal transaction requires at least 2 entries".to_string());
        }
        let mut net_by_currency: BTreeMap<String, i128> = BTreeMap::new();
        for entry in &self.entries {
            if entry.amount.minor_amount <= 0 {
                return Err(format!(
                    "ledger entry for '{}' must be positive",
                    entry.account_id
                ));
            }
            let signed = match entry.side {
                EntrySide::Debit => entry.amount.minor_amount,
                EntrySide::Credit => -entry.amount.minor_amount,
            };
            *net_by_currency
                .entry(entry.amount.currency.code.clone())
                .or_insert(0) += signed;
        }
        for (ccy, net) in net_by_currency {
            if net != 0 {
                return Err(format!(
                    "unbalanced journal '{}': currency {} has net imbalance of {} minor units",
                    self.reference, ccy, net
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_eliminates_float_drift_and_bankers_rounds() {
        let a = Decimal::parse("0.1").unwrap();
        let b = Decimal::parse("0.2").unwrap();
        assert_eq!(a.checked_add(b).unwrap().to_string(), "0.3");

        assert_eq!(
            Decimal::parse("2.5")
                .unwrap()
                .rescale(0, RoundingMode::HalfEven)
                .unwrap()
                .to_string(),
            "2"
        );
        assert_eq!(
            Decimal::parse("3.5")
                .unwrap()
                .rescale(0, RoundingMode::HalfEven)
                .unwrap()
                .to_string(),
            "4"
        );
    }

    #[test]
    fn money_penny_allocation_and_currency_safety() {
        let total = Money::from_major_str("100.00", Currency::usd()).unwrap();
        let split = total.allocate(&[1, 1, 1]).unwrap();
        assert_eq!(split[0].minor_amount, 3334);
        assert_eq!(split[1].minor_amount, 3333);
        assert_eq!(split[2].minor_amount, 3333);
        let sum: i128 = split.iter().map(|m| m.minor_amount).sum();
        assert_eq!(sum, 10_000);

        let eur = Money::from_major_str("10.00", Currency::eur()).unwrap();
        assert!(total.checked_add(&eur).is_err());

        let vat = total.percentage_bps(1500, RoundingMode::HalfEven).unwrap();
        assert_eq!(vat.to_string(), "USD 15.00");
    }

    #[test]
    fn double_entry_ledger_enforces_balance() {
        let usd = Currency::usd();
        let ok_tx = JournalTransaction::new("inv-1001")
            .add_entry(
                "cash",
                EntrySide::Debit,
                Money::from_minor(11500, usd.clone()),
            )
            .add_entry(
                "revenue",
                EntrySide::Credit,
                Money::from_minor(10000, usd.clone()),
            )
            .add_entry(
                "tax_payable",
                EntrySide::Credit,
                Money::from_minor(1500, usd.clone()),
            );
        assert!(ok_tx.validate().is_ok());

        let bad_tx = JournalTransaction::new("inv-bad")
            .add_entry(
                "cash",
                EntrySide::Debit,
                Money::from_minor(11500, usd.clone()),
            )
            .add_entry("revenue", EntrySide::Credit, Money::from_minor(10000, usd));
        assert!(bad_tx.validate().is_err());
    }
}
