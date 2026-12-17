use std::sync::{Mutex, MutexGuard, PoisonError};

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, ArrayRef};

use super::*;

/// simplerand is one generator for the process, and tests run in threads: those that need its values run one at a time.
fn simplerand() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn strings(values: &ArrayRef) -> Vec<String> {
    let values = values.as_string::<i32>();
    assert_eq!(values.null_count(), 0);
    values.iter().map(|value| value.unwrap().to_owned()).collect()
}

fn generate<G: Generator>(rows: usize, seed: u64) -> ArrayRef {
    let values = G::generate(rows, &mut Random::seeded(seed));
    assert_eq!(values.len(), rows);
    assert_eq!(values.data_type(), &G::TYPE);
    values
}

#[test]
fn the_same_state_generates_the_same_values() {
    let _lock = simplerand();
    let names = |seed| strings(&generate::<NameFull>(100, seed));
    assert_eq!(names(1), names(1));
    assert_ne!(names(1), names(2));
}

#[test]
fn evaluators_do_not_change_the_values_of_each_other() {
    let _lock = simplerand();
    let mut alone = Random::seeded(1);
    let alone: Vec<_> = (0..3)
        .map(|_| strings(&ContactEmail::generate(10, &mut alone)))
        .collect();
    // Each batch continues where the last one of the evaluator ended
    assert_ne!(alone[0], alone[1]);
    let (mut first, mut second) = (Random::seeded(1), Random::seeded(2));
    let mut interleaved = Vec::new();
    for _ in 0..3 {
        interleaved.push(strings(&ContactEmail::generate(10, &mut first)));
        ContactEmail::generate(10, &mut second);
    }
    assert_eq!(interleaved, alone);
}

#[test]
fn values_have_the_formats_of_fakeit() {
    let _lock = simplerand();
    for email in strings(&generate::<ContactEmail>(100, 3)) {
        let (user, domain) = email.split_once('@').unwrap();
        assert!(!user.is_empty() && domain.contains('.'), "{email}");
        assert_eq!(email, email.to_lowercase());
    }
    for address in strings(&generate::<InternetIpv4Address>(100, 3)) {
        let parts: Vec<u8> = address.split('.').map(|part| part.parse().unwrap()).collect();
        assert!(
            parts.len() == 4 && parts.iter().all(|part| (2..=253).contains(part)),
            "{address}"
        );
    }
    for uuid in strings(&generate::<UuidV4>(100, 3)) {
        assert_eq!(uuid.len(), 36);
        assert_eq!(&uuid[14..15], "4");
    }
    for rgb in strings(&generate::<ColorRgb>(100, 3)) {
        let parts = rgb.strip_prefix('[').and_then(|rgb| rgb.strip_suffix(']')).unwrap();
        assert!(parts.split(", ").all(|part| part.parse::<u8>().is_ok()), "{rgb}");
    }
    for price in strings(&generate::<CurrencyPrice>(100, 3)) {
        let (_, cents) = price.split_once('.').unwrap();
        assert_eq!(cents.len(), 2, "{price}");
    }
    for date in strings(&generate::<DatetimeDate>(100, 3)) {
        assert!(
            date.starts_with("DateTime { secs: ") && date.contains(", nsecs: "),
            "{date}"
        );
    }
    let codes = generate::<StatusCodeGeneral>(100, 3);
    assert!(
        codes
            .as_primitive::<Int64Type>()
            .values()
            .iter()
            .all(|code| (100..600).contains(code))
    );
    let latitudes = generate::<AddressLatitude>(100, 3);
    assert!(
        latitudes
            .as_primitive::<Float64Type>()
            .values()
            .iter()
            .all(|value| value.abs() <= 90.0)
    );
}

#[test]
fn booleans_are_true_and_false() {
    let values = generate::<Bool>(100, 4);
    let values = values.as_boolean();
    assert!(values.true_count() > 0 && values.false_count() > 0);
}

#[test]
fn coordinates_keep_to_bounds_around_zero() {
    let _lock = simplerand();
    for _ in 0..1000 {
        let value = coordinate::<Latitude>(-20.0, 20.0).unwrap();
        assert!((-20.0..=20.0).contains(&value), "{value}");
    }
}

#[test]
fn bounds_less_than_one_degree_apart_are_an_error() {
    let _lock = simplerand();
    let error = coordinate::<Latitude>(10.0, 10.5).unwrap_err();
    assert!(error.to_string().contains("less than 1 degree apart"), "{error}");
    assert!(coordinate::<Longitude>(-50.0, -50.0).is_err());
    // fakeit ignores bounds that it does not take
    assert!(coordinate::<Latitude>(10.0, 5.0).is_ok());
    assert!(coordinate::<Latitude>(100.0, 100.5).is_ok());
    assert!(coordinate::<Longitude>(f64::NAN, 1.0).is_ok());
}
