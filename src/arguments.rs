//! The bounds of the functions with bounds: constants of the call or columns of the batches. The host binds them to
//! the parameters, so they are doubles.

use dbdcx::Error;
use dbdcx::arrow_array::RecordBatch;
use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::Float64Type;
use dbdcx::functions::Metadata;
use dbdcx::schemas::functions::ArgumentSource;

/// A double argument of a call.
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
        let argument = metadata
            .root()
            .arguments()
            .filter(|arguments| position < arguments.len())
            .and_then(|arguments| arguments.get(position).data_as_scalar_argument())
            .ok_or_else(|| Error::new(format!("argument {} is not a value", position + 1)))?;
        match argument.source() {
            ArgumentSource::Input => Ok(Self::Column(argument.field_index() as usize)),
            ArgumentSource::Metadata if argument.value_available() => {
                Ok(Self::Constant(metadata.optional_float_argument(position)?))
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
                let values = column.as_primitive_opt::<Float64Type>().ok_or_else(|| {
                    Error::new(format!("the column {index} is {} and not Float64", column.data_type()))
                })?;
                Ok(values.iter().collect())
            }
            Self::Unknown => Err(Error::new("an argument is not known when the query runs")),
        }
    }
}
