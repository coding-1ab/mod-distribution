// YApi QuickType插件生成，具体参考文档:https://plugins.jetbrains.com/plugin/18847-yapi-quicktype/documentation

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct CurseRespons {
    #[serde(rename = "data")]
    data: Data,
}

#[derive(Serialize, Deserialize)]
pub struct Data {
    #[serde(rename = "isAvailable")]
    is_available: bool,

    #[serde(rename = "fileName")]
    file_name: String,

    #[serde(rename = "gameVersions")]
    game_versions: Vec<String>,

    #[serde(rename = "displayName")]
    display_name: String,

    #[serde(rename = "sortableGameVersions")]
    sortable_game_versions: Vec<SortableGameVersion>,

    #[serde(rename = "downloadUrl")]
    download_url: String,

    #[serde(rename = "exposeAsAlternative")]
    expose_as_alternative: bool,

    #[serde(rename = "modId")]
    mod_id: i64,

    #[serde(rename = "fileSizeOnDisk")]
    file_size_on_disk: i64,

    #[serde(rename = "fileStatus")]
    file_status: i64,

    #[serde(rename = "isServerPack")]
    is_server_pack: bool,

    #[serde(rename = "releaseType")]
    release_type: i64,

    #[serde(rename = "parentProjectFileId")]
    parent_project_file_id: i64,

    #[serde(rename = "alternateFileId")]
    alternate_file_id: i64,

    #[serde(rename = "id")]
    id: i64,

    #[serde(rename = "fileLength")]
    file_length: i64,

    #[serde(rename = "serverPackFileId")]
    server_pack_file_id: i64,

    #[serde(rename = "gameId")]
    game_id: i64,

    #[serde(rename = "fileDate")]
    file_date: String,

    #[serde(rename = "modules")]
    modules: Vec<Module>,

    #[serde(rename = "dependencies")]
    dependencies: Vec<Dependency>,

    #[serde(rename = "fileFingerprint")]
    file_fingerprint: i64,

    #[serde(rename = "earlyAccessEndDate")]
    early_access_end_date: String,

    #[serde(rename = "isEarlyAccessContent")]
    is_early_access_content: bool,

    #[serde(rename = "hashes")]
    hashes: Vec<Hash>,

    #[serde(rename = "downloadCount")]
    download_count: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Dependency {
    #[serde(rename = "relationType")]
    relation_type: i64,

    #[serde(rename = "modId")]
    mod_id: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Hash {
    #[serde(rename = "value")]
    value: String,

    #[serde(rename = "algo")]
    algo: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Module {
    #[serde(rename = "name")]
    name: String,

    #[serde(rename = "fingerprint")]
    fingerprint: i64,
}

#[derive(Serialize, Deserialize)]
pub struct SortableGameVersion {
    #[serde(rename = "gameVersionPadded")]
    game_version_padded: String,

    #[serde(rename = "gameVersion")]
    game_version: String,

    #[serde(rename = "gameVersionReleaseDate")]
    game_version_release_date: String,

    #[serde(rename = "gameVersionName")]
    game_version_name: String,

    #[serde(rename = "gameVersionTypeId")]
    game_version_type_id: i64,
}
