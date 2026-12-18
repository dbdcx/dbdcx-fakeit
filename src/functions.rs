//! The functions without arguments: a type for each, with its values, which fakeit generates as DuckDB's extension calls
//! it. The SQL names are in `dbdcx::export!` of lib.rs.

use std::sync::Arc;

use dbdcx::arrow_array::{ArrayRef, BooleanArray, Float64Array, Int64Array, StringArray};
use dbdcx::arrow_schema::DataType;
use rand::Rng;

use crate::Generator;
use crate::random::Random;

/// A type that implements [`Generator`] for each function: `Type: sql_type => value;`, with the expression that generates
/// one value.
macro_rules! generators {
    ($($marker:ident: $type:ident => $value:expr;)*) => {$(
        pub struct $marker;

        impl Generator for $marker {
            const TYPE: DataType = generators!(@type $type);

            fn generate(rows: usize, random: &mut Random) -> ArrayRef {
                random.with(|_| generators!(@array $type, (0..rows).map(|_| $value)))
            }
        }
    )*};
    (@type varchar) => { DataType::Utf8 };
    (@type double) => { DataType::Float64 };
    (@type bigint) => { DataType::Int64 };
    (@array varchar, $values:expr) => { Arc::new(StringArray::from_iter_values($values)) };
    (@array double, $values:expr) => { Arc::new(Float64Array::from_iter_values($values)) };
    (@array bigint, $values:expr) => { Arc::new(Int64Array::from_iter_values($values)) };
}

generators! {
    AddressStreet: varchar => fakeit::address::street();
    AddressStreetNumber: varchar => fakeit::address::street_number();
    AddressStreetPrefix: varchar => fakeit::address::street_prefix();
    AddressStreetName: varchar => fakeit::address::street_name();
    AddressStreetSuffix: varchar => fakeit::address::street_suffix();
    AddressCity: varchar => fakeit::address::city();
    AddressState: varchar => fakeit::address::state();
    AddressStateAbr: varchar => fakeit::address::state_abr();
    AddressZip: varchar => fakeit::address::zip();
    AddressCountry: varchar => fakeit::address::country();
    AddressCountryAbr: varchar => fakeit::address::country_abr();
    AddressLatitude: double => f64::from(fakeit::address::latitude());
    AddressLongitude: double => f64::from(fakeit::address::longitude());
    NameFirst: varchar => fakeit::name::first();
    NameLast: varchar => fakeit::name::last();
    NameFull: varchar => fakeit::name::full();
    NamePrefix: varchar => fakeit::name::prefix();
    NameSuffix: varchar => fakeit::name::suffix();
    ContactEmail: varchar => fakeit::contact::email();
    ContactPhone: varchar => fakeit::contact::phone();
    ContactPhoneFormatted: varchar => fakeit::contact::phone_formatted();
    CompanyCompany: varchar => fakeit::company::company();
    CompanyCompanySuffix: varchar => fakeit::company::company_suffix();
    CompanyBuzzword: varchar => fakeit::company::buzzword();
    CompanyBs: varchar => fakeit::company::bs();
    InternetIpv4Address: varchar => fakeit::internet::ipv4_address();
    InternetIpv6Address: varchar => fakeit::internet::ipv6_address();
    InternetDomainName: varchar => fakeit::internet::domain_name();
    InternetDomainSuffix: varchar => fakeit::internet::domain_suffix();
    InternetUsername: varchar => fakeit::internet::username();
    InternetMacAddress: varchar => fakeit::internet::mac_address();
    InternetHttpMethod: varchar => fakeit::internet::http_method();
    UuidV1: varchar => fakeit::unique::uuid_v1();
    UuidV4: varchar => fakeit::unique::uuid_v4();
    AnimalPetName: varchar => fakeit::animal::pet_name();
    AnimalAnimal: varchar => fakeit::animal::animal();
    AnimalFarm: varchar => fakeit::animal::farm();
    AnimalCat: varchar => fakeit::animal::cat();
    AnimalDog: varchar => fakeit::animal::dog();
    BeerName: varchar => fakeit::beer::name();
    BeerStyle: varchar => fakeit::beer::style();
    BeerHop: varchar => fakeit::beer::hop();
    BeerYeast: varchar => fakeit::beer::yeast();
    BeerMalt: varchar => fakeit::beer::malt();
    BeerIbu: varchar => fakeit::beer::ibu();
    BeerAlcohol: varchar => fakeit::beer::alcohol();
    BeerBlg: varchar => fakeit::beer::blg();
    ColorFull: varchar => fakeit::color::full();
    ColorHex: varchar => fakeit::color::hex();
    ColorSafe: varchar => fakeit::color::safe();
    ColorRgb: varchar => rgb();
    CurrencyShort: varchar => fakeit::currency::short();
    CurrencyLong: varchar => fakeit::currency::long();
    CurrencyPrice: varchar => format!("{:.2}", fakeit::currency::price(0.0, 1000.0));
    DatetimeMonth: varchar => fakeit::datetime::month();
    DatetimeDay: varchar => fakeit::datetime::day();
    DatetimeWeekDay: varchar => fakeit::datetime::week_day();
    DatetimeYear: varchar => fakeit::datetime::year();
    DatetimeHour: varchar => fakeit::datetime::hour();
    DatetimeMinute: varchar => fakeit::datetime::minute();
    DatetimeSecond: varchar => fakeit::datetime::second();
    DatetimeNanosecond: varchar => fakeit::datetime::nanosecond();
    DatetimeTimezone: varchar => fakeit::datetime::timezone();
    DatetimeTimezoneFull: varchar => fakeit::datetime::timezone_full();
    DatetimeTimezoneAbv: varchar => fakeit::datetime::timezone_abv();
    DatetimeTimezoneOffset: varchar => fakeit::datetime::timezone_offset();
    DatetimeDate: varchar => format!("{:?}", fakeit::datetime::date());
    FileExtension: varchar => fakeit::file::extension();
    FileMimeType: varchar => fakeit::file::mime_type();
    HackerPhrase: varchar => fakeit::hacker::phrase();
    HackerAbbreviation: varchar => fakeit::hacker::abbreviation();
    HackerAdjective: varchar => fakeit::hacker::adjective();
    HackerNoun: varchar => fakeit::hacker::noun();
    HackerVerb: varchar => fakeit::hacker::verb();
    HackerIngverb: varchar => fakeit::hacker::ingverb();
    HipsterWord: varchar => fakeit::hipster::word();
    HipsterSentence: varchar => fakeit::hipster::sentence(5);
    HipsterParagraph: varchar => fakeit::hipster::paragraph(3, 5, 10, " ".to_owned());
    ImageUrl: varchar => fakeit::image::url(640, 480);
    JobTitle: varchar => fakeit::job::title();
    JobDescriptor: varchar => fakeit::job::descriptor();
    JobLevel: varchar => fakeit::job::level();
    LanguageRandom: varchar => fakeit::language::random();
    LanguageAbbreviation: varchar => fakeit::language::abbreviation();
    LanguageProgramming: varchar => fakeit::language::programming();
    LogLevelGeneral: varchar => fakeit::log_level::general();
    LogLevelSyslog: varchar => fakeit::log_level::syslog();
    LogLevelApache: varchar => fakeit::log_level::apache();
    PasswordGenerate: varchar => fakeit::password::generate(true, true, true, 16);
    PaymentCreditCardType: varchar => fakeit::payment::credit_card_type();
    PaymentCreditCardNumber: varchar => fakeit::payment::credit_card_number();
    PaymentCreditCardExp: varchar => fakeit::payment::credit_card_exp();
    PaymentCreditCardCvv: varchar => fakeit::payment::credit_card_cvv();
    PaymentCreditCardLuhnNumber: varchar => fakeit::payment::credit_card_luhn_number();
    PersonSsn: varchar => fakeit::person::ssn();
    PersonGender: varchar => fakeit::person::gender();
    StatusCodeSimple: bigint => i64::from(fakeit::status_code::simple());
    StatusCodeGeneral: bigint => i64::from(fakeit::status_code::general());
    UserAgentChrome: varchar => fakeit::user_agent::chrome();
    UserAgentFirefox: varchar => fakeit::user_agent::firefox();
    UserAgentSafari: varchar => fakeit::user_agent::safari();
    UserAgentOpera: varchar => fakeit::user_agent::opera();
    UserAgentRandomPlatform: varchar => fakeit::user_agent::random_platform();
    UserAgentLinuxPlatformToken: varchar => fakeit::user_agent::linux_platform_token();
    UserAgentMacPlatformToken: varchar => fakeit::user_agent::mac_platform_token();
    UserAgentWindowsPlatformToken: varchar => fakeit::user_agent::windows_platform_token();
    VehicleVehicleType: varchar => fakeit::vehicle::vehicle_type();
    VehicleCarMaker: varchar => fakeit::vehicle::car_maker();
    VehicleCarModel: varchar => fakeit::vehicle::car_model();
    VehicleFuel: varchar => fakeit::vehicle::fuel();
    VehicleTransmissionGear: varchar => fakeit::vehicle::transmission_gear();
    WordsWord: varchar => fakeit::words::word();
    WordsSentence: varchar => fakeit::words::sentence(10);
    WordsParagraph: varchar => fakeit::words::paragraph(3, 5, 10, " ".to_owned());
    WordsQuestion: varchar => fakeit::words::question();
    WordsQuote: varchar => fakeit::words::quote();
    // fakeit knows neither tag of DuckDB's template and replaces both with nothing: the value is a space
    GeneratorGenerate: varchar => fakeit::generator::generate("{firstname} {lastname}".to_owned());
}

/// As DuckDB's extension writes it: `[R, G, B]`.
fn rgb() -> String {
    let [red, green, blue] = fakeit::color::rgb();
    format!("[{red}, {green}, {blue}]")
}

/// `fakeit_bool()`. fakeit's own always gives false: it draws from 0 to 1 without 1. DuckDB's extension takes rand.
pub struct Bool;

impl Generator for Bool {
    const TYPE: DataType = DataType::Boolean;

    fn generate(rows: usize, random: &mut Random) -> ArrayRef {
        let values = (0..rows).map(|_| Some(random.rng.random::<bool>()));
        Arc::new(values.collect::<BooleanArray>())
    }
}
