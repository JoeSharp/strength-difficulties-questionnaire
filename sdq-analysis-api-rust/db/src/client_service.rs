use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sdq_model::{
    AceType, CareExperience, Council, DemographicCount, DemographicField, DemographicFilter,
    DemographicReport, DisabilityStatus, DisabilityType, EnglishAsAdditionalLanguage, Ethnicity,
    FundingSource, Gender, Intervention, SdqClient, SdqError,
};
use sdq_service::client::ClientService;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgPool};
use std::collections::HashMap;
use std::str::FromStr;
use uuid::Uuid;

fn serialized_funding_sources(sources: &[FundingSource]) -> Result<Vec<String>, SdqError> {
    sources
        .iter()
        .map(|source| {
            serde_json::to_value(source)
                .map_err(|e| SdqError::InternalError(e.to_string()))?
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| SdqError::InternalError("Invalid funding source".into()))
        })
        .collect()
}

impl From<SdqClientSqlRow> for SdqClient {
    fn from(raw: SdqClientSqlRow) -> Self {
        let disability_types: Vec<DisabilityType> = raw
            .disability_types
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let interventions: Vec<Intervention> = raw
            .interventions
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let aces: HashMap<AceType, i32> = raw
            .aces
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let funding_sources: Vec<FundingSource> = raw
            .funding_sources
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        SdqClient {
            client_id: raw.client_id,
            code_name: raw.code_name,
            date_of_birth: raw.date_of_birth,
            submitted_at: raw.submitted_at,
            gender: raw.gender.and_then(|g| Gender::from_str(&g).ok()),
            council: raw.council.and_then(|g| Council::from_str(&g).ok()),
            ethnicity: raw.ethnicity.and_then(|e| Ethnicity::from_str(&e).ok()),
            eal: raw
                .eal
                .and_then(|e| EnglishAsAdditionalLanguage::from_str(&e).ok()),
            disability_status: raw
                .disability_status
                .and_then(|d| DisabilityStatus::from_str(&d).ok()),
            care_experience: raw
                .care_experience
                .and_then(|c| CareExperience::from_str(&c).ok()),
            funding_sources,
            interventions,
            disability_types,
            aces,
        }
    }
}

use crate::increment_index::IncrementingIndex;

pub struct ClientServiceSqlxImpl {
    pub pool: PgPool,
}

impl ClientServiceSqlxImpl {
    pub fn new(pool: PgPool) -> ClientServiceSqlxImpl {
        ClientServiceSqlxImpl { pool }
    }
}

#[derive(sqlx::FromRow)]
pub struct SdqClientSqlRow {
    pub client_id: Uuid,
    pub code_name: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub gender: Option<String>,
    pub council: Option<String>,
    pub ethnicity: Option<String>,
    pub eal: Option<String>,
    pub disability_status: Option<String>,
    pub care_experience: Option<String>,
    pub funding_sources: Option<Value>,
    pub interventions: Option<Value>,
    pub disability_types: Option<Value>,
    pub aces: Option<Value>,
}

#[derive(sqlx::FromRow)]
pub struct RawDemographicCount {
    pub option: String,
    pub count: i64,
    pub percentage: f64,
}

fn demographic_column(field: &DemographicField) -> &'static str {
    match field {
        DemographicField::Gender => "gender",
        DemographicField::Council => "council",
        DemographicField::Ethnicity => "ethnicity",
        DemographicField::EAL => "eal",
        DemographicField::DisabilityStatus => "disability_status",
        DemographicField::DisabilityType => "disability_type",
        DemographicField::CareExperience => "care_experience",
        DemographicField::ACES => "aces",
        DemographicField::FundingSource => "funding_source",
        _ => "foo", // sort this out!
    }
}

#[async_trait]
impl ClientService for ClientServiceSqlxImpl {
    async fn get_demographic_report(
        &self,
        field: DemographicField,
    ) -> Result<DemographicReport, SdqError> {
        let sql = if field == DemographicField::FundingSource {
            r#"
                SELECT
                    fs.funding_source AS option,
                    COUNT(DISTINCT fs.client_id) AS count,
                    (
                        ROUND(
                            100 * COUNT(DISTINCT fs.client_id) /
                                (SELECT COUNT(*) FROM client),
                            2
                        )
                    )::FLOAT8 AS percentage
                FROM funding_source fs
                GROUP BY fs.funding_source
            "#
            .to_string()
        } else {
            let column = demographic_column(&field);
            format!(
                r#"
                    SELECT
                        {column} AS option,
                        COUNT(*) AS count,
                        (
                            ROUND(
                                100 * COUNT(*) / (SELECT COUNT(*) FROM client),
                                2
                            )
                        )::FLOAT8 AS percentage
                    FROM client
                    GROUP BY {column}
                "#
            )
        };
        let safe_sql = AssertSqlSafe(sql.as_str());
        sqlx::query_as::<_, RawDemographicCount>(safe_sql)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Demographic report query failed: {:?}", e);
                SdqError::InternalError(e.to_string())
            })
            .map(|counts| {
                counts
                    .into_iter()
                    .map(|raw| DemographicCount {
                        option: raw.option,
                        count: raw.count,
                        percentage: raw.percentage,
                    })
                    .collect()
            })
            .map(|counts| DemographicReport { counts })
    }

    async fn get_clients(&self) -> Result<Vec<SdqClient>, SdqError> {
        sqlx::query_as::<_, SdqClientSqlRow>("SELECT * FROM client_full")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Search query failed: {:?}", e);
                SdqError::InternalError(e.to_string())
            })
            .map(|raw_vec| raw_vec.into_iter().map(SdqClient::from).collect())
    }

    async fn search_clients(
        &self,
        partial_name: Option<String>,
        filters: &Vec<DemographicFilter>,
    ) -> Result<Vec<SdqClient>, SdqError> {
        let (sql, values) = {
            let mut sql = String::from("SELECT * FROM client_full");
            let mut values: Vec<String> = Vec::new();
            let mut conditions = Vec::new();
            let mut placeholder = IncrementingIndex::create();

            for filter in filters {
                let column = demographic_column(&filter.field);

                let placeholders: Vec<String> = (0..filter.values.len())
                    .map(|_| format!("${}", placeholder.next_index()))
                    .collect();

                if filter.field == DemographicField::FundingSource {
                    conditions.push(format!(
                        r#"
                            EXISTS (
                                SELECT 1
                                FROM funding_source fs
                                WHERE fs.client_id = client_full.client_id
                                  AND fs.funding_source IN ({})
                            )
                        "#,
                        placeholders.join(", ")
                    ));
                } else {
                    conditions.push(format!("{} IN ({})", column, placeholders.join(", ")));
                }
                for value in &filter.values {
                    values.push(value.clone());
                }
            }

            if let Some(name) = partial_name.as_ref().filter(|s| !s.trim().is_empty()) {
                conditions.push(format!("code_name ILIKE ${}", placeholder.next_index()));

                values.push(format!("%{}%", name));
            }

            if !conditions.is_empty() {
                sql.push_str(" WHERE ");
                sql.push_str(&conditions.join(" AND "));
            }

            // IMPORTANT: return the final string
            (sql, values)
        };

        let query = {
            let safe_sql = AssertSqlSafe(sql.as_str());
            let mut q = sqlx::query_as::<_, SdqClientSqlRow>(safe_sql);

            tracing::info!("Running Query {:?}", sql);
            for (i, value) in values.iter().enumerate() {
                tracing::info!("Binding value for placeholder ${}: {:?}", i + 1, value);
                q = q.bind(value);
            }

            q
        };

        query
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                tracing::error!("Search query failed: {:?}", e);
                SdqError::InternalError(e.to_string())
            })
            .map(|raw_vec| raw_vec.into_iter().map(SdqClient::from).collect())
    }

    async fn get_client_by_id(&self, client_id: &Uuid) -> Result<SdqClient, SdqError> {
        let raw =
            sqlx::query_as::<_, SdqClientSqlRow>("SELECT * FROM client_full WHERE client_id = $1")
                .bind(client_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| SdqError::Db(e.to_string()))?
                .ok_or_else(|| SdqError::InvalidInput(format!("Unknown client: {client_id}")))?;

        Ok(SdqClient::from(raw))
    }
    async fn create_client(&self, client: SdqClient) -> Result<SdqClient, SdqError> {
        let code_name = client
            .code_name
            .as_deref()
            .ok_or_else(|| SdqError::InvalidInput("Client is missing codeName".into()))?;
        let gender = serde_json::to_value(&client.gender)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let council = serde_json::to_value(&client.council)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let ethnicity = serde_json::to_value(&client.ethnicity)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let eal = serde_json::to_value(&client.eal)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let disability_status = serde_json::to_value(&client.disability_status)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let care_experience = serde_json::to_value(&client.care_experience)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let funding_sources = serialized_funding_sources(&client.funding_sources)?;

        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        sqlx::query(
            r#"
            INSERT INTO client
                (client_id, code_name, date_of_birth, gender, council, ethnicity, eal,
                 disability_status, care_experience)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(client.client_id)
        .bind(code_name)
        .bind(client.date_of_birth)
        .bind(gender.as_str())
        .bind(council.as_str())
        .bind(ethnicity.as_str())
        .bind(eal.as_str())
        .bind(disability_status.as_str())
        .bind(care_experience.as_str())
        .execute(&mut *transaction)
        .await
        .map_err(|e| SdqError::Db(e.to_string()))?;

        for funding_source in &funding_sources {
            sqlx::query(
                r#"
                    INSERT INTO funding_source (client_id, funding_source)
                    VALUES ($1, $2)
                    ON CONFLICT DO NOTHING
                "#,
            )
            .bind(client.client_id)
            .bind(funding_source)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        }

        for disability_type in client.disability_types {
            let value = serde_json::to_value(disability_type)
                .map_err(|e| SdqError::InternalError(e.to_string()))?;
            let value = value
                .as_str()
                .ok_or_else(|| SdqError::InternalError("Invalid disability type".into()))?;
            sqlx::query("INSERT INTO disability_type (client_id, disability_type) VALUES ($1, $2)")
                .bind(client.client_id)
                .bind(value)
                .execute(&mut *transaction)
                .await
                .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        for intervention in client.interventions {
            sqlx::query(
                r#"
                    INSERT INTO intervention_type (client_id, intervention_type, sessions)
                    VALUES ($1, $2, $3)
                "#,
            )
            .bind(client.client_id)
            .bind(intervention.r#type)
            .bind(intervention.sessions)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        for (ace_type, score) in client.aces {
            let value = serde_json::to_value(ace_type)
                .map_err(|e| SdqError::InternalError(e.to_string()))?;
            let value = value
                .as_str()
                .ok_or_else(|| SdqError::InternalError("Invalid ACE type".into()))?;
            sqlx::query("INSERT INTO aces (client_id, ace_type, score) VALUES ($1, $2, $3)")
                .bind(client.client_id)
                .bind(value)
                .bind(score)
                .execute(&mut *transaction)
                .await
                .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        transaction
            .commit()
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;

        self.get_client_by_id(&client.client_id).await
    }
    async fn update_client(&self, client: SdqClient) -> Result<SdqClient, SdqError> {
        let gender = serde_json::to_value(&client.gender)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let council = serde_json::to_value(&client.council)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let ethnicity = serde_json::to_value(&client.ethnicity)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let eal = serde_json::to_value(&client.eal)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let disability_status = serde_json::to_value(&client.disability_status)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let care_experience = serde_json::to_value(&client.care_experience)
            .map_err(|e| SdqError::InternalError(e.to_string()))?;
        let funding_sources = serialized_funding_sources(&client.funding_sources)?;

        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        let updated = sqlx::query(
            r#"
            UPDATE client
            SET code_name = COALESCE($2, code_name),
                date_of_birth = COALESCE($3, date_of_birth),
                gender = COALESCE($4, gender),
                council = COALESCE($5, council),
                ethnicity = COALESCE($6, ethnicity),
                eal = COALESCE($7, eal),
                disability_status = COALESCE($8, disability_status),
                care_experience = COALESCE($9, care_experience)
            WHERE client_id = $1
            "#,
        )
        .bind(client.client_id)
        .bind(&client.code_name)
        .bind(client.date_of_birth)
        .bind(gender.as_str())
        .bind(council.as_str())
        .bind(ethnicity.as_str())
        .bind(eal.as_str())
        .bind(disability_status.as_str())
        .bind(care_experience.as_str())
        .execute(&mut *transaction)
        .await
        .map_err(|e| SdqError::Db(e.to_string()))?;
        if updated.rows_affected() == 0 {
            return Err(SdqError::InvalidInput(format!(
                "Unknown client: {}",
                client.client_id
            )));
        }

        sqlx::query("DELETE FROM funding_source WHERE client_id = $1")
            .bind(client.client_id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        for funding_source in &funding_sources {
            sqlx::query(
                r#"
                    INSERT INTO funding_source (client_id, funding_source)
                    VALUES ($1, $2)
                    ON CONFLICT DO NOTHING
                "#,
            )
            .bind(client.client_id)
            .bind(funding_source)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        }

        sqlx::query("DELETE FROM disability_type WHERE client_id = $1")
            .bind(client.client_id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        for disability_type in client.disability_types {
            let value = serde_json::to_value(disability_type)
                .map_err(|e| SdqError::InternalError(e.to_string()))?;
            let value = value
                .as_str()
                .ok_or_else(|| SdqError::InternalError("Invalid disability type".into()))?;
            sqlx::query("INSERT INTO disability_type (client_id, disability_type) VALUES ($1, $2)")
                .bind(client.client_id)
                .bind(value)
                .execute(&mut *transaction)
                .await
                .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        sqlx::query("DELETE FROM intervention_type WHERE client_id = $1")
            .bind(client.client_id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        for intervention in client.interventions {
            sqlx::query(
                r#"
                    INSERT INTO intervention_type (client_id, intervention_type, sessions)
                    VALUES ($1, $2, $3)
                "#,
            )
            .bind(client.client_id)
            .bind(intervention.r#type)
            .bind(intervention.sessions)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        sqlx::query("DELETE FROM aces WHERE client_id = $1")
            .bind(client.client_id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        for (ace_type, score) in client.aces {
            let value = serde_json::to_value(ace_type)
                .map_err(|e| SdqError::InternalError(e.to_string()))?;
            let value = value
                .as_str()
                .ok_or_else(|| SdqError::InternalError("Invalid ACE type".into()))?;
            sqlx::query("INSERT INTO aces (client_id, ace_type, score) VALUES ($1, $2, $3)")
                .bind(client.client_id)
                .bind(value)
                .bind(score)
                .execute(&mut *transaction)
                .await
                .map_err(|e| SdqError::Db(e.to_string()))?;
        }
        transaction
            .commit()
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;

        self.get_client_by_id(&client.client_id).await
    }
    async fn delete_client(&self, client_id: &Uuid) -> Result<(), SdqError> {
        sqlx::query("DELETE FROM client WHERE client_id = $1")
            .bind(client_id)
            .execute(&self.pool)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))
            .map(|_| ())
    }
    async fn delete_all_clients(&self) -> Result<(), SdqError> {
        sqlx::query("DELETE FROM client")
            .execute(&self.pool)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))
            .map(|_| ())
    }
}
