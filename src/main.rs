mod curse_response;
mod curse_url;
mod registry;

#[macro_use]
extern crate rocket;

use std::{env, fs};
use std::env::VarError;
use crate::curse_response::CurseResponse;
use crate::curse_url::CurseUrl;
use crate::registry::{ModSource, Registry};
use reqwest::{Client, Method};
use rocket::State;
use rocket::fs::NamedFile;
use rocket::http::Status;
use rocket::serde::json::Json;
use std::path::{Path};

struct SharedState {
    registry: Registry,
    built_base_path: String,
    curse_handler: Option<CurseHandler>,
    extra_mods: Vec<ModSource>,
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
    let extra_mods: Vec<ModSource> = {
        let path = args
            .iter()
            .position(|arg| arg == "--extras")
            .and_then(|i| args.get(i + 1))
            .cloned()
            .unwrap_or(String::from("./extras.json"));

        let contents = fs::read_to_string(path).unwrap();
        rocket::serde::json::from_str(&contents).unwrap()
    };

    let curse_handler = curse_key.map(|key| CurseHandler {
        key,
        client: Client::default(),
    });
    let registry = Registry::generate(&built_base_path).await.unwrap();
    let shared = SharedState {
        registry,
        built_base_path,
        curse_handler,
        extra_mods,
    };

    rocket::build()
        .mount("/built", routes![send_built_mods])
        .mount("/curseforge", routes![get_curse_url])
        .mount("/registry.json", routes![registry_json])
        .manage(shared)
}

#[get("/registry.json")]
fn registry_json(state: &State<SharedState>) -> Json<Registry> {
    Json(state.registry.clone())
}

#[get("/curseforge/<project_id>/<file_id>")]
async fn get_curse_url(
    project_id: u64,
    file_id: u64,
    shared: &State<SharedState>,
) -> Result<Json<CurseUrl>, Status> {
    let Some(curse_handler) = &shared.curse_handler else {
        return Err(Status::NotFound);
    };

    // Only download recognized mods
    if !shared.extra_mods.iter().any(|extra| {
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

    let curse_response = match curse_handler
        .client
        .request(
            Method::GET,
            format!(
                "https://api.curseforge.com/v1/mods/{}/files/{}",
                project_id, file_id
            ),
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
    }.clone();
    let url = file_info.data.download_url;

    Ok(Json(CurseUrl { url, hash }))
}

#[get("/built/<file_name>")]
async fn send_built_mods(file_name: &str, shared: &State<SharedState>) -> Option<NamedFile> {
    let path = Path::new(&shared.built_base_path).join(file_name);
    NamedFile::open(path).await.ok()
}
