use std::fmt;
use serde::{ Serialize, Deserialize };

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct HALDoc {
    docid: String,
    label_s: Option<String>,
    uri_s: Option<String>
}

impl HALDoc {
    pub fn new(docid: String, label_s: Option<String>, uri_s: Option<String>) -> HALDoc {
        HALDoc {
            docid,
            label_s,
            uri_s
        }
    }

    pub fn get_docid(&self) -> &str {
        &self.docid
    }

    pub fn get_label_s(&self) -> Option<String> {
        self.label_s.clone()
    }

    pub fn get_uri_s(&self) -> Option<String> {
        self.uri_s.clone()
    }
}

impl fmt::Display for HALDoc {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}



