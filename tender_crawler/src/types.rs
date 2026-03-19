use chrono::NaiveDateTime;

#[derive(Debug, Clone)]
pub struct TenderRecord {
    pub id: i64,
    pub project_name: String,
    pub city: Option<String>,
    pub publish_time: Option<NaiveDateTime>,
    pub winning_company: Option<String>,
    pub winning_amount: Option<String>,
    pub winning_contact: Option<String>,
    pub inserted_time: Option<NaiveDateTime>,
}

