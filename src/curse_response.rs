use rocket::serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct CurseResponse {
    #[serde(rename = "data")]
    pub data: Data,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct Data {
    #[serde(rename = "isAvailable")]
    pub is_available: bool,

    #[serde(rename = "fileName")]
    pub file_name: String,

    #[serde(rename = "displayName")]
    pub display_name: String,

    #[serde(rename = "downloadUrl")]
    pub download_url: String,

    #[serde(rename = "modId")]
    pub mod_id: i64,

    #[serde(rename = "id")]
    pub id: i64,

    #[serde(rename = "fileLength")]
    pub file_length: i64,

    #[serde(rename = "hashes")]
    pub hashes: Vec<Hash>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct Hash {
    #[serde(rename = "value")]
    pub value: String,

    #[serde(rename = "algo")]
    pub algo: i64,
}
