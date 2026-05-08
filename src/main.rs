mod curse_response;
mod curse_download;
mod registry;

#[macro_use]
extern crate rocket;

use crate::curse_response::CurseResponse;
use crate::curse_download::CurseDownloadInfo;
use crate::registry::{ModSource, Registry};
use reqwest::{Client, Method};
use rocket::State;
use rocket::fs::NamedFile;
use rocket::http::Status;
use rocket::serde::json::Json;
use std::env;
use std::env::VarError;
use std::path::Path;
use rocket::serde::Deserialize;

struct SharedState {
    registry: Registry,
    built_base_path: String,
    curse_handler: Option<CurseHandler>,
}

struct CurseHandler {
    key: String,
    client: Client,
}

#[launch]
async fn rocket() -> _ {
    let curse_key = match env::var("CURSEFORGE_API") {
        Ok(v) => Some(v),
        Err(e) => match e {
            VarError::NotPresent => {
                rocket::warn!(
                    "CURSEFORGE_API environment variable not found.\
                     Disabling Curseforge Redirection"
                );
                None
            }
            VarError::NotUnicode(var) => {
                panic!("{:?} is not valid unicode", var);
            }
        },
    };
    let args: Vec<_> = env::args().collect();
    let built_base_path = args
        .iter()
        .position(|arg| arg == "--built")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or(String::from("./built"));

    let registry = Registry::generate(&built_base_path).await.unwrap();
    let random_curse_entry = registry.random_curse_entry();

    let curse_handler = match random_curse_entry {
        None => None,
        Some((project_id, file_id)) => {
            let curse_key = curse_key.expect("Curse Forge entry detected. Curse Forge API key is required!");
            let client = Client::default();

            let test_url = format!(
                "https://api.curseforge.com/v1/mods/{project_id}/files/{file_id}/download-url"
            );

            #[derive(Deserialize, Debug)]
            #[serde(crate = "rocket::serde")]
            #[expect(unused)]
            struct DownloadURLTest {
                data: String
            }

            let _: DownloadURLTest = client
                .get(test_url)
                .header("x-api-key", &curse_key)
                .header("Accept", "application/json")
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();

            Some(CurseHandler {
                key: curse_key,
                client,
            })
        }
    };
    let shared = SharedState {
        registry,
        built_base_path,
        curse_handler,
    };

    rocket::build()
        .mount("/built", routes![send_built_mods])
        .mount("/curseforge", routes![get_curse_url])
        .mount("/registry.json", routes![registry_json])
        .mount("/", routes![registry_json])
        .manage(shared)
}

#[get("/")]
fn registry_json(state: &State<SharedState>) -> Json<Registry> {
    Json(state.registry.clone())
}

#[get("/<project_id>/<file_id>")]
async fn get_curse_url(
    project_id: u64,
    file_id: u64,
    shared: &State<SharedState>,
) -> Result<Json<CurseDownloadInfo>, Status> {
    let Some(curse_handler) = &shared.curse_handler else {
        return Err(Status::NotFound);
    };

    // Only download recognized mods
    if !shared.registry.extra_mods.iter().any(|extra| {
        let ModSource::CurseForge {
            project_id: extra_project,
            file_id: extra_file,
        } = extra
        else {
            return false;
        };

        *extra_project == project_id && *extra_file == file_id
    }) {
        return Err(Status::NotFound);
    }

    let url = format!(
        "https://api.curseforge.com/v1/mods/{}/files/{}",
        project_id, file_id
    );
    let curse_response = match curse_handler
        .client
        .request(
            Method::GET,
            url,
        )
        .header("x-api-key", &curse_handler.key)
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(v) => v,
        Err(e) => {
            rocket::error!("{:?}", e);
            return Err(Status::InternalServerError);
        }
    };

    let file_info: CurseResponse = match curse_response.json().await {
        Ok(v) => v,
        Err(e) => {
            rocket::error!("{:?}", e);
            return Err(Status::InternalServerError);
        }
    };

    if !file_info.data.is_available {
        return Err(Status::NotFound);
    }

    let hash = match file_info
        .data
        .hashes
        .iter()
        .find(|hash| {
            // Sha1 == 1
            // Md5 == 2
            hash.algo == 1
        })
        .map(|hash| &hash.value)
    {
        Some(v) => v,
        None => {
            rocket::error!(
                "Curseforge did not provide sha1 hash! Received file info: {:?}",
                file_info
            );
            return Err(Status::InternalServerError);
        }
    }
    .clone();
    let url = file_info.data.download_url;
    let file_name = file_info.data.file_name;

    Ok(Json(CurseDownloadInfo { file_name, url, hash }))
}

#[get("/<file_name>")]
async fn send_built_mods(file_name: &str, shared: &State<SharedState>) -> Option<NamedFile> {
    let path = Path::new(&shared.built_base_path).join(file_name);
    NamedFile::open(path).await.ok()
}
