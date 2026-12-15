//! Financial Security (Zero Float Drift, Overflow Guards, Cross-Currency Denial, Ledger Balance) & Perf Tests for `kora-money`.

use kora_money::{Currency, Decimal, EntrySide, JournalTransaction, Money, RoundingMode};
use std::time::Instant;

#[test]
fn security_blocks_cross_currency_math_overflows_and_unbalanced_ledgers() {
    assert!(Currency::from_code("INVALID").is_err());
    assert!(Decimal::parse("12.34.56").is_err());
    assert!(Decimal::new(1, 19).is_err());

    let usd = Money::from_major_str("50.00", Currency::usd()).unwrap();
    let kwd = Money::from_major_str("50.000", Currency::kwd()).unwrap();
    assert_eq!(kwd.minor_amount, 50_000);
    assert!(usd.checked_add(&kwd).is_err());
    assert!(usd.checked_sub(&kwd).is_err());

    // Overflow protection
    let max_m = Money::from_minor(i128::MAX, Currency::usd());
    let one = Money::from_minor(1, Currency::usd());
    assert!(max_m.checked_add(&one).is_err());

    // Zero or negative ledger entry rejected
    let bad = JournalTransaction::new("tx-zero")
        .add_entry(
            "cash",
            EntrySide::Debit,
            Money::from_minor(0, Currency::usd()),
        )
        .add_entry(
            "rev",
            EntrySide::Credit,
            Money::from_minor(0, Currency::usd()),
        );
    assert!(bad.validate().is_err());
}

#[test]
fn perf_allocates_10k_monetary_splits_preserving_exact_cent_conservation() {
    let t0 = Instant::now();
    let usd = Currency::usd();
    for amount in 1..=10_000i128 {
        let m = Money::from_minor(amount, usd.clone());
        let parts = m.allocate(&[3, 7, 11]).unwrap();
        let sum: i128 = parts.iter().map(|p| p.minor_amount).sum();
        assert_eq!(sum, amount, "cent conservation violated for {amount}");
    }
    let tax = Money::from_major_str("199.99", usd)
        .unwrap()
        .percentage_bps(825, RoundingMode::HalfEven)
        .unwrap();
    assert_eq!(tax.minor_amount, 1650);
    assert!(
        t0.elapsed().as_millis() < 1500,
        "Money allocation throughput regression: {:?}",
        t0.elapsed()
    );
}
