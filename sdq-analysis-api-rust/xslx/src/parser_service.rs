use crate::demographic_parser::parse_client;
use crate::gbo_parser::parse_gbo;
use crate::sdq_parser::parse_sdq;
use calamine::{Reader, Xlsx};
use sdq_model::{ParsedFile, SdqError};
use sdq_service::parser::ParserService;

pub struct ParserServiceXslxImpl {}

impl ParserServiceXslxImpl {
    pub fn new() -> ParserServiceXslxImpl {
        ParserServiceXslxImpl {}
    }
}

impl ParserService for ParserServiceXslxImpl {
    fn parse_file(&self, filename: String, data: Vec<u8>) -> Result<ParsedFile, SdqError> {
        let reader = std::io::Cursor::new(data);

        let mut workbook = Xlsx::new(reader)
            .map_err(|e| SdqError::Parse(format!("Failed to open workbook: {}", e)))?;

        let client = parse_client(filename, &mut workbook)?;
        let (gbo, goals) = parse_gbo(&mut workbook)?;
        let sdq = parse_sdq(&mut workbook)?;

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
    use sdq_model::DisabilityType::{CognitiveOrMemory, MentalHealthCondition};

    use super::*;
    use std::{collections::HashMap, path::Path};

    #[test]
    fn parses_master_record_workbook_into_structure() {
        let filename = "Master Data Record 14.09.26 revised.xlsx";
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../example-spreadsheets")
            .join(filename);
        let data = std::fs::read(path).expect("example workbook should be readable");

        let parsed = ParserServiceXslxImpl::new()
            .parse_file(filename.to_string(), data)
            .expect("example workbook should parse");

        assert_eq!(parsed.client.code_name.as_deref(), Some(filename));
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
                sdq_model::DisabilityType::Learning,
                CognitiveOrMemory,
                MentalHealthCondition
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
            (sdq_model::AceType::Generic, 6),
            (sdq_model::AceType::Community, 4),
            (sdq_model::AceType::SocioEconomic, 2),
            (sdq_model::AceType::Health, 8),
            (sdq_model::AceType::Bereavement, 4),
            (sdq_model::AceType::ChildWelfare, 10),
        ]
        .into_iter()
        .collect();
        assert_eq!(parsed.client.aces, expected_aces);
        assert_eq!(
            parsed.client.funding_sources,
            vec![
                sdq_model::FundingSource::SocialCare,
                sdq_model::FundingSource::PupilPremiumPlus,
            ]
        );
    }
}
