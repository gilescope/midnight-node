use std::error;
use std::fmt;

/// An error that can occur in this crate.
///
/// Generally this error corresponds to problems with input data or fitting
/// a regression model.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Error {
    /// Number of slopes and output names is inconsistent.
    InconsistentSlopes(InconsistentSlopes),
    /// Cannot fit model without data.
    NoData,
    /// Cannot fit model without formula or data columns.
    NoFormula,
    /// Given formula is invalid.
    InvalidFormula,
    /// Given data columns are invalid.
    InvalidDataColumns,
    /// You must specify either a formula or data columns.
    BothFormulaAndDataColumnsGiven,
    /// Requested column is not in data. (Column given as String)
    ColumnNotInData(String),
    /// A column used in the model is misising from the provided data
    ModelColumnNotInData(String),
    /// Regressor and regressand dimensions do not match. (Column given as String)
    RegressorRegressandDimensionMismatch(String),
    /// Error while processing the regression data. (Details given as String)
    RegressionDataError(String),
    /// Error while fitting the model. (Details given as String)
    ModelFittingError(String),
    /// The given vectors have inconsistent lengths
    InconsistentVectors,
    /// The RegressionModel internal state is inconsistent
    InconsistentRegressionModel,
}

#[derive(Debug, Clone, Copy)]
pub struct InconsistentSlopes {
    output_name_count: usize,
    slope_count: usize,
}

impl InconsistentSlopes {
    pub(crate) fn new(output_name_count: usize, slope_count: usize) -> Self { unreachable!() 




}

    pub fn get_output_name_count(&self) -> usize { unreachable!() 

}

    pub fn get_slope_count(&self) -> usize { unreachable!() 

}
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 













































}
}
