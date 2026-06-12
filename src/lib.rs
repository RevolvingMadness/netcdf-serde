use netcdf::{
    Attribute, AttributeValue, Dimension, File, Variable,
    types::{FloatType, IntType, NcVariableType},
};
use serde::de::{
    self, DeserializeSeed, IntoDeserializer, MapAccess, Visitor, value::SeqDeserializer,
};

#[derive(Debug)]
pub struct Error(String);

impl de::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub fn from_file<'a, T: serde::Deserialize<'a>>(file: &File) -> Result<T, Error> {
    T::deserialize(NetcdfDeserializer { file })
}

struct NetcdfDeserializer<'a> {
    file: &'a File,
}

impl<'de> de::Deserializer<'de> for NetcdfDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_map(RootAccess {
            file: self.file,
            state: 0,
        })
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

struct RootAccess<'a> {
    file: &'a File,
    state: u8,
}

impl<'de> MapAccess<'de> for RootAccess<'_> {
    type Error = Error;
    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: DeserializeSeed<'de>,
    {
        let key = match self.state {
            0 => "dimensions",
            1 => "variables",
            2 => "attributes",
            _ => return Ok(None),
        };

        seed.deserialize(key.into_deserializer()).map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: DeserializeSeed<'de>,
    {
        let value = match self.state {
            0 => seed.deserialize(DimensionsDeserializer {
                dimensions: self.file.dimensions().collect(),
            })?,
            1 => seed.deserialize(VariablesDeserializer {
                variables: self.file.variables().collect(),
            })?,
            2 => seed.deserialize(AttributesDeserializer {
                attributes: self.file.attributes().collect(),
            })?,
            _ => unreachable!(),
        };

        self.state += 1;

        Ok(value)
    }
}

struct DimensionsDeserializer<'a> {
    dimensions: Vec<Dimension<'a>>,
}

impl<'de> de::Deserializer<'de> for DimensionsDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_map(DimensionsAccess {
            dimensions: self.dimensions,
            index: 0,
        })
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

struct DimensionsAccess<'a> {
    dimensions: Vec<Dimension<'a>>,
    index: usize,
}

impl<'de> MapAccess<'de> for DimensionsAccess<'_> {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: DeserializeSeed<'de>,
    {
        if self.index >= self.dimensions.len() {
            return Ok(None);
        }

        seed.deserialize(self.dimensions[self.index].name().into_deserializer())
            .map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: DeserializeSeed<'de>,
    {
        let value = seed.deserialize(self.dimensions[self.index].len().into_deserializer())?;

        self.index += 1;

        Ok(value)
    }
}

struct AttributesDeserializer<'a> {
    attributes: Vec<Attribute<'a>>,
}

impl<'de> de::Deserializer<'de> for AttributesDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_map(AttributesAccess {
            attributes: self.attributes,
            index: 0,
        })
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

struct AttributesAccess<'a> {
    attributes: Vec<Attribute<'a>>,
    index: usize,
}

impl<'de> MapAccess<'de> for AttributesAccess<'_> {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: DeserializeSeed<'de>,
    {
        if self.index >= self.attributes.len() {
            return Ok(None);
        }

        seed.deserialize(self.attributes[self.index].name().into_deserializer())
            .map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: DeserializeSeed<'de>,
    {
        let value = self.attributes[self.index]
            .value()
            .map_err(de::Error::custom)?;

        let result = seed.deserialize(AttributeValueDeserializer { val: value });

        self.index += 1;

        result
    }
}

struct AttributeValueDeserializer {
    val: AttributeValue,
}
impl<'de> de::Deserializer<'de> for AttributeValueDeserializer {
    type Error = Error;
    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        match self.val {
            AttributeValue::Uchar(uchar) => visitor.visit_u8(uchar),
            AttributeValue::Uchars(uchars) => {
                visitor.visit_seq(SeqDeserializer::new(uchars.into_iter()))
            }
            AttributeValue::Schar(schar) => visitor.visit_i8(schar),
            AttributeValue::Schars(schars) => {
                visitor.visit_seq(SeqDeserializer::new(schars.into_iter()))
            }
            AttributeValue::Short(short) => visitor.visit_i16(short),
            AttributeValue::Shorts(shorts) => {
                visitor.visit_seq(SeqDeserializer::new(shorts.into_iter()))
            }
            AttributeValue::Ushort(ushort) => visitor.visit_u16(ushort),
            AttributeValue::Ushorts(ushorts) => {
                visitor.visit_seq(SeqDeserializer::new(ushorts.into_iter()))
            }
            AttributeValue::Int(int) => visitor.visit_i32(int),
            AttributeValue::Ints(ints) => visitor.visit_seq(SeqDeserializer::new(ints.into_iter())),
            AttributeValue::Uint(uint) => visitor.visit_u32(uint),
            AttributeValue::Uints(uints) => {
                visitor.visit_seq(SeqDeserializer::new(uints.into_iter()))
            }
            AttributeValue::Longlong(longlong) => visitor.visit_i64(longlong),
            AttributeValue::Longlongs(longlongs) => {
                visitor.visit_seq(SeqDeserializer::new(longlongs.into_iter()))
            }
            AttributeValue::Ulonglong(ulonglong) => visitor.visit_u64(ulonglong),
            AttributeValue::Ulonglongs(ulonglongs) => {
                visitor.visit_seq(SeqDeserializer::new(ulonglongs.into_iter()))
            }
            AttributeValue::Float(float) => visitor.visit_f32(float),
            AttributeValue::Floats(floats) => {
                visitor.visit_seq(SeqDeserializer::new(floats.into_iter()))
            }
            AttributeValue::Double(double) => visitor.visit_f64(double),
            AttributeValue::Doubles(doubles) => {
                visitor.visit_seq(SeqDeserializer::new(doubles.into_iter()))
            }
            AttributeValue::Str(string) => visitor.visit_string(string),
            AttributeValue::Strs(string) => {
                visitor.visit_seq(SeqDeserializer::new(string.into_iter()))
            }
        }
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

struct VariablesDeserializer<'a> {
    variables: Vec<Variable<'a>>,
}

impl<'de> de::Deserializer<'de> for VariablesDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_map(VariablesAccess {
            variables: self.variables,
            index: 0,
        })
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

struct VariablesAccess<'a> {
    variables: Vec<Variable<'a>>,
    index: usize,
}

impl<'de> MapAccess<'de> for VariablesAccess<'_> {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: DeserializeSeed<'de>,
    {
        if self.index >= self.variables.len() {
            return Ok(None);
        }
        seed.deserialize(self.variables[self.index].name().into_deserializer())
            .map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: DeserializeSeed<'de>,
    {
        let variable = self.variables[self.index].clone();

        self.index += 1;

        let attributes = variable.attributes().collect();

        seed.deserialize(VariableStructDeserializer {
            attributes,
            variable: variable.clone(),
            state: 0,
        })
    }
}

struct VariableStructDeserializer<'a> {
    variable: Variable<'a>,
    attributes: Vec<Attribute<'a>>,
    state: usize,
}

impl<'de> de::Deserializer<'de> for VariableStructDeserializer<'_> {
    type Error = Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_map(self)
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any }
}

impl<'de> MapAccess<'de> for VariableStructDeserializer<'_> {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Error>
    where
        K: DeserializeSeed<'de>,
    {
        if self.state == 0 {
            seed.deserialize("data".into_deserializer()).map(Some)
        } else if self.state - 1 < self.attributes.len() {
            seed.deserialize(self.attributes[self.state - 1].name().into_deserializer())
                .map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Error>
    where
        V: DeserializeSeed<'de>,
    {
        if self.state == 0 {
            self.state += 1;

            seed.deserialize(VarDataDeserializer {
                variable: self.variable.clone(),
            })
        } else {
            let value = self.attributes[self.state - 1]
                .value()
                .map_err(de::Error::custom)?;

            self.state += 1;

            seed.deserialize(AttributeValueDeserializer { val: value })
        }
    }
}

struct VarDataDeserializer<'a> {
    variable: Variable<'a>,
}

impl<'de> de::Deserializer<'de> for VarDataDeserializer<'_> {
    type Error = Error;

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        match self.variable.vartype() {
            NcVariableType::Int(IntType::I8) => {
                let bytes = self
                    .variable
                    .get_values::<i8, _>(..)
                    .map_err(de::Error::custom)?;

                visitor.visit_seq(SeqDeserializer::new(bytes.into_iter()))
            }
            NcVariableType::Int(IntType::I16) => {
                let shorts = self
                    .variable
                    .get_values::<i16, _>(..)
                    .map_err(de::Error::custom)?;

                visitor.visit_seq(SeqDeserializer::new(shorts.into_iter()))
            }
            NcVariableType::Int(IntType::I32) => {
                let ints = self
                    .variable
                    .get_values::<i32, _>(..)
                    .map_err(de::Error::custom)?;

                visitor.visit_seq(SeqDeserializer::new(ints.into_iter()))
            }
            NcVariableType::Float(FloatType::F32) => {
                let floats = self
                    .variable
                    .get_values::<f32, _>(..)
                    .map_err(de::Error::custom)?;

                visitor.visit_seq(SeqDeserializer::new(floats.into_iter()))
            }
            NcVariableType::Float(FloatType::F64) => {
                let doubles = self
                    .variable
                    .get_values::<f64, _>(..)
                    .map_err(de::Error::custom)?;

                visitor.visit_seq(SeqDeserializer::new(doubles.into_iter()))
            }
            _ => Err(de::Error::custom("Unsupported seq data type")),
        }
    }

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Error>
    where
        V: Visitor<'de>,
    {
        if self.variable.dimensions().is_empty() {
            match self.variable.vartype() {
                NcVariableType::Int(IntType::I8) => visitor.visit_i8(
                    self.variable
                        .get_value::<i8, _>(..)
                        .map_err(de::Error::custom)?,
                ),
                NcVariableType::Int(IntType::I16) => visitor.visit_i16(
                    self.variable
                        .get_value::<i16, _>(..)
                        .map_err(de::Error::custom)?,
                ),
                NcVariableType::Int(IntType::I32) => visitor.visit_i32(
                    self.variable
                        .get_value::<i32, _>(..)
                        .map_err(de::Error::custom)?,
                ),
                NcVariableType::Float(FloatType::F32) => visitor.visit_f32(
                    self.variable
                        .get_value::<f32, _>(..)
                        .map_err(de::Error::custom)?,
                ),
                NcVariableType::Float(FloatType::F64) => visitor.visit_f64(
                    self.variable
                        .get_value::<f64, _>(..)
                        .map_err(de::Error::custom)?,
                ),
                _ => Err(de::Error::custom("Unsupported variable type")),
            }
        } else {
            self.deserialize_seq(visitor)
        }
    }

    serde::forward_to_deserialize_any! { bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct newtype_struct tuple tuple_struct map struct enum identifier ignored_any }
}
