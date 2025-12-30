use crate::haldoc::HALDoc;
use serde::{ Serialize, Deserialize };

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    num_found: i64,
    start: i64,
    docs: Vec<HALDoc>,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct HALDocs {
    response: Response,
}
impl HALDocs {
    pub fn haldocs(&self) -> &Vec<HALDoc> {
        &self.response.docs
    }
    pub fn num_found(&self) -> i64 {
        self.response.num_found
    }
    pub fn start(&self) -> i64 {
        self.response.start
    }
}
