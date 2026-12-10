use number::matrix::dense::{MatrixDimension, MatrixIndex};
use number::number::def::{Number, NumberMatrix};

#[derive(PartialEq, Clone, Debug)]
pub enum Type {
    Number(Number),
    Matrix(NumberMatrix),
    List(Vec<Self>),
    Bool(bool),
    Function(u32),
    Integer(i64),
}
#[derive(Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum TypeDimension {
    #[default]
    Number,
    Bool,
    Function,
    Integer,
    Matrix(MatrixDimension),
    List(Box<[Self]>),
}
#[derive(Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct NumberIndexChecked {
    pub dimension: TypeDimension,
    pub index: TypeIndex,
}
#[derive(Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum TypeIndex {
    #[default]
    Number,
    Bool,
    Function,
    Integer,
    Matrix(MatrixIndex),
    List(usize, Box<Self>),
}
impl Type {
    pub fn number(self) -> Option<Number> {
        match self {
            Self::Number(a) => Some(a),
            _ => None,
        }
    }
    pub fn bool(self) -> Option<bool> {
        match self {
            Self::Bool(a) => Some(a),
            _ => None,
        }
    }
    pub fn function(self) -> Option<u32> {
        match self {
            Self::Function(a) => Some(a),
            _ => None,
        }
    }
    pub fn integer(self) -> Option<i64> {
        match self {
            Self::Integer(a) => Some(a),
            _ => None,
        }
    }
}
