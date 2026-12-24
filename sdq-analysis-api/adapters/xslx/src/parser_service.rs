use crate::demographic_parser::parse_client;
use crate::gbo_parser::parse_gbo;
use crate::sdq_parser::parse_sdq;
use calamine::{Reader, Xlsx};
use sdq_model::{ParsedFile, SdqError};
use sdq_service::parser::ParserService;
use sdq_service::statement::StatementService;
use std::sync::Arc;

pub struct ParserServiceXslxImpl {
    statement_service: Arc<dyn StatementService + Send + Sync>,
}

impl ParserServiceXslxImpl {
    pub fn new(
        statement_service: Arc<dyn StatementService + Send + Sync>,
    ) -> ParserServiceXslxImpl {
        ParserServiceXslxImpl { statement_service }
    }
}

impl ParserService for ParserServiceXslxImpl {
    fn parse_file(&self, filename: String, data: Vec<u8>) -> Result<ParsedFile, SdqError> {
        let reader = std::io::Cursor::new(data);

        let mut workbook = Xlsx::new(reader)
            .map_err(|e| SdqError::Parse(format!("Failed to open workbook: {}", e)))?;

        let client = parse_client(filename, &mut workbook)?;
        let (gbo, goals) = parse_gbo(&mut workbook, &client)?;
        let sdq = parse_sdq(
            &mut workbook,
            client.client_id,
            self.statement_service.get_statements(),
        )?;

        Ok(ParsedFile {
            client,
            gbo,
            goals,
            sdq,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdq_model::{
        AceType, CareExperience, Category, Council, DisabilityStatus, DisabilityType,
        EnglishAsAdditionalLanguage, Ethnicity, FundingSource, Gender, Intervention,
        InterventionType, Posture, SdqError, Statement,
    };
    use std::sync::Arc;
    use std::{collections::HashMap, path::Path};

    const MASTER_RECORD_FILE: &str = "Master Data Record 14.09.26 revised.xlsx";

    struct TestStatementService {
        statements: Vec<Statement>,
    }

    impl StatementService for TestStatementService {
        fn get_statement(&self, key: &str) -> Result<&Statement, SdqError> {
            self.statements
                .iter()
                .find(|statement| statement.key == key)
                .ok_or_else(|| SdqError::InvalidInput(format!("Unknown statement: {key}")))
        }

        fn get_statements(&self) -> &[Statement] {
            &self.statements
        }

        fn get_categories(&self) -> &[Category] {
            &[]
        }
    }

    fn parser_test_statements() -> Vec<Statement> {
        (1..=25)
            .map(|order| Statement {
                order,
                key: format!("TEST_STATEMENT_{order}"),
                category: Category {
                    category: "Emotional".into(),
                    posture: Posture::Internalising,
                },
                description: None,
                is_true_positive: false,
            })
            .collect()
    }

    fn parse_example_workbook(filename: &str) -> ParsedFile {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../example-spreadsheets")
            .join(filename);
        let data = std::fs::read(path).expect("example workbook should be readable");

        ParserServiceXslxImpl::new(Arc::new(TestStatementService {
            statements: parser_test_statements(),
        }))
        .parse_file(filename.to_string(), data)
        .expect("example workbook should parse")
    }

    #[test]
    fn parses_original_test_workbook() {
        let parsed = parse_example_workbook("Test File 1.xlsx");

        assert_eq!(parsed.client.code_name.as_deref(), Some("Test File 1.xlsx"));
        assert_eq!(
            parsed.client.date_of_birth,
            Some(chrono::NaiveDate::from_ymd_opt(1983, 8, 1).unwrap())
        );
        assert_eq!(parsed.client.gender, Some(Gender::Male));
        assert_eq!(parsed.client.council, Some(Council::GloucesterCity));
        assert_eq!(parsed.client.ethnicity, Some(Ethnicity::WhiteBritish));
        assert_eq!(parsed.client.eal, Some(EnglishAsAdditionalLanguage::No));
        assert_eq!(
            parsed.client.disability_status,
            Some(DisabilityStatus::Disability)
        );
        assert_eq!(
            parsed.client.disability_types,
            vec![DisabilityType::Sensory]
        );
        assert_eq!(
            parsed.client.care_experience,
            Some(CareExperience::YesAdopted)
        );
        assert_eq!(
            parsed.client.interventions,
            vec![
                Intervention {
                    r#type: InterventionType::CPRT.to_string(),
                    sessions: 0,
                },
                Intervention {
                    r#type: InterventionType::PTP.to_string(),
                    sessions: 0,
                },
                Intervention {
                    r#type: InterventionType::IA.to_string(),
                    sessions: 0,
                },
                Intervention {
                    r#type: InterventionType::CPRT.to_string(),
                    sessions: 0,
                },
            ]
        );
        let expected_aces: HashMap<AceType, i32> = [(AceType::Generic, 3)].into_iter().collect();
        assert_eq!(parsed.client.aces, expected_aces);
        assert_eq!(parsed.client.funding_sources, vec![FundingSource::ASGSF]);
    }

    #[test]
    fn parses_revised_test_workbook() {
        let parsed = parse_example_workbook("Master Data Record for 09.05.26 Revised.xlsx");

        assert_eq!(
            parsed.client.code_name.as_deref(),
            Some("Master Data Record for 09.05.26 Revised.xlsx")
        );
        assert_eq!(
            parsed.client.date_of_birth,
            Some(chrono::NaiveDate::from_ymd_opt(1983, 8, 16).unwrap())
        );
        assert_eq!(parsed.client.gender, Some(Gender::NonBinary));
        assert_eq!(parsed.client.council, Some(Council::ForestOfDean));
        assert_eq!(parsed.client.ethnicity, Some(Ethnicity::Asian));
        assert_eq!(parsed.client.eal, Some(EnglishAsAdditionalLanguage::No));
        assert_eq!(
            parsed.client.disability_status,
            Some(DisabilityStatus::Disability)
        );
        assert_eq!(
            parsed.client.disability_types,
            vec![
                DisabilityType::Learning,
                DisabilityType::CognitiveOrMemory,
                DisabilityType::MentalHealthCondition
            ]
        );
        assert_eq!(
            parsed.client.care_experience,
            Some(CareExperience::YesAdopted)
        );
        assert_eq!(
            parsed.client.interventions,
            vec![
                Intervention {
                    r#type: InterventionType::CCPT.to_string(),
                    sessions: 3,
                },
                Intervention {
                    r#type: InterventionType::PTP.to_string(),
                    sessions: 2,
                },
                Intervention {
                    r#type: InterventionType::CPRT.to_string(),
                    sessions: 8,
                },
                Intervention {
                    r#type: InterventionType::IA.to_string(),
                    sessions: 4,
                },
            ]
        );
        let expected_aces: HashMap<AceType, i32> = [
            (AceType::Generic, 6),
            (AceType::Community, 4),
            (AceType::SocioEconomic, 2),
            (AceType::Health, 8),
            (AceType::Bereavement, 4),
            (AceType::ChildWelfare, 10),
        ]
        .into_iter()
        .collect();
        assert_eq!(parsed.client.aces, expected_aces);
    }

    #[test]
    fn extracts_sdq_periods_from_java_test_workbook() {
        let parsed = parse_example_workbook("MasterDataRecordFor28_6.xlsx");

        assert_eq!(parsed.sdq.len(), 2);
    }

    #[test]
    fn parses_master_record_client_demographics() {
        let parsed = parse_example_workbook(MASTER_RECORD_FILE);

        assert_eq!(parsed.client.code_name.as_deref(), Some(MASTER_RECORD_FILE));
        assert_eq!(
            parsed.client.date_of_birth,
            Some(chrono::NaiveDate::from_ymd_opt(2009, 8, 16).unwrap())
        );
        assert_eq!(parsed.client.gender, Some(sdq_model::Gender::Male));
        assert_eq!(
            parsed.client.council,
            Some(sdq_model::Council::GloucesterCity)
        );
        assert_eq!(parsed.client.ethnicity, Some(sdq_model::Ethnicity::Black));
        assert_eq!(
            parsed.client.eal,
            Some(sdq_model::EnglishAsAdditionalLanguage::Yes)
        );
        assert_eq!(
            parsed.client.disability_status,
            Some(sdq_model::DisabilityStatus::Disability)
        );
        assert_eq!(
            parsed.client.disability_types,
            vec![
                DisabilityType::Learning,
                DisabilityType::CognitiveOrMemory,
                DisabilityType::MentalHealthCondition
            ]
        );
        assert_eq!(
            parsed.client.care_experience,
            Some(sdq_model::CareExperience::YesAdopted)
        );
        assert_eq!(
            parsed.client.interventions,
            vec![
                sdq_model::Intervention {
                    r#type: "CCPT".to_string(),
                    sessions: 3,
                },
                sdq_model::Intervention {
                    r#type: "PTP".to_string(),
                    sessions: 2,
                },
                sdq_model::Intervention {
                    r#type: "CPRT".to_string(),
                    sessions: 8,
                },
                sdq_model::Intervention {
                    r#type: "IA".to_string(),
                    sessions: 4,
                },
            ]
        );
        let expected_aces: HashMap<sdq_model::AceType, i32> = [
            (AceType::Generic, 6),
            (AceType::Community, 4),
            (AceType::SocioEconomic, 2),
            (AceType::Health, 8),
            (AceType::Bereavement, 4),
            (AceType::ChildWelfare, 10),
        ]
        .into_iter()
        .collect();
        assert_eq!(parsed.client.aces, expected_aces);
        assert_eq!(
            parsed.client.funding_sources,
            vec![FundingSource::SocialCare, FundingSource::PupilPremiumPlus,]
        );
    }

    #[test]
    fn parses_master_record_gbo_forms() {
        let parsed = parse_example_workbook(MASTER_RECORD_FILE);

        assert_eq!(parsed.goals.len(), 2);
        assert_eq!(parsed.gbo.len(), 24);
        for assessor in ["Parent1", "Parent2", "School", "Child"] {
            let assessor_submissions: Vec<_> = parsed
                .gbo
                .iter()
                .filter(|submission| {
                    submission
                        .assessor
                        .as_ref()
                        .map(ToString::to_string)
                        .as_deref()
                        == Some(assessor)
                })
                .collect();
            assert_eq!(assessor_submissions.len(), 6);
            for goal in &parsed.goals {
                assert_eq!(
                    assessor_submissions
                        .iter()
                        .filter(|submission| submission.gbo_id == goal.goal_id)
                        .count(),
                    3
                );
            }
        }

        let school_submissions: Vec<_> = parsed
            .gbo
            .iter()
            .filter(|submission| {
                submission
                    .assessor
                    .as_ref()
                    .map(ToString::to_string)
                    .as_deref()
                    == Some("School")
            })
            .collect();
        let expected_school_periods = [
            (chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), [2, 3]),
            (chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(), [4, 6]),
            (chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(), [5, 7]),
        ];
        for (period, expected_scores) in expected_school_periods {
            let mut period_submissions: Vec<_> = school_submissions
                .iter()
                .copied()
                .filter(|submission| submission.period == Some(period))
                .collect();
            period_submissions.sort_by_key(|submission| {
                parsed
                    .goals
                    .iter()
                    .position(|goal| goal.goal_id == submission.gbo_id)
                    .expect("submission should reference a parsed goal")
            });
            let actual_scores: Vec<_> = period_submissions
                .iter()
                .map(|submission| submission.score)
                .collect();

            assert_eq!(actual_scores, expected_scores);
        }
    }
}
