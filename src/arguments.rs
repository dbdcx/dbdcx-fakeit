//! The arguments of the functions with bounds: constants of the call or columns of the batches.

use dbdcx::Error;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Decimal128Type, Float32Type, Float64Type, Int16Type, Int32Type, Int64Type};
use dbdcx::arrow_array::{Array, ArrayRef, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx::functions::{Metadata, read_batch};
use dbdcx::schemas::functions::ArgumentSource;

/// A number argument of a call.
#[derive(Clone, Debug, PartialEq)]
pub enum Number {
    /// The same in every row, None for NULL
    Constant(Option<f64>),
    /// The column of the batches with this index
    Column(usize),
    /// Known only when the query runs, e.g. a parameter of a prepared statement
    Unknown,
}

impl Number {
    /// The argument at this position of the call.
    pub fn new(metadata: &Metadata, position: usize) -> Result<Self, Error> {
        let invalid = |problem: &str| Error::new(format!("argument {} {problem}", position + 1));
        let arguments = metadata.root().arguments().unwrap_or_default();
        if position >= arguments.len() {
            return Err(invalid("is missing"));
        }
        let argument = arguments
            .get(position)
            .data_as_scalar_argument()
            .ok_or_else(|| invalid("is not a scalar"))?;
        // Every scalar argument has a field there, with its type, also one that a column of the batches has
        let values = metadata.root().scalar_arguments();
        let values = read_batch(values.ok_or_else(|| invalid("has no type"))?.bytes())?;
        let column = values
            .columns()
            .get(argument.field() as usize)
            .ok_or_else(|| invalid("has no type"))?;
        let value = numbers(column).ok_or_else(|| invalid("must be a number"))?;
        match argument.source() {
            ArgumentSource::Input => Ok(Self::Column(argument.field_index() as usize)),
            ArgumentSource::Metadata if argument.value_available() => {
                Ok(Self::Constant(value.first().copied().flatten()))
            }
            _ => Ok(Self::Unknown),
        }
    }

    /// The values of the rows of a batch.
    pub fn values(&self, batch: &RecordBatch) -> Result<Vec<Option<f64>>, Error> {
        match self {
            Self::Constant(value) => Ok(vec![*value; batch.num_rows()]),
            Self::Column(index) => {
                let column = batch
                    .columns()
                    .get(*index)
                    .ok_or_else(|| Error::new(format!("the batch has no column {index}")))?;
                numbers(column).ok_or_else(|| Error::new(format!("the column {index} is {}", column.data_type())))
            }
            Self::Unknown => Err(Error::new("an argument is not known when the query runs")),
        }
    }
}

/// The values of a column of numbers as Doubles; None if it has another type.
fn numbers(column: &ArrayRef) -> Option<Vec<Option<f64>>> {
    let values = match column.data_type() {
        DataType::Float64 => column.as_primitive::<Float64Type>().iter().collect(),
        DataType::Float32 => column
            .as_primitive::<Float32Type>()
            .iter()
            .map(|v| v.map(f64::from))
            .collect(),
        DataType::Int16 => column
            .as_primitive::<Int16Type>()
            .iter()
            .map(|v| v.map(f64::from))
            .collect(),
        DataType::Int32 => column
            .as_primitive::<Int32Type>()
            .iter()
            .map(|v| v.map(f64::from))
            .collect(),
        DataType::Int64 => column
            .as_primitive::<Int64Type>()
            .iter()
            .map(|v| v.map(|v| v as f64))
            .collect(),
        DataType::Decimal128(_, scale) => {
            let divisor = 10f64.powi(i32::from(*scale));
            let values = column.as_primitive::<Decimal128Type>().iter();
            values.map(|v| v.map(|v| v as f64 / divisor)).collect()
        }
        DataType::Null => vec![None; column.len()],
        _ => return None,
    };
    Some(values)
}
