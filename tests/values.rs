//! The functions of the compiled extension on `dbdcx-driver`: every one of the manifest, with the row counts of their
//! batches, their types and the formats of fakeit. The values are random, so the tests check what they look like.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, ArrayRef, Float64Array, RecordBatch, RecordBatchOptions, StringArray};
use dbdcx::arrow_ipc::writer::StreamWriter;
use dbdcx::arrow_schema::{DataType, Field, Schema};
use dbdcx_driver::{Argument, Call, Extension, Kind, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("FAKEIT_WASM").expect("FAKEIT_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// The functions of the manifest with their result types.
fn functions() -> Vec<(String, String)> {
    let mut functions = Vec::new();
    let mut name = None;
    for line in include_str!("../dbdcx.yaml").lines() {
        if let Some(function) = line.strip_prefix("  - name: ") {
            name = Some(function.to_owned());
        } else if let Some(returns) = line.strip_prefix("    returns: ") {
            functions.push((name.take().unwrap(), returns.to_owned()));
        }
    }
    functions
}

/// An Arrow stream with a batch of these columns for each row count.
fn input(columns: &[(&str, ArrayRef)], rows: &[usize]) -> Vec<u8> {
    let fields = columns
        .iter()
        .map(|(name, column)| Field::new(*name, column.data_type().clone(), true));
    let schema = Arc::new(Schema::new(fields.collect::<Vec<_>>()));
    let mut stream = Vec::new();
    let mut writer = StreamWriter::try_new(&mut stream, &schema).unwrap();
    let mut first = 0;
    for &rows in rows {
        let values = columns.iter().map(|(_, column)| column.slice(first, rows)).collect();
        // A batch without columns has its row count
        let options = RecordBatchOptions::new().with_row_count(Some(rows));
        writer
            .write(&RecordBatch::try_new_with_options(schema.clone(), values, &options).unwrap())
            .unwrap();
        first += rows;
    }
    writer.finish().unwrap();
    drop(writer);
    stream
}

/// The results of a call with these arguments, a batch for each batch of the input, in any order.
fn call(function: &str, arguments: Vec<Argument>, parallelism: usize) -> Result<Vec<ArrayRef>> {
    let mut call = Call::new(Kind::Scalar, function);
    call.arguments = arguments;
    call.parallelism = parallelism;
    let output = EXTENSION.run(&call, &())?;
    let batches = output.batches()?;
    Ok(batches.iter().map(|batch| batch.column(0).clone()).collect())
}

/// The values of a function without arguments for batches of these row counts.
fn generate(function: &str, rows: &[usize], parallelism: usize) -> Vec<ArrayRef> {
    let results = call(function, vec![Argument::Input(input(&[], rows))], parallelism).unwrap();
    let mut counts: Vec<_> = results.iter().map(|values| values.len()).collect();
    let mut expected = rows.to_vec();
    counts.sort_unstable();
    expected.sort_unstable();
    assert_eq!(counts, expected, "the rows of the batches of {function}");
    results
}

fn strings(function: &str, rows: usize) -> Vec<String> {
    let values = generate(function, &[rows], 1);
    let values = values[0].as_string::<i32>();
    assert_eq!(values.null_count(), 0, "{function}");
    values.iter().map(|value| value.unwrap().to_owned()).collect()
}

fn numbers(values: &ArrayRef) -> Vec<Option<f64>> {
    values.as_primitive::<Float64Type>().iter().collect()
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether the last digit is the check digit of the others after Luhn.
fn is_luhn(number: &str) -> bool {
    let digits = number.bytes().rev().map(|byte| u32::from(byte - b'0'));
    let sum: u32 = digits
        .enumerate()
        .map(|(position, digit)| match position % 2 {
            0 => digit,
            _ => (2 * digit) / 10 + (2 * digit) % 10,
        })
        .sum();
    sum.is_multiple_of(10)
}

#[test]
fn every_function_returns_a_value_of_its_type_for_every_row() {
    let functions = functions();
    assert_eq!(functions.len(), 120);
    for (function, returns) in functions {
        if function.ends_with("_in_range") {
            continue;
        }
        let results = generate(&function, &[1, 100, 2048], 2);
        let data_type = match returns.as_str() {
            "varchar" => DataType::Utf8,
            "double" => DataType::Float64,
            "bigint" => DataType::Int64,
            "bool" => DataType::Boolean,
            other => panic!("{function} returns {other}"),
        };
        for values in results {
            assert_eq!(values.data_type(), &data_type, "{function}");
            assert_eq!(values.null_count(), 0, "{function}");
            if data_type == DataType::Utf8 {
                assert!(
                    values.as_string::<i32>().iter().all(|value| !value.unwrap().is_empty()),
                    "{function}"
                );
            }
        }
    }
}

#[test]
fn functions_without_arguments_take_none() {
    let input = input(&[("x", Arc::new(Float64Array::from(vec![1.0])))], &[1]);
    let error = call("fakeit_name_full", vec![Argument::Input(input)], 1).unwrap_err();
    assert!(error.0.contains("fakeit_name_full takes 0 arguments"), "{}", error.0);
}

#[test]
fn every_evaluator_has_its_own_random_state() {
    // Workers on instances that start at the same time: simplerand would seed all of them with the same time
    let batches = generate("fakeit_contact_email", &[500; 8], 8);
    let distinct: HashSet<Vec<Option<&str>>> = batches
        .iter()
        .map(|batch| batch.as_string::<i32>().iter().collect())
        .collect();
    assert_eq!(distinct.len(), 8, "batches with the same emails");
    let uuids = generate("fakeit_uuid_v4", &[1000; 4], 4);
    let uuids: HashSet<_> = uuids.iter().flat_map(|batch| batch.as_string::<i32>().iter()).collect();
    assert_eq!(uuids.len(), 4000);
    // And calls
    assert_ne!(strings("fakeit_name_full", 100), strings("fakeit_name_full", 100));
}

#[test]
fn values_have_the_formats_of_fakeit() {
    for email in strings("fakeit_contact_email", 200) {
        let (user, domain) = email.split_once('@').expect("an email");
        assert!(
            !user.is_empty() && domain.contains('.') && email == email.to_lowercase(),
            "{email}"
        );
    }
    for phone in strings("fakeit_contact_phone", 200) {
        assert!(phone.len() == 10 && digits(&phone), "{phone}");
    }
    for zip in strings("fakeit_address_zip", 200) {
        assert!(zip.len() == 5 && digits(&zip), "{zip}");
    }
    for address in strings("fakeit_internet_ipv4_address", 200) {
        let parts: Vec<u8> = address.split('.').map(|part| part.parse().unwrap()).collect();
        assert!(
            parts.len() == 4 && parts.iter().all(|part| (2..=253).contains(part)),
            "{address}"
        );
    }
    for address in strings("fakeit_internet_ipv6_address", 200) {
        let parts: Vec<_> = address.split(':').collect();
        assert!(parts.len() == 8 && address.starts_with("2001:cafe:"), "{address}");
        assert!(
            parts.iter().all(|part| u16::from_str_radix(part, 16).is_ok()),
            "{address}"
        );
    }
    for address in strings("fakeit_internet_mac_address", 200) {
        let parts: Vec<_> = address.split(':').collect();
        assert!(parts.len() == 6, "{address}");
        assert!(
            parts
                .iter()
                .all(|part| part.len() == 2 && u8::from_str_radix(part, 16).is_ok()),
            "{address}"
        );
        assert_eq!(address, address.to_uppercase());
    }
    for version in ["1", "4"] {
        for uuid in strings(&format!("fakeit_uuid_v{version}"), 200) {
            let groups: Vec<_> = uuid.split('-').map(str::len).collect();
            assert_eq!(groups, [8, 4, 4, 4, 12], "{uuid}");
            assert_eq!(&uuid[14..15], version, "{uuid}");
        }
    }
    for color in strings("fakeit_color_hex", 200) {
        assert!(
            color.len() == 7 && color.starts_with('#') && digits(&color[1..]),
            "{color}"
        );
    }
    for rgb in strings("fakeit_color_rgb", 200) {
        let parts = rgb
            .strip_prefix('[')
            .and_then(|rgb| rgb.strip_suffix(']'))
            .expect("[R, G, B]");
        let parts: Vec<u8> = parts.split(", ").map(|part| part.parse().unwrap()).collect();
        assert_eq!(parts.len(), 3, "{rgb}");
    }
    for price in strings("fakeit_currency_price", 200) {
        let (units, cents) = price.split_once('.').expect("a price");
        assert!(
            digits(units.trim_start_matches('-')) && cents.len() == 2 && digits(cents),
            "{price}"
        );
    }
    for (function, range) in [
        ("fakeit_datetime_month", 1..12),
        ("fakeit_datetime_day", 1..28),
        ("fakeit_datetime_week_day", 0..6),
        ("fakeit_datetime_hour", 0..23),
        ("fakeit_datetime_minute", 0..59),
        ("fakeit_datetime_second", 0..59),
        ("fakeit_datetime_year", 1980..2100),
        ("fakeit_datetime_nanosecond", 0..999_999_999),
    ] {
        for value in strings(function, 200) {
            assert!(range.contains(&value.parse::<i64>().unwrap()), "{function}: {value}");
        }
    }
    for date in strings("fakeit_datetime_date", 200) {
        let fields = date
            .strip_prefix("DateTime { secs: ")
            .and_then(|date| date.strip_suffix(" }"));
        let (secs, nsecs) = fields
            .and_then(|fields| fields.split_once(", nsecs: "))
            .expect("a DateTime");
        assert!(digits(secs) && digits(nsecs), "{date}");
    }
    for exp in strings("fakeit_payment_credit_card_exp", 200) {
        let (month, year) = exp.split_once('/').expect("MM/YY");
        assert!(
            month.len() == 2 && (1..=12).contains(&month.parse::<u8>().unwrap()) && digits(year),
            "{exp}"
        );
    }
    for cvv in strings("fakeit_payment_credit_card_cvv", 200) {
        assert!(cvv.len() == 3 && digits(&cvv), "{cvv}");
    }
    for number in strings("fakeit_payment_credit_card_number", 200) {
        assert!((13..=19).contains(&number.len()) && digits(&number), "{number}");
    }
    for number in strings("fakeit_payment_credit_card_luhn_number", 200) {
        // fakeit writes the check digit 0 as 10
        let luhn = match number.strip_suffix("10") {
            Some(payload) if number.len() == 17 => format!("{payload}0"),
            _ => number.clone(),
        };
        assert!(luhn.len() == 16 && digits(&luhn) && is_luhn(&luhn), "{number}");
    }
    for ssn in strings("fakeit_person_ssn", 200) {
        assert!(ssn.len() == 9 && digits(&ssn), "{ssn}");
    }
    let genders: HashSet<_> = strings("fakeit_person_gender", 200).into_iter().collect();
    assert_eq!(genders, HashSet::from(["male".to_owned(), "female".to_owned()]));
    for password in strings("fakeit_password_generate", 200) {
        assert_eq!(password.chars().count(), 17, "{password}");
    }
    for url in strings("fakeit_image_url", 10) {
        assert_eq!(url, "https://picsum.photos/640/480");
    }
    for sentence in strings("fakeit_hipster_sentence", 200) {
        assert!(
            sentence.split(' ').count() == 5 && sentence.ends_with('.'),
            "{sentence}"
        );
    }
    for sentence in strings("fakeit_words_sentence", 200) {
        assert!(
            sentence.split(' ').count() == 10 && sentence.ends_with('.'),
            "{sentence}"
        );
    }
    for paragraph in strings("fakeit_words_paragraph", 20) {
        assert_eq!(paragraph.split(' ').count(), 150, "{paragraph}");
    }
    for question in strings("fakeit_words_question", 200) {
        assert!(question.ends_with('?'), "{question}");
    }
    for number in strings("fakeit_address_street_number", 200) {
        assert!((3..=5).contains(&number.len()) && digits(&number), "{number}");
    }
    // fakeit draws 1 of 1 to 2: always with a prefix
    for street in strings("fakeit_address_street", 200) {
        let words: Vec<_> = street.split(' ').collect();
        assert!(words.len() == 4 && digits(words[0]), "{street}");
    }
    let prefixes: HashSet<_> = strings("fakeit_address_street_prefix", 200).into_iter().collect();
    assert!(prefixes.contains("North") && prefixes.len() <= 7, "{prefixes:?}");
    for suffix in strings("fakeit_address_street_suffix", 200) {
        assert!(suffix.bytes().all(|byte| byte.is_ascii_lowercase()), "{suffix}");
    }
    for name in strings("fakeit_address_street_name", 200) {
        assert!(name.starts_with(|c: char| c.is_ascii_uppercase()), "{name}");
    }
    for abbreviation in strings("fakeit_hacker_abbreviation", 200) {
        assert!(
            !abbreviation.contains(' ') && abbreviation == abbreviation.to_uppercase(),
            "{abbreviation}"
        );
    }
    for function in ["fakeit_hacker_adjective", "fakeit_hacker_noun", "fakeit_hacker_verb"] {
        let words: HashSet<_> = strings(function, 200).into_iter().collect();
        assert!(words.len() > 5, "{function}: {words:?}");
    }
    for verb in strings("fakeit_hacker_ingverb", 200) {
        assert!(verb.split(' ').next().unwrap().ends_with("ing"), "{verb}");
    }
    for token in strings("fakeit_user_agent_linux_platform_token", 200) {
        assert!(
            ["X11; Linux i686", "X11; Linux x86_64"].contains(&token.as_str()),
            "{token}"
        );
    }
    let mac = |token: &str| {
        let (processor, version) = token
            .strip_prefix("Macintosh; ")
            .and_then(|token| token.split_once(" Mac OS X 10_"))
            .expect("a token of macOS");
        let (minor, patch) = version.split_once('_').expect("10_minor_patch");
        ["Intel", "PPC", "U; Intel", "U; PPC"].contains(&processor)
            && (5..9).contains(&minor.parse::<u8>().unwrap())
            && (0..10).contains(&patch.parse::<u8>().unwrap())
    };
    for token in strings("fakeit_user_agent_mac_platform_token", 200) {
        assert!(mac(&token), "{token}");
    }
    for token in strings("fakeit_user_agent_windows_platform_token", 200) {
        assert!(token.starts_with("Windows "), "{token}");
    }
    // fakeit draws 1 or 2 of 1 to 3, never Windows, and the last bit of its generator alternates: the platform of the
    // next row is mostly the same
    for token in strings("fakeit_user_agent_random_platform", 200) {
        assert!(token.starts_with("X11; Linux ") || mac(&token), "{token}");
    }
    for ibu in strings("fakeit_beer_ibu", 200) {
        let value = ibu.strip_suffix(" IBU").expect("IBU");
        assert!(
            digits(value) && (10..100).contains(&value.parse::<u8>().unwrap()),
            "{ibu}"
        );
    }
    // A whole number divided by 1.16
    for (function, unit, range) in [("fakeit_beer_alcohol", " %", 2..10), ("fakeit_beer_blg", "°Blg", 5..20)] {
        for value in strings(function, 200) {
            let number = value.strip_suffix(unit).expect(unit).parse::<f64>().unwrap() * 1.164_534_3;
            let whole = number.round();
            assert!(
                (number - whole).abs() < 1e-4 && range.contains(&(whole as i64)),
                "{function}: {value}"
            );
        }
    }
    for function in ["fakeit_beer_hop", "fakeit_beer_yeast", "fakeit_beer_malt"] {
        let names: HashSet<_> = strings(function, 200).into_iter().collect();
        assert!(names.len() > 5, "{function}: {names:?}");
    }
    // The template of DuckDB's extension has no tags that fakeit knows
    for value in strings("fakeit_generator_generate", 10) {
        assert_eq!(value, " ");
    }
    let codes = generate("fakeit_status_code_general", &[500], 1);
    assert!(
        codes[0]
            .as_primitive::<Int64Type>()
            .values()
            .iter()
            .all(|code| (100..600).contains(code))
    );
    let latitudes = numbers(&generate("fakeit_address_latitude", &[500], 1)[0]);
    assert!(latitudes.iter().all(|value| value.unwrap().abs() <= 90.0));
    let longitudes = numbers(&generate("fakeit_address_longitude", &[500], 1)[0]);
    assert!(longitudes.iter().all(|value| value.unwrap().abs() <= 180.0));
}

#[test]
fn booleans_are_true_and_false() {
    let values = generate("fakeit_bool", &[1000], 1);
    let values = values[0].as_boolean();
    assert!(values.true_count() > 0 && values.false_count() > 0);
}

#[test]
fn coordinates_in_ranges_of_constants() {
    for function in ["fakeit_address_latitude_in_range", "fakeit_address_longitude_in_range"] {
        let input = Argument::Input(input(&[], &[2048, 2048, 904]));
        // An integer is a double as in SQL
        let arguments = vec![Argument::Integer(-20), Argument::Float(20.0), input];
        let results = call(function, arguments, 2).unwrap();
        assert_eq!(results.iter().map(|values| values.len()).sum::<usize>(), 5000);
        for values in &results {
            assert!(
                numbers(values)
                    .iter()
                    .all(|value| (-20.0..=20.0).contains(&value.unwrap())),
                "{function}"
            );
        }
    }
}

#[test]
fn coordinates_in_ranges_of_columns() {
    // Bounds of every row, from -1..1 to -50..50, around 0 as in DuckDB's tests: fakeit can leave others
    let min: Vec<_> = (0..5000).map(|i| -f64::from(i % 50) - 1.0).collect();
    let max: Vec<_> = min.iter().map(|min| -min).collect();
    let columns: [(&str, ArrayRef); 2] = [
        ("min", Arc::new(Float64Array::from(min.clone()))),
        ("max", Arc::new(Float64Array::from(max.clone()))),
    ];
    let stream = input(&columns, &[2048, 2048, 904]);
    let results = call("fakeit_address_latitude_in_range", vec![Argument::Input(stream)], 1).unwrap();
    let values: Vec<_> = results.iter().flat_map(numbers).collect();
    assert_eq!(values.len(), 5000);
    for ((value, min), max) in values.iter().zip(&min).zip(&max) {
        assert!((*min..=*max).contains(&value.unwrap()), "{value:?} from {min} to {max}");
    }
    // A constant and a column
    let max: Vec<_> = (0..5000).map(|i| f64::from(i % 100) + 1.0).collect();
    let stream = input(&[("max", Arc::new(Float64Array::from(max.clone())))], &[5000]);
    let arguments = vec![Argument::Float(-50.0), Argument::Input(stream)];
    let results = call("fakeit_address_longitude_in_range", arguments, 1).unwrap();
    for (value, max) in numbers(&results[0]).iter().zip(&max) {
        assert!((-50.0..=*max).contains(&value.unwrap()), "{value:?} from -50 to {max}");
    }
}

#[test]
fn coordinates_of_null_bounds_are_null() {
    let min: ArrayRef = Arc::new(Float64Array::from(vec![None, Some(10.0), Some(10.0)]));
    let max: ArrayRef = Arc::new(Float64Array::from(vec![Some(20.0), None, Some(20.0)]));
    let stream = input(&[("min", min), ("max", max)], &[3]);
    let results = call("fakeit_address_latitude_in_range", vec![Argument::Input(stream)], 1).unwrap();
    let nulls: Vec<_> = numbers(&results[0]).iter().map(Option::is_none).collect();
    assert_eq!(nulls, [true, true, false]);
    let arguments = vec![Argument::Null, Argument::Float(1.0), Argument::Input(input(&[], &[4]))];
    let results = call("fakeit_address_longitude_in_range", arguments, 1).unwrap();
    assert_eq!(results[0].null_count(), 4);
}

#[test]
fn bounds_less_than_one_degree_apart_are_an_error() {
    let arguments = vec![
        Argument::Float(10.0),
        Argument::Float(10.5),
        Argument::Input(input(&[], &[1])),
    ];
    let error = call("fakeit_address_latitude_in_range", arguments, 1).unwrap_err();
    assert!(error.0.contains("less than 1 degree apart"), "{}", error.0);
    // Bounds that fakeit does not take give any coordinate
    let arguments = vec![
        Argument::Float(20.0),
        Argument::Float(10.0),
        Argument::Input(input(&[], &[100])),
    ];
    let results = call("fakeit_address_latitude_in_range", arguments, 1).unwrap();
    assert_eq!(results[0].null_count(), 0);
}

#[test]
fn bounds_must_be_numbers() {
    let rejected = |function: &str, arguments: Vec<Argument>, message: &str| {
        let error = call(function, arguments, 1).unwrap_err().0;
        assert!(error.contains(message), "{error}");
    };
    // Text is no double, as a constant or as a column: the call does not bind
    let arguments = vec![
        Argument::Text("10".into()),
        Argument::Float(20.0),
        Argument::Input(input(&[], &[1])),
    ];
    rejected(
        "fakeit_address_latitude_in_range",
        arguments,
        "argument 1 of fakeit_address_latitude_in_range, min, is Utf8 and not Float64",
    );
    let max: ArrayRef = Arc::new(StringArray::from(vec!["20"]));
    let arguments = vec![Argument::Float(10.0), Argument::Input(input(&[("max", max)], &[1]))];
    rejected(
        "fakeit_address_longitude_in_range",
        arguments,
        "argument 2 of fakeit_address_longitude_in_range, max, is Utf8 and not Float64",
    );
}
