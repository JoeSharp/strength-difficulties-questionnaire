use sdq_model::{Category, Posture, SdqError, Statement};
use sdq_service::statement::StatementService;
use sqlx::PgPool;
use std::str::FromStr;

pub struct StatementServiceSqlxImpl {
    statements: Vec<Statement>,
    categories: Vec<Category>,
}

impl StatementServiceSqlxImpl {
    pub async fn new(pool: PgPool) -> Result<StatementServiceSqlxImpl, SdqError> {
        let statement_rows =
            sqlx::query_as::<_, (i64, String, String, String, Option<String>, bool)>(
                r#"
                SELECT s."order"::BIGINT, s.statement_key, s.category, c.posture,
                       s.description, s.is_true_positive
                FROM sdq_statement s
                JOIN sdq_category c ON c.category = s.category
                ORDER BY s."order" ASC
                "#,
            )
            .fetch_all(&pool)
            .await
            .map_err(|e| SdqError::Db(e.to_string()))?;
        let statements = statement_rows
            .into_iter()
            .map(|row| Statement {
                order: row.0,
                key: row.1,
                category: Category {
                    category: row.2,
                    posture: Posture::from_str(&row.3).unwrap_or(Posture::Unknown),
                },
                description: row.4,
                is_true_positive: row.5,
            })
            .collect();

        let category_rows = sqlx::query_as::<_, (String, String)>(
            "SELECT category, posture FROM sdq_category ORDER BY category",
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| SdqError::Db(e.to_string()))?;
        let categories = category_rows
            .into_iter()
            .map(|(category, posture)| Category {
                category,
                posture: Posture::from_str(&posture).unwrap_or(Posture::Unknown),
            })
            .collect();

        Ok(StatementServiceSqlxImpl {
            statements,
            categories,
        })
    }
}

impl StatementService for StatementServiceSqlxImpl {
    fn get_statement(&self, key: &str) -> Result<Statement, SdqError> {
        self.statements
            .iter()
            .find(|statement| statement.key == key)
            .cloned()
            .ok_or_else(|| SdqError::InvalidInput(format!("Unknown statement: {key}")))
    }

    fn get_statements(&self) -> Vec<Statement> {
        self.statements.clone()
    }

    fn get_categories(&self) -> Vec<Category> {
        self.categories.clone()
    }
}
