//! The functions of fakeit, DuckDB's community extension of fake data, as scalar functions: `fakeit_name_full()` and 119
//! more. The values come from the crate fakeit, as in DuckDB.
//!
//! A function without arguments gets batches without columns, whose row count says how many values it returns. Every
//! evaluator has its own random state (random.rs). docs/fakeit.md has the functions and what differs from DuckDB.

#![forbid(unsafe_code)]

mod arguments;
mod functions;
mod random;

use std::marker::PhantomData;
use std::sync::Arc;

use dbdcx::Error;
use dbdcx::arrow_array::{ArrayRef, Float64Array};
use dbdcx::arrow_buffer::Buffer;
use dbdcx::arrow_schema::DataType;
use dbdcx::functions::{
    Description, HostContext, Metadata, ScalarFunction, ScalarRunContext, ScalarWork, ScalarWorker,
};

use arguments::Number;
use functions::*;
use random::Random;

/// The values of a function without arguments.
pub trait Generator: 'static {
    /// Their SQL type
    const TYPE: DataType;

    /// As many values as there are rows.
    fn generate(rows: usize, random: &mut Random) -> ArrayRef;
}

/// A scalar function without arguments.
pub struct Generated<G>(PhantomData<G>);

impl<G: Generator> ScalarFunction for Generated<G> {
    async fn describe_call(_: &Metadata, _: &HostContext) -> Result<Description, Error> {
        Description::scalar(G::TYPE)
    }

    async fn run(_: &Metadata, cx: &mut ScalarRunContext<'_>) -> Result<(), Error> {
        cx.yield_work(ScalarWork::new(generate::<G>)).await?;
        Ok(())
    }
}

async fn generate<G: Generator>(_: &Buffer, worker: &mut ScalarWorker<'_>) -> Result<Vec<u8>, Error> {
    let mut random = Random::new();
    worker
        .map_batches(async |batch, _| Ok(G::generate(batch.num_rows(), &mut random)))
        .await?;
    Ok(Vec::new())
}

/// A coordinate between bounds, `(min, max)` in degrees.
pub trait Range: 'static {
    /// The largest bound that fakeit takes, and its opposite the smallest
    const LIMIT: f32;

    /// A value as fakeit generates it.
    fn generate(min: f32, max: f32) -> f32;
}

/// `fakeit_address_latitude_in_range(min, max)`
pub struct Latitude;

impl Range for Latitude {
    const LIMIT: f32 = 90.0;

    fn generate(min: f32, max: f32) -> f32 {
        fakeit::address::latitude_in_range(min, max)
    }
}

/// `fakeit_address_longitude_in_range(min, max)`
pub struct Longitude;

impl Range for Longitude {
    const LIMIT: f32 = 180.0;

    fn generate(min: f32, max: f32) -> f32 {
        fakeit::address::longitude_in_range(min, max)
    }
}

/// A coordinate between bounds. fakeit ignores bounds outside its limits or with min > max, and panics for bounds that
/// it takes that are less than 1 degree apart: those are an error.
fn coordinate<R: Range>(min: f64, max: f64) -> Result<f64, Error> {
    // As DuckDB's extension, which declares Doubles
    let (min, max) = (min as f32, max as f32);
    let limits = -R::LIMIT..=R::LIMIT;
    let taken = min <= max && limits.contains(&min) && limits.contains(&max);
    if taken && max - min < 1.0 {
        return Err(Error::new(format!(
            "min {min} and max {max} are less than 1 degree apart, for which fakeit has no value"
        )));
    }
    Ok(f64::from(R::generate(min, max)))
}

/// A scalar function with bounds.
pub struct InRange<R>(PhantomData<R>);

/// min and max, doubles as the manifest declares them
fn bounds(metadata: &Metadata) -> Result<[Number; 2], Error> {
    Ok([Number::new(metadata, 0)?, Number::new(metadata, 1)?])
}

impl<R: Range> ScalarFunction for InRange<R> {
    async fn describe_call(metadata: &Metadata, _: &HostContext) -> Result<Description, Error> {
        bounds(metadata)?;
        Description::scalar(DataType::Float64)
    }

    async fn run(metadata: &Metadata, cx: &mut ScalarRunContext<'_>) -> Result<(), Error> {
        cx.yield_work(ScalarWork::new(generate_in_range::<R>).constant_state(metadata.bytes()))
            .await?;
        Ok(())
    }
}

async fn generate_in_range<R: Range>(state: &Buffer, worker: &mut ScalarWorker<'_>) -> Result<Vec<u8>, Error> {
    let metadata = Metadata::parse(state.to_vec())?;
    let [min, max] = bounds(&metadata)?;
    let mut random = Random::new();
    worker
        .map_batches(async |batch, _| {
            let bounds = min.values(batch)?.into_iter().zip(max.values(batch)?);
            let values = random.with(|_| {
                let value = |bounds| match bounds {
                    (Some(min), Some(max)) => coordinate::<R>(min, max).map(Some),
                    _ => Ok(None),
                };
                bounds.map(value).collect::<Result<Vec<_>, _>>()
            })?;
            Ok(Arc::new(Float64Array::from(values)) as ArrayRef)
        })
        .await?;
    Ok(Vec::new())
}

dbdcx::export! {
    scalar "fakeit_address_street" => Generated<AddressStreet>,
    scalar "fakeit_address_street_number" => Generated<AddressStreetNumber>,
    scalar "fakeit_address_street_prefix" => Generated<AddressStreetPrefix>,
    scalar "fakeit_address_street_name" => Generated<AddressStreetName>,
    scalar "fakeit_address_street_suffix" => Generated<AddressStreetSuffix>,
    scalar "fakeit_address_city" => Generated<AddressCity>,
    scalar "fakeit_address_state" => Generated<AddressState>,
    scalar "fakeit_address_state_abr" => Generated<AddressStateAbr>,
    scalar "fakeit_address_zip" => Generated<AddressZip>,
    scalar "fakeit_address_country" => Generated<AddressCountry>,
    scalar "fakeit_address_country_abr" => Generated<AddressCountryAbr>,
    scalar "fakeit_address_latitude" => Generated<AddressLatitude>,
    scalar "fakeit_address_longitude" => Generated<AddressLongitude>,
    scalar "fakeit_address_latitude_in_range" => InRange<Latitude>,
    scalar "fakeit_address_longitude_in_range" => InRange<Longitude>,
    scalar "fakeit_name_first" => Generated<NameFirst>,
    scalar "fakeit_name_last" => Generated<NameLast>,
    scalar "fakeit_name_full" => Generated<NameFull>,
    scalar "fakeit_name_prefix" => Generated<NamePrefix>,
    scalar "fakeit_name_suffix" => Generated<NameSuffix>,
    scalar "fakeit_contact_email" => Generated<ContactEmail>,
    scalar "fakeit_contact_phone" => Generated<ContactPhone>,
    scalar "fakeit_contact_phone_formatted" => Generated<ContactPhoneFormatted>,
    scalar "fakeit_company_company" => Generated<CompanyCompany>,
    scalar "fakeit_company_company_suffix" => Generated<CompanyCompanySuffix>,
    scalar "fakeit_company_buzzword" => Generated<CompanyBuzzword>,
    scalar "fakeit_company_bs" => Generated<CompanyBs>,
    scalar "fakeit_internet_ipv4_address" => Generated<InternetIpv4Address>,
    scalar "fakeit_internet_ipv6_address" => Generated<InternetIpv6Address>,
    scalar "fakeit_internet_domain_name" => Generated<InternetDomainName>,
    scalar "fakeit_internet_domain_suffix" => Generated<InternetDomainSuffix>,
    scalar "fakeit_internet_username" => Generated<InternetUsername>,
    scalar "fakeit_internet_mac_address" => Generated<InternetMacAddress>,
    scalar "fakeit_internet_http_method" => Generated<InternetHttpMethod>,
    scalar "fakeit_uuid_v1" => Generated<UuidV1>,
    scalar "fakeit_uuid_v4" => Generated<UuidV4>,
    scalar "fakeit_animal_pet_name" => Generated<AnimalPetName>,
    scalar "fakeit_animal_animal" => Generated<AnimalAnimal>,
    scalar "fakeit_animal_farm" => Generated<AnimalFarm>,
    scalar "fakeit_animal_cat" => Generated<AnimalCat>,
    scalar "fakeit_animal_dog" => Generated<AnimalDog>,
    scalar "fakeit_beer_name" => Generated<BeerName>,
    scalar "fakeit_beer_style" => Generated<BeerStyle>,
    scalar "fakeit_beer_hop" => Generated<BeerHop>,
    scalar "fakeit_beer_yeast" => Generated<BeerYeast>,
    scalar "fakeit_beer_malt" => Generated<BeerMalt>,
    scalar "fakeit_beer_ibu" => Generated<BeerIbu>,
    scalar "fakeit_beer_alcohol" => Generated<BeerAlcohol>,
    scalar "fakeit_beer_blg" => Generated<BeerBlg>,
    scalar "fakeit_color_full" => Generated<ColorFull>,
    scalar "fakeit_color_hex" => Generated<ColorHex>,
    scalar "fakeit_color_safe" => Generated<ColorSafe>,
    scalar "fakeit_color_rgb" => Generated<ColorRgb>,
    scalar "fakeit_currency_short" => Generated<CurrencyShort>,
    scalar "fakeit_currency_long" => Generated<CurrencyLong>,
    scalar "fakeit_currency_price" => Generated<CurrencyPrice>,
    scalar "fakeit_datetime_month" => Generated<DatetimeMonth>,
    scalar "fakeit_datetime_day" => Generated<DatetimeDay>,
    scalar "fakeit_datetime_week_day" => Generated<DatetimeWeekDay>,
    scalar "fakeit_datetime_year" => Generated<DatetimeYear>,
    scalar "fakeit_datetime_hour" => Generated<DatetimeHour>,
    scalar "fakeit_datetime_minute" => Generated<DatetimeMinute>,
    scalar "fakeit_datetime_second" => Generated<DatetimeSecond>,
    scalar "fakeit_datetime_nanosecond" => Generated<DatetimeNanosecond>,
    scalar "fakeit_datetime_timezone" => Generated<DatetimeTimezone>,
    scalar "fakeit_datetime_timezone_full" => Generated<DatetimeTimezoneFull>,
    scalar "fakeit_datetime_timezone_abv" => Generated<DatetimeTimezoneAbv>,
    scalar "fakeit_datetime_timezone_offset" => Generated<DatetimeTimezoneOffset>,
    scalar "fakeit_datetime_date" => Generated<DatetimeDate>,
    scalar "fakeit_file_extension" => Generated<FileExtension>,
    scalar "fakeit_file_mime_type" => Generated<FileMimeType>,
    scalar "fakeit_hacker_phrase" => Generated<HackerPhrase>,
    scalar "fakeit_hacker_abbreviation" => Generated<HackerAbbreviation>,
    scalar "fakeit_hacker_adjective" => Generated<HackerAdjective>,
    scalar "fakeit_hacker_noun" => Generated<HackerNoun>,
    scalar "fakeit_hacker_verb" => Generated<HackerVerb>,
    scalar "fakeit_hacker_ingverb" => Generated<HackerIngverb>,
    scalar "fakeit_hipster_word" => Generated<HipsterWord>,
    scalar "fakeit_hipster_sentence" => Generated<HipsterSentence>,
    scalar "fakeit_hipster_paragraph" => Generated<HipsterParagraph>,
    scalar "fakeit_image_url" => Generated<ImageUrl>,
    scalar "fakeit_job_title" => Generated<JobTitle>,
    scalar "fakeit_job_descriptor" => Generated<JobDescriptor>,
    scalar "fakeit_job_level" => Generated<JobLevel>,
    scalar "fakeit_language_random" => Generated<LanguageRandom>,
    scalar "fakeit_language_abbreviation" => Generated<LanguageAbbreviation>,
    scalar "fakeit_language_programming" => Generated<LanguageProgramming>,
    scalar "fakeit_log_level_general" => Generated<LogLevelGeneral>,
    scalar "fakeit_log_level_syslog" => Generated<LogLevelSyslog>,
    scalar "fakeit_log_level_apache" => Generated<LogLevelApache>,
    scalar "fakeit_password_generate" => Generated<PasswordGenerate>,
    scalar "fakeit_payment_credit_card_type" => Generated<PaymentCreditCardType>,
    scalar "fakeit_payment_credit_card_number" => Generated<PaymentCreditCardNumber>,
    scalar "fakeit_payment_credit_card_exp" => Generated<PaymentCreditCardExp>,
    scalar "fakeit_payment_credit_card_cvv" => Generated<PaymentCreditCardCvv>,
    scalar "fakeit_payment_credit_card_luhn_number" => Generated<PaymentCreditCardLuhnNumber>,
    scalar "fakeit_person_ssn" => Generated<PersonSsn>,
    scalar "fakeit_person_gender" => Generated<PersonGender>,
    scalar "fakeit_status_code_simple" => Generated<StatusCodeSimple>,
    scalar "fakeit_status_code_general" => Generated<StatusCodeGeneral>,
    scalar "fakeit_user_agent_chrome" => Generated<UserAgentChrome>,
    scalar "fakeit_user_agent_firefox" => Generated<UserAgentFirefox>,
    scalar "fakeit_user_agent_safari" => Generated<UserAgentSafari>,
    scalar "fakeit_user_agent_opera" => Generated<UserAgentOpera>,
    scalar "fakeit_user_agent_random_platform" => Generated<UserAgentRandomPlatform>,
    scalar "fakeit_user_agent_linux_platform_token" => Generated<UserAgentLinuxPlatformToken>,
    scalar "fakeit_user_agent_mac_platform_token" => Generated<UserAgentMacPlatformToken>,
    scalar "fakeit_user_agent_windows_platform_token" => Generated<UserAgentWindowsPlatformToken>,
    scalar "fakeit_vehicle_vehicle_type" => Generated<VehicleVehicleType>,
    scalar "fakeit_vehicle_car_maker" => Generated<VehicleCarMaker>,
    scalar "fakeit_vehicle_car_model" => Generated<VehicleCarModel>,
    scalar "fakeit_vehicle_fuel" => Generated<VehicleFuel>,
    scalar "fakeit_vehicle_transmission_gear" => Generated<VehicleTransmissionGear>,
    scalar "fakeit_words_word" => Generated<WordsWord>,
    scalar "fakeit_words_sentence" => Generated<WordsSentence>,
    scalar "fakeit_words_paragraph" => Generated<WordsParagraph>,
    scalar "fakeit_words_question" => Generated<WordsQuestion>,
    scalar "fakeit_words_quote" => Generated<WordsQuote>,
    scalar "fakeit_generator_generate" => Generated<GeneratorGenerate>,
    scalar "fakeit_bool" => Generated<Bool>,
}

#[cfg(test)]
mod tests;
