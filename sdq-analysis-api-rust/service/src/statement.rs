use sdq_model::{Category, SdqError, Statement};

pub trait StatementService {
    fn get_statement(&self, key: &str) -> Result<Statement, SdqError>;
    fn get_statements(&self) -> Vec<Statement>;
    fn get_categories(&self) -> Vec<Category>;
}
