use serde::{Serialize,Deserialize};
#[derive(Debug,Serialize,Deserialize)]
pub struct Job { pub id: String, pub state: String }
