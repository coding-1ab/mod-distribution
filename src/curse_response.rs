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

    #[serde(rename = "gameVersions")]
    pub game_versions: Vec<String>,

    #[serde(rename = "displayName")]
    pub display_name: String,

    #[serde(rename = "sortableGameVersions")]
    pub sortable_game_versions: Vec<SortableGameVersion>,

    #[serde(rename = "downloadUrl")]
    pub download_url: String,

    #[serde(rename = "exposeAsAlternative")]
    pub expose_as_alternative: bool,

    #[serde(rename = "modId")]
    pub mod_id: i64,

    #[serde(rename = "fileSizeOnDisk")]
    pub file_size_on_disk: i64,

    #[serde(rename = "fileStatus")]
    pub file_status: i64,

    #[serde(rename = "isServerPack")]
    pub is_server_pack: bool,

    #[serde(rename = "releaseType")]
    pub release_type: i64,

    #[serde(rename = "parentProjectFileId")]
    pub parent_project_file_id: i64,

    #[serde(rename = "alternateFileId")]
    pub alternate_file_id: i64,

    #[serde(rename = "id")]
    pub id: i64,

    #[serde(rename = "fileLength")]
    pub file_length: i64,

    #[serde(rename = "serverPackFileId")]
    pub server_pack_file_id: i64,

    #[serde(rename = "gameId")]
    pub game_id: i64,

    #[serde(rename = "fileDate")]
    pub file_date: String,

    #[serde(rename = "modules")]
    pub modules: Vec<Module>,

    #[serde(rename = "dependencies")]
    pub dependencies: Vec<Dependency>,

    #[serde(rename = "fileFingerprint")]
    pub file_fingerprint: i64,

    #[serde(rename = "earlyAccessEndDate")]
    pub early_access_end_date: String,

    #[serde(rename = "isEarlyAccessContent")]
    pub is_early_access_content: bool,

    #[serde(rename = "hashes")]
    pub hashes: Vec<Hash>,

    #[serde(rename = "downloadCount")]
    pub download_count: i64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct Dependency {
    #[serde(rename = "relationType")]
    pub relation_type: i64,

    #[serde(rename = "modId")]
    pub mod_id: i64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct Hash {
    #[serde(rename = "value")]
    pub value: String,

    #[serde(rename = "algo")]
    pub algo: i64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct Module {
    #[serde(rename = "name")]
    pub name: String,

    #[serde(rename = "fingerprint")]
    pub fingerprint: i64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct SortableGameVersion {
    #[serde(rename = "gameVersionPadded")]
    pub game_version_padded: String,

    #[serde(rename = "gameVersion")]
    pub game_version: String,

    #[serde(rename = "gameVersionReleaseDate")]
    pub game_version_release_date: String,

    #[serde(rename = "gameVersionName")]
    pub game_version_name: String,

    #[serde(rename = "gameVersionTypeId")]
    pub game_version_type_id: i64,
}
