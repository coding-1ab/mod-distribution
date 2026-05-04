use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct CurseDownloadInfo {
    pub file_name: String,
    pub url: String,
    pub hash: String
}
