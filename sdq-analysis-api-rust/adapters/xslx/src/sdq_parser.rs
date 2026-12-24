use std::io::Cursor;

use calamine::{DataType, Reader, Xlsx};
use chrono::Local;
use sdq_model::{
    Assessor, ReportingPeriod, SdqError, SdqReportingPeriod, SdqScore, SdqSubmission, Statement,
};
use uuid::Uuid;

use crate::xslx_utils::{excel_cell_to_date, get_cell_number};

const SHEET_NAME_PREFIX: &str = "SDQ Period";
const SCORE_COLUMNS: [usize; 3] = [4, 5, 6];
const ASSESSOR_ROWS: [(Assessor, usize); 4] = [
    (Assessor::Parent1, 11),
    (Assessor::Parent2, 44),
    (Assessor::School, 75),
    (Assessor::Child, 105),
];

pub fn parse_sdq(
    workbook: &mut Xlsx<Cursor<Vec<u8>>>,
    client_id: Uuid,
    statements: &[Statement],
) -> Result<Vec<SdqReportingPeriod>, SdqError> {
    let sheet_names = workbook.sheet_names().to_vec();
    let mut periods = Vec::new();

    for sheet_name in sheet_names
        .into_iter()
        .filter(|name| name.starts_with(SHEET_NAME_PREFIX))
    {
        let sheet = workbook
            .worksheet_range(&sheet_name)
            .ok_or_else(|| SdqError::Parse(format!("Could not read SDQ sheet {sheet_name}")))?
            .map_err(|e| SdqError::Parse(format!("Invalid SDQ sheet {sheet_name}: {e}")))?;
        let rows: Vec<&[DataType]> = sheet.rows().collect();
        let (first_row, first_column) = sheet.start().unwrap_or((0, 0));
        let first_row = first_row as usize;
        let first_column = first_column as usize;
        let period_id = Uuid::new_v4();
        let mut submissions = std::collections::HashMap::new();

        for (assessor, first_statement_row) in ASSESSOR_ROWS.iter() {
            let scores = statements
                .iter()
                .enumerate()
                .map(|(index, statement)| {
                    let row = first_statement_row + index;
                    let score = SCORE_COLUMNS
                        .iter()
                        .map(|column| {
                            cell_at(&rows, first_row, first_column, row, *column)
                                .and_then(get_cell_number)
                                .unwrap_or(0) as i64
                        })
                        .sum();

                    SdqScore {
                        statement: statement.key.clone(),
                        score,
                    }
                })
                .collect();

            submissions.insert(
                assessor.clone(),
                SdqSubmission {
                    period_id,
                    assessor: assessor.clone(),
                    scores,
                },
            );
        }

        let period_date = cell_at(&rows, first_row, first_column, 5, 3)
            .and_then(excel_cell_to_date)
            .unwrap_or_else(|| Local::now().date_naive());
        let period = SdqReportingPeriod {
            period: ReportingPeriod {
                client_id,
                period_id,
                period: period_date,
            },
            sdq: submissions,
        };
        if period
            .sdq
            .values()
            .flat_map(|submission| &submission.scores)
            .any(|score| score.score != 0)
        {
            periods.push(period);
        }
    }

    Ok(periods)
}

fn cell_at<'a>(
    rows: &[&'a [DataType]],
    first_row: usize,
    first_column: usize,
    row: usize,
    column: usize,
) -> Option<&'a DataType> {
    let row = rows.get(row.checked_sub(first_row)?)?;
    row.get(column.checked_sub(first_column)?)
}
