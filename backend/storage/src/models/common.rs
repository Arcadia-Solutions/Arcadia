use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use strum::Display;
use utoipa::ToSchema;

/// Decodes a type from the json of the database columns it is built from, which `$columns` holds,
/// so that queries can select a row of a `*_columns` view with `to_jsonb()` as this type
macro_rules! decode_from_json_columns {
    ($target:ty, $columns:ty) => {
        impl sqlx::Type<sqlx::Postgres> for $target {
            fn type_info() -> sqlx::postgres::PgTypeInfo {
                <sqlx::types::Json<$columns> as sqlx::Type<sqlx::Postgres>>::type_info()
            }

            fn compatible(type_info: &sqlx::postgres::PgTypeInfo) -> bool {
                <sqlx::types::Json<$columns> as sqlx::Type<sqlx::Postgres>>::compatible(type_info)
            }
        }

        impl<'r> sqlx::Decode<'r, sqlx::Postgres> for $target {
            fn decode(
                value: sqlx::postgres::PgValueRef<'r>,
            ) -> std::result::Result<Self, sqlx::error::BoxDynError> {
                let columns =
                    <sqlx::types::Json<$columns> as sqlx::Decode<'r, sqlx::Postgres>>::decode(
                        value,
                    )?;
                Ok(columns.0.into())
            }
        }
    };
}
pub(crate) use decode_from_json_columns;

/// Same as `decode_from_json_columns`, for the queries returning a json value instead of a type
pub fn build_from_json_columns<Columns, Target>(value: &mut Value) -> serde_json::Result<()>
where
    Columns: DeserializeOwned,
    Target: From<Columns> + Serialize,
{
    let columns: Columns = serde_json::from_value(value.take())?;
    *value = serde_json::to_value(Target::from(columns))?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResults<T> {
    pub results: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total_items: i64,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema, Display)]
pub enum OrderByDirection {
    #[serde(rename = "asc")]
    #[strum(serialize = "asc")]
    Asc,
    #[serde(rename = "desc")]
    #[strum(serialize = "desc")]
    Desc,
}
