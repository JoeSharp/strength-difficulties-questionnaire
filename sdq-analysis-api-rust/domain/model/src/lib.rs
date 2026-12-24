use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};
use uuid::Uuid;

#[derive(Debug)]
pub enum SdqError {
    InvalidInput(String),
    InternalError(String),
    NotImplemented,
    Parse(String),
    Db(String),
}

#[derive(Serialize)]
pub struct DemographicCount {
    pub option: String,
    pub count: i64,
    pub percentage: f64,
}

#[derive(Serialize)]
pub struct DemographicReport {
    pub counts: Vec<DemographicCount>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GoalType {
    #[strum(serialize = "EMOTIONAL", to_string = "Emotional")]
    Emotional,
    #[strum(serialize = "BEHAVIOURAL", to_string = "Behavioural")]
    Behavioural,
    #[strum(serialize = "RELATIONAL", to_string = "Relational")]
    Relational,
    #[strum(serialize = "REGULATORY_CAPACITY", to_string = "Regulatory Capacity")]
    RegulatoryCapacity,
    #[strum(serialize = "TRAUMA_RECOVERY", to_string = "Trauma Recovery")]
    TraumaRecovery,
    #[strum(
        serialize = "SELF_ESTEEM_CONFIDENCE",
        to_string = "Self Esteem/Confidence"
    )]
    SelfEsteemConfidence,
    #[strum(serialize = "UNKNOWN", to_string = "Unknown")]
    Unknown,
}

impl Default for GoalType {
    fn default() -> GoalType {
        GoalType::Unknown
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
pub enum Posture {
    Internalising,
    Externalising,
    ProSocial,
    Unknown,
}

impl Default for Posture {
    fn default() -> Posture {
        Posture::Unknown
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Gender {
    #[strum(serialize = "MALE", to_string = "Male")]
    Male,

    #[strum(serialize = "FEMALE", to_string = "Female")]
    Female,

    #[strum(serialize = "NON_BINARY", to_string = "Non-Binary")]
    NonBinary,

    #[strum(serialize = "OTHER", to_string = "Other")]
    Other,

    #[strum(serialize = "PREFER_NOT_TO_SAY", to_string = "Prefer Not To Say")]
    PreferNotToSay,
}

impl Default for Gender {
    fn default() -> Gender {
        Gender::PreferNotToSay
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Council {
    #[strum(serialize = "CHELTENHAM", to_string = "Cheltenham")]
    Cheltenham,
    #[strum(serialize = "GLOUCESTER_CITY", to_string = "Gloucester City")]
    GloucesterCity,
    #[strum(serialize = "STROUD", to_string = "Stroud")]
    Stroud,
    #[strum(serialize = "TEWKESBURY", to_string = "Tewksbury")]
    Tewksbury,
    #[strum(serialize = "FOREST_OF_DEAN", to_string = "Forest of Dean")]
    ForestOfDean,
    #[strum(serialize = "NORTH_COTSWOLDS", to_string = "North Cotswolds")]
    NorthCotswolds,
    #[strum(serialize = "OUT_OF_COUNTY", to_string = "Out of County")]
    OutOfCounty,
    #[strum(serialize = "UNKNOWN", to_string = "Unknown")]
    Unknown,
}
impl Default for Council {
    fn default() -> Council {
        Council::Unknown
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Ethnicity {
    #[strum(serialize = "WHITE_BRITISH", to_string = "White British")]
    WhiteBritish,
    #[strum(serialize = "WHITE_EUROPEAN", to_string = "White European")]
    WhiteEuropean,
    #[strum(serialize = "MIXED", to_string = "Mixed")]
    Mixed,
    #[strum(serialize = "ASIAN", to_string = "Asian/Asian British")]
    Asian,
    #[strum(
        serialize = "BLACK",
        to_string = "Black/African/Caribbean/Black British"
    )]
    Black,
    #[strum(serialize = "TRAVELLER", to_string = "Traveller")]
    Traveller,
    #[strum(serialize = "OTHER", to_string = "Other")]
    Other,
}

impl Default for Ethnicity {
    fn default() -> Ethnicity {
        Ethnicity::Other
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisabilityStatus {
    #[strum(serialize = "DISABILITY", to_string = "Disability")]
    Disability,
    #[strum(serialize = "NO_DISABILITY", to_string = "No Disability")]
    NoDisability,
    #[strum(serialize = "PREFER_NOT_TO_SAY", to_string = "Prefer Not To Say")]
    PreferNotToSay,
}

impl Default for DisabilityStatus {
    fn default() -> DisabilityStatus {
        DisabilityStatus::PreferNotToSay
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisabilityType {
    #[strum(serialize = "PHYSICAL", to_string = "Physical")]
    Physical,
    #[strum(
        serialize = "SENSORY",
        to_string = "Sensory Impairment (e.g. hearing or visual)"
    )]
    Sensory,
    #[strum(serialize = "LEARNING", to_string = "Learning")]
    Learning,
    #[strum(
        serialize = "NEURODIVERSE",
        to_string = "Neurodivergence (e.g. ASD or ADHD)"
    )]
    Neurodiverse,
    #[strum(
        serialize = "MENTAL_HEALTH_CONDITION",
        to_string = "Mental Health Condition"
    )]
    MentalHealthCondition,
    #[strum(serialize = "CHRONIC", to_string = "Long Term or Chronic Illness")]
    Chronic,
    #[strum(
        serialize = "SPEECH_OR_COMMUNICATION",
        to_string = "Speech or Communication"
    )]
    SpeechOrCommunication,
    #[strum(
        serialize = "COGNITIVE_OR_MEMORY",
        to_string = "Cognitive or Memory Impairment"
    )]
    CognitiveOrMemory,
    #[strum(serialize = "OTHER", to_string = "Other")]
    Other,
    #[strum(serialize = "NOT_APPLICABLE", to_string = "N/A")]
    NotApplicable,
}

impl Default for DisabilityType {
    fn default() -> DisabilityType {
        DisabilityType::NotApplicable
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CareExperience {
    #[strum(serialize = "NO", to_string = "No")]
    No,
    #[strum(serialize = "YES_ADOPTED", to_string = "Yes - Adopted")]
    YesAdopted,
    #[strum(serialize = "YES_CHILD_IN_CARE", to_string = "Yes - Child in Care")]
    YesChildInCare,
    SGO,
    #[strum(serialize = "KINSHIP", to_string = "Kinship")]
    Kinship,
    #[strum(serialize = "UNKNOWN", to_string = "Unknown")]
    Unknown,
}

impl Default for CareExperience {
    fn default() -> CareExperience {
        CareExperience::Unknown
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FundingSource {
    EHCP,
    PEP,
    ASGSF,
    TALC,
    #[strum(serialize = "PRIVATE", to_string = "Private")]
    Private,
    #[strum(serialize = "PP+")]
    PupilPremiumPlus,
    #[strum(serialize = "SOCIAL_CARE", to_string = "Social Care")]
    SocialCare,
    #[strum(serialize = "OTHER_CHARITABLE", to_string = "Other Charitable")]
    OtherCharitable,
    #[strum(
        serialize = "SUBSIDISED_SESSION_FUND",
        to_string = "Subsidised Session Fund"
    )]
    SubsidisedSessionFund,
    #[strum(serialize = "PROJECT", to_string = "Project")]
    Project,
    #[strum(serialize = "UNKNOWN", to_string = "Unknown")]
    Unknown,
}

impl Default for FundingSource {
    fn default() -> FundingSource {
        FundingSource::Unknown
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InterventionType {
    CCPT,
    CPRT,
    PTP,
    IA,
    #[strum(serialize = "UNKNOWN", to_string = "Unknown")]
    Unknown,
}

impl Default for InterventionType {
    fn default() -> InterventionType {
        InterventionType::Unknown
    }
}

#[derive(
    PartialEq, Eq, Hash, Debug, Clone, Serialize, Deserialize, EnumIter, EnumString, Display,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AceType {
    #[strum(serialize = "COMMUNITY", to_string = "Community")]
    Community,
    #[strum(serialize = "SOCIO_ECONOMIC", to_string = "Socio-economic")]
    SocioEconomic,
    #[strum(
        serialize = "DISCRIMINATION",
        to_string = "Discrimination & Social Exclusion"
    )]
    Discrimination,
    #[strum(serialize = "HEALTH", to_string = "Health")]
    Health,
    #[strum(serialize = "EDUCATION", to_string = "Education")]
    Education,
    #[strum(serialize = "BEREAVEMENT", to_string = "Bereavement & Loss")]
    Bereavement,
    #[strum(serialize = "DIGITAL_ONLINE", to_string = "Digital/Online Adversities")]
    DigitalOnline,
    #[strum(serialize = "ENVIRONMENTAL", to_string = "Environment Adversities")]
    Environmental,
    #[strum(
        serialize = "CHILD_WELFARE",
        to_string = "Child Welfare or Statutory Intervention Experiences"
    )]
    ChildWelfare,
    #[strum(serialize = "GENERIC", to_string = "Generic")]
    Generic,
}

impl Default for AceType {
    fn default() -> AceType {
        AceType::Generic
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, EnumIter, EnumString, Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EnglishAsAdditionalLanguage {
    #[strum(serialize = "YES", to_string = "Yes")]
    Yes,
    #[strum(serialize = "NO", to_string = "No")]
    No,
    #[strum(serialize = "PREFER_NOT_TO_SAY", to_string = "Prefer Not To Say")]
    PreferNotToSay,
}

impl Default for EnglishAsAdditionalLanguage {
    fn default() -> EnglishAsAdditionalLanguage {
        EnglishAsAdditionalLanguage::PreferNotToSay
    }
}

#[derive(PartialEq, Debug, serde::Deserialize, serde::Serialize)]
pub struct Intervention {
    pub r#type: String,
    pub sessions: i32,
}

#[derive(
    Eq, Hash, PartialEq, Debug, Clone, Serialize, Deserialize, EnumIter, EnumString, Display,
)]
pub enum DemographicField {
    Gender,
    Council,
    Ethnicity,
    EAL,
    #[strum(serialize = "DisabilityStatus", to_string = "Disability Status")]
    DisabilityStatus,
    #[strum(serialize = "DisabilityType", to_string = "Disability Type")]
    DisabilityType,
    #[strum(serialize = "CareExperience", to_string = "Care Experience")]
    CareExperience,
    ACES,
    #[strum(serialize = "InterventionType", to_string = "Intervention Type")]
    InterventionType,
    #[strum(serialize = "FundingSource", to_string = "Funding Source")]
    FundingSource,
}

#[derive(Debug, serde::Deserialize)]
pub struct DemographicFilter {
    pub field: DemographicField,
    pub values: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqClient {
    pub client_id: Uuid,
    pub code_name: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub gender: Option<Gender>,
    pub council: Option<Council>,
    pub ethnicity: Option<Ethnicity>,
    pub eal: Option<EnglishAsAdditionalLanguage>,
    pub disability_status: Option<DisabilityStatus>,
    pub care_experience: Option<CareExperience>,
    pub funding_sources: Vec<FundingSource>,
    pub interventions: Vec<Intervention>,
    pub disability_types: Vec<DisabilityType>,
    pub aces: HashMap<AceType, i32>,
}

#[derive(
    Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize, EnumIter, EnumString, Display,
)]
pub enum Assessor {
    Parent1,
    Parent2,
    School,
    Child,
    Unknown,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GboSubmission {
    pub gbo_id: Option<Uuid>,
    pub period: Option<NaiveDate>,
    pub assessor: Option<Assessor>,
    pub score: i32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    pub client_id: Option<Uuid>,
    pub goal_id: Option<Uuid>,
    pub r#type: Option<GoalType>,
    pub description: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalProgress {
    pub goal: Goal,
    pub assessor: Assessor,
    pub first_score: Option<i32>,
    pub last_score: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportingPeriod {
    pub client_id: Uuid,
    pub period_id: Uuid,
    pub period: NaiveDate,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub category: String,
    pub posture: Posture,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Statement {
    pub order: i64,
    pub key: String,
    pub category: Category,
    pub description: Option<String>,
    pub is_true_positive: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqScore {
    pub statement: String,
    pub score: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqSubmission {
    pub period_id: Uuid,
    pub assessor: Assessor,
    pub scores: Vec<SdqScore>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqSubmissionSummary {
    pub client_id: Uuid,
    pub assessor: Assessor,
    pub period: NaiveDate,
    pub category_sub_totals: HashMap<String, u64>,
    pub posture_sub_totals: HashMap<String, u64>,
    pub total_difficulties: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub last: i64,
    pub delta: i64,
    pub first: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqProgressSummary {
    pub client_id: Uuid,
    pub assessor: Assessor,
    pub category_progress: HashMap<String, Progress>,
    pub posture_progress: HashMap<String, Progress>,
    pub total_difficulties: Progress,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdqReportingPeriod {
    pub period: ReportingPeriod,
    pub sdq: HashMap<Assessor, SdqSubmission>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedFile {
    #[serde(rename = "sdqClient")]
    pub client: SdqClient,
    pub goals: Vec<Goal>,
    pub sdq: Vec<SdqReportingPeriod>,
    pub gbo: Vec<GboSubmission>,
}
