use std::fmt;
use std::str::FromStr;

use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::gdtf_model::basic_types::Float;

/// A 3x3 rotation matrix used in GDTF geometry placement.
///
/// Stored in row-major order internally. Parsed from either:
/// - `"{a,b,c}{d,e,f}{g,h,i}"` (braced rows)
/// - `"a,b,c,d,e,f,g,h,i"` (flat 9-value list)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    /// Row-major storage: `matrix[row][col]`
    pub matrix: [[Float; 3]; 3],
}

impl Rotation {
    /// Creates a `Rotation` from a row-major 3x3 array.
    pub fn new(matrix: [[Float; 3]; 3]) -> Self {
        Rotation { matrix }
    }

    /// Returns the 3x3 identity matrix.
    pub fn identity() -> Self {
        Rotation {
            matrix: [
                [Float(1.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(1.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(1.0)],
            ],
        }
    }

    /// Returns a column-major 3x3 representation (transpose of internal row-major storage).
    /// `out[col][row] = self.matrix[row][col]`
    pub fn as_column_major(&self) -> [[Float; 3]; 3] {
        [
            [self.matrix[0][0], self.matrix[1][0], self.matrix[2][0]],
            [self.matrix[0][1], self.matrix[1][1], self.matrix[2][1]],
            [self.matrix[0][2], self.matrix[1][2], self.matrix[2][2]],
        ]
    }
}

impl FromStr for Rotation {
    type Err = String;

    /// Parses either:
    /// - "{a,b,c}{d,e,f}{g,h,i}" (row-major rows in braces)
    /// - "a,b,c,d,e,f,g,h,i" (flat row-major list)
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err("empty rotation string".to_string());
        }

        let s = s.replace("}{", ",");
        let s = s.replace(['{', '}'], "");

        let values: Vec<Float> = s
            .split(',')
            .map(|v| {
                let t = v.trim();
                if t.is_empty() {
                    return Err("empty token in rotation string".to_string());
                }
                t.parse::<Float>()
                    .map_err(|e| format!("invalid float '{}': {}", t, e))
            })
            .collect::<Result<_, _>>()?;

        if values.len() != 9 {
            return Err(format!(
                "expected 9 floats for 3x3 matrix, found {}",
                values.len()
            ));
        }

        Ok(Rotation {
            matrix: [
                [values[0], values[1], values[2]],
                [values[3], values[4], values[5]],
                [values[6], values[7], values[8]],
            ],
        })
    }
}

impl Default for Rotation {
    fn default() -> Self {
        Self::identity()
    }
}

impl fmt::Display for Rotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Using `.0` assumes `pub struct Float(pub f32);`
        write!(
            f,
            "{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
            self.matrix[0][0].0,
            self.matrix[0][1].0,
            self.matrix[0][2].0,
            self.matrix[1][0].0,
            self.matrix[1][1].0,
            self.matrix[1][2].0,
            self.matrix[2][0].0,
            self.matrix[2][1].0,
            self.matrix[2][2].0,
        )
    }
}

impl Serialize for Rotation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Rotation {
    fn deserialize<D>(deserializer: D) -> Result<Rotation, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RotationVisitor;

        impl<'de> Visitor<'de> for RotationVisitor {
            type Value = Rotation;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(
                    f,
                    "a 3x3 rotation encoded as '{{...}}{{...}}{{...}}' or a flat list of 9 floats"
                )
            }

            fn visit_str<E>(self, v: &str) -> Result<Rotation, E>
            where
                E: DeError,
            {
                v.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(RotationVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let id = Rotation::identity();
        assert_eq!(
            id.matrix,
            [
                [Float(1.0), Float(0.0), Float(0.0)],
                [Float(0.0), Float(1.0), Float(0.0)],
                [Float(0.0), Float(0.0), Float(1.0)],
            ]
        );
    }

    #[test]
    fn test_new() {
        let matrix = [
            [Float(1.0), Float(2.0), Float(3.0)],
            [Float(4.0), Float(5.0), Float(6.0)],
            [Float(7.0), Float(8.0), Float(9.0)],
        ];
        let rm = Rotation::new(matrix);
        assert_eq!(rm.matrix, matrix);
    }

    #[test]
    fn test_from_str_valid_flat() {
        let rm = Rotation::from_str("1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0").unwrap();
        assert_eq!(
            rm.matrix,
            [
                [Float(1.0), Float(2.0), Float(3.0)],
                [Float(4.0), Float(5.0), Float(6.0)],
                [Float(7.0), Float(8.0), Float(9.0)],
            ]
        );
    }

    #[test]
    fn test_from_str_valid_braced() {
        let rm = Rotation::from_str("{1.0,2.0,3.0}{4.0,5.0,6.0}{7.0,8.0,9.0}").unwrap();
        assert_eq!(
            rm.matrix,
            [
                [Float(1.0), Float(2.0), Float(3.0)],
                [Float(4.0), Float(5.0), Float(6.0)],
                [Float(7.0), Float(8.0), Float(9.0)],
            ]
        );
    }

    #[test]
    fn test_from_str_invalid() {
        assert!(Rotation::from_str("1.0,2.0").is_err());
        assert!(Rotation::from_str("1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,Cat").is_err());
        assert!(Rotation::from_str("").is_err());
    }

    #[test]
    fn test_as_column_major() {
        let rm = Rotation::new([
            [Float(1.0), Float(2.0), Float(3.0)],
            [Float(4.0), Float(5.0), Float(6.0)],
            [Float(7.0), Float(8.0), Float(9.0)],
        ]);
        let cm = rm.as_column_major();
        assert_eq!(
            cm,
            [
                [Float(1.0), Float(4.0), Float(7.0)],
                [Float(2.0), Float(5.0), Float(8.0)],
                [Float(3.0), Float(6.0), Float(9.0)],
            ]
        );
    }

    #[test]
    fn test_default() {
        let def = Rotation::default();
        assert_eq!(def, Rotation::identity());
    }
}
