use std::fmt;
use std::str::FromStr;

use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::gdtf_model::basic_types::Float;

/// A 4x4 transformation matrix used in GDTF geometry placement.
///
/// Stored in row-major order internally. Parsed from either:
/// - `"{a,b,c,d}{e,f,g,h}{i,j,k,l}{m,n,o,p}"` (braced rows)
/// - `"a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p"` (flat 16-value list)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    /// Row-major storage: `matrix[row][col]`
    pub matrix: [[Float; 4]; 4],
}

impl Matrix {
    /// Creates a `Matrix` from a row-major 4x4 array.
    pub fn new(matrix: [[Float; 4]; 4]) -> Self {
        Matrix { matrix }
    }

    /// Returns the 4x4 identity matrix.
    pub fn identity() -> Self {
        Matrix {
            matrix: [
                [Float(1.0), Float(0.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(1.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(1.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(0.0), Float(1.0)],
            ],
        }
    }

    /// Returns column-major representation (transpose of internal row-major storage).
    /// `out[col][row] = self.matrix[row][col]`
    pub fn as_column_major(&self) -> [[Float; 4]; 4] {
        let m = self.matrix;
        [
            [m[0][0], m[1][0], m[2][0], m[3][0]],
            [m[0][1], m[1][1], m[2][1], m[3][1]],
            [m[0][2], m[1][2], m[2][2], m[3][2]],
            [m[0][3], m[1][3], m[2][3], m[3][3]],
        ]
    }
}

impl FromStr for Matrix {
    type Err = String;

    /// Parses either:
    /// - "{a,b,c,d}{e,f,g,h}{i,j,k,l}{m,n,o,p}" (row-major rows in braces)
    /// - "a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p" (flat row-major list)
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err("empty matrix string".to_string());
        }

        let s = s.replace("}{", ",");
        let s = s.replace(['{', '}'], "");

        let values: Vec<Float> = s
            .split(',')
            .map(|v| {
                let t = v.trim();
                if t.is_empty() {
                    return Err("empty token in matrix string".to_string());
                }
                t.parse::<Float>()
                    .map_err(|e| format!("invalid float '{}': {}", t, e))
            })
            .collect::<Result<_, _>>()?;

        if values.len() != 16 {
            return Err(format!(
                "expected 16 floats for 4x4 matrix, found {}",
                values.len()
            ));
        }

        Ok(Matrix {
            matrix: [
                [values[0], values[1], values[2], values[3]],
                [values[4], values[5], values[6], values[7]],
                [values[8], values[9], values[10], values[11]],
                [values[12], values[13], values[14], values[15]],
            ],
        })
    }
}

impl Default for Matrix {
    fn default() -> Self {
        Self::identity()
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Using `.0` assumes `pub struct Float(pub f32);`
        write!(
            f,
            "{{{:.6},{:.6},{:.6},{:.6}}}{{{:.6},{:.6},{:.6},{:.6}}}{{{:.6},{:.6},{:.6},{:.6}}}{{{:.6},{:.6},{:.6},{:.6}}}",
            self.matrix[0][0].0,
            self.matrix[0][1].0,
            self.matrix[0][2].0,
            self.matrix[0][3].0,
            self.matrix[1][0].0,
            self.matrix[1][1].0,
            self.matrix[1][2].0,
            self.matrix[1][3].0,
            self.matrix[2][0].0,
            self.matrix[2][1].0,
            self.matrix[2][2].0,
            self.matrix[2][3].0,
            self.matrix[3][0].0,
            self.matrix[3][1].0,
            self.matrix[3][2].0,
            self.matrix[3][3].0,
        )
    }
}

impl Serialize for Matrix {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Matrix {
    fn deserialize<D>(deserializer: D) -> Result<Matrix, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MatrixVisitor;

        impl<'de> Visitor<'de> for MatrixVisitor {
            type Value = Matrix;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(
                    f,
                    "a 4x4 matrix encoded as '{{...}}{{...}}{{...}}{{...}}' or a flat list of 16 floats"
                )
            }

            fn visit_str<E>(self, v: &str) -> Result<Matrix, E>
            where
                E: DeError,
            {
                v.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(MatrixVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let id = Matrix::identity();
        assert_eq!(
            id.matrix,
            [
                [Float(1.0), Float(0.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(1.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(1.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(0.0), Float(1.0)],
            ]
        );
    }

    #[test]
    fn test_new() {
        let matrix = [
            [Float(1.0), Float(2.0), Float(3.0), Float(4.0)],
            [Float(5.0), Float(6.0), Float(7.0), Float(8.0)],
            [Float(9.0), Float(10.0), Float(11.0), Float(12.0)],
            [Float(13.0), Float(14.0), Float(15.0), Float(16.0)],
        ];
        let rm = Matrix::new(matrix);
        assert_eq!(rm.matrix, matrix);
    }

    #[test]
    fn test_from_str_valid() {
        let s = "{1.0,2.0,3.0,4.0}{5.0,6.0,7.0,8.0}{9.0,10.0,11.0,12.0}{13.0,14.0,15.0,16.0}";
        let rm = Matrix::from_str(s).unwrap();
        assert_eq!(
            rm.matrix,
            [
                [Float(1.0), Float(2.0), Float(3.0), Float(4.0)],
                [Float(5.0), Float(6.0), Float(7.0), Float(8.0)],
                [Float(9.0), Float(10.0), Float(11.0), Float(12.0)],
                [Float(13.0), Float(14.0), Float(15.0), Float(16.0)],
            ]
        );
    }

    #[test]
    fn test_from_str_invalid() {
        assert!(Matrix::from_str("1.0,2.0").is_err());
        assert!(
            Matrix::from_str(
                "{1.0,2.0,3.0,4.0}{5.0,6.0,7.0,8.0}{9.0,10.0,11.0,12.0}{13.0,14.0,15.0,cat}"
            )
            .is_err()
        );
        assert!(Matrix::from_str("").is_err());
    }

    #[test]
    fn test_as_column_major() {
        let rm = Matrix::new([
            [Float(1.0), Float(2.0), Float(3.0), Float(4.0)],
            [Float(5.0), Float(6.0), Float(7.0), Float(8.0)],
            [Float(9.0), Float(10.0), Float(11.0), Float(12.0)],
            [Float(13.0), Float(14.0), Float(15.0), Float(16.0)],
        ]);
        let cm = rm.as_column_major();
        assert_eq!(
            cm,
            [
                [Float(1.0), Float(5.0), Float(9.0), Float(13.0)],
                [Float(2.0), Float(6.0), Float(10.0), Float(14.0)],
                [Float(3.0), Float(7.0), Float(11.0), Float(15.0)],
                [Float(4.0), Float(8.0), Float(12.0), Float(16.0)],
            ]
        );
    }

    #[test]
    fn test_default() {
        let def = Matrix::default();
        assert_eq!(def, Matrix::identity());
    }
}
