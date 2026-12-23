use std::{collections::HashMap, io::Cursor};

use calamine::{DataType, Reader, Xlsx};
use chrono::NaiveDate;
use sdq_model::{Assessor, GboSubmission, Goal, GoalType, SdqClient, SdqError};
use strum::IntoEnumIterator;
use uuid::Uuid;

use crate::xslx_utils::{excel_cell_to_date, get_cell_number};

const SHEET_NAME: &str = "Goal Based Outcomes (GBO)";
const NUMBER_GOALS: usize = 6;
const NUMBER_PERIODS: usize = 18;
const DATE_COLUMN: usize = 3;
const FIRST_GOAL_COLUMN: usize = 4;

struct AssessorForm {
    assessor: Assessor,
    first_period_row: usize,
}

struct GboParsedScore {
    goal_type: Option<GoalType>,
    index: usize,
    score: i32,
}

struct GboParsedPeriod {
    assessor: Assessor,
    period: NaiveDate,
    scores: Vec<GboParsedScore>,
}

pub fn parse_gbo(
    workbook: &mut Xlsx<Cursor<Vec<u8>>>,
    client: &SdqClient,
) -> Result<(Vec<GboSubmission>, Vec<Goal>), SdqError> {
    let sheet = workbook
        .worksheet_range(SHEET_NAME)
        .ok_or_else(|| SdqError::Parse("Could not find Goal Based Outcomes Sheet".into()))?
        .map_err(|e| SdqError::Parse(format!("Invalid GBO sheet: {e}")))?;
    let rows: Vec<&[DataType]> = sheet.rows().collect();
    let (first_row, first_column) = sheet.start().unwrap_or((0, 0));
    let first_row = first_row as usize;
    let first_column = first_column as usize;
    let date_column = DATE_COLUMN.checked_sub(first_column).ok_or_else(|| {
        SdqError::Parse("GBO sheet range starts after its period date column".into())
    })?;
    let first_goal_column = FIRST_GOAL_COLUMN.checked_sub(first_column).ok_or_else(|| {
        SdqError::Parse("GBO sheet range starts after its goal score columns".into())
    })?;

    let assessor_forms = [
        AssessorForm {
            assessor: Assessor::Parent1,
            first_period_row: 12,
        },
        AssessorForm {
            assessor: Assessor::Parent2,
            first_period_row: 35,
        },
        AssessorForm {
            assessor: Assessor::School,
            first_period_row: 58,
        },
        AssessorForm {
            assessor: Assessor::Child,
            first_period_row: 81,
        },
    ];

    let mut parsed_periods = Vec::new();
    for form in assessor_forms {
        let type_row = form
            .first_period_row
            .checked_sub(2)
            .and_then(|row| row.checked_sub(first_row))
            .and_then(|row| rows.get(row))
            .copied();
        let Some(first_period_row) = form.first_period_row.checked_sub(first_row) else {
            continue;
        };
        for period_index in 0..NUMBER_PERIODS {
            let Some(row) = rows.get(first_period_row + period_index) else {
                continue;
            };
            let Some(period) = row.get(date_column).and_then(excel_cell_to_date) else {
                continue;
            };

            let scores = (0..NUMBER_GOALS)
                .filter_map(|goal_index| {
                    let column = first_goal_column + goal_index;
                    let score = row.get(column).and_then(get_cell_number)?;
                    let goal_type = type_row
                        .and_then(|type_row| type_row.get(column))
                        .and_then(parse_goal_type);

                    Some(GboParsedScore {
                        goal_type,
                        index: goal_index + 1,
                        score,
                    })
                })
                .collect();

            parsed_periods.push(GboParsedPeriod {
                assessor: form.assessor.clone(),
                period,
                scores,
            });
        }
    }

    let mut goal_types = HashMap::new();
    let mut goal_indices = Vec::new();
    for score in parsed_periods.iter().flat_map(|period| &period.scores) {
        goal_indices.push(score.index);
        if let Some(goal_type) = &score.goal_type {
            goal_types
                .entry(score.index)
                .or_insert_with(|| goal_type.clone());
        }
    }
    goal_indices.sort_unstable();
    goal_indices.dedup();

    let mut goal_ids = HashMap::new();
    let goals = goal_indices
        .into_iter()
        .map(|index| {
            let goal_id = Uuid::new_v4();
            goal_ids.insert(index, goal_id);

            Goal {
                client_id: Some(client.client_id),
                goal_id: Some(goal_id),
                r#type: goal_types.get(&index).cloned(),
                description: Some(format!(
                    "Goal {index} for {}",
                    client.code_name.as_deref().unwrap_or_default()
                )),
            }
        })
        .collect();

    let mut submissions = Vec::new();
    for parsed_period in parsed_periods {
        for score in parsed_period.scores {
            let goal_id = goal_ids.get(&score.index).copied().ok_or_else(|| {
                SdqError::InternalError(format!(
                    "Could not find goal ID for GBO goal {}",
                    score.index
                ))
            })?;
            submissions.push(GboSubmission {
                gbo_id: Some(goal_id),
                period: Some(parsed_period.period),
                assessor: Some(parsed_period.assessor.clone()),
                score: score.score,
            });
        }
    }

    Ok((submissions, goals))
}

fn parse_goal_type(cell: &DataType) -> Option<GoalType> {
    let value = cell.get_string()?.trim();
    if value.is_empty() {
        return None;
    }

    Some(
        GoalType::iter()
            .find(|goal_type| goal_type.to_string() == value)
            .unwrap_or_else(GoalType::default_value),
    )
}
