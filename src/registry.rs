use rocket::serde::{Deserialize, Serialize};
use rocket::tokio::fs;
use serde_hex::{Compact, SerHex};
use std::io;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "rocket::serde")]
pub struct Registry {
    pub built_mods: Vec<ModEntry>,
    pub extra_mods: Vec<ModSource>,
    pub updater: ModEntry
}

impl Registry {
    pub async fn generate(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut dirs = fs::read_dir(&path).await?;
        let mut files = vec![];
        loop {
            let Some(file) = dirs.next_entry().await? else {
                break;
            };

            if !file.path().is_file() {
                continue;
            }

            files.push(file.file_name().into_string().unwrap());
        }

        let asset_sources: Vec<_> = files
            .iter()
            .filter(|file| file.ends_with(".assetSource"))
            .collect();
        let mods: Vec<_> = files.iter().filter(|file| file.ends_with(".jar")).collect();
        let mut built_mods = vec![];
        let mut updater = None;

        for mod_file in mods {
            if mod_file.contains("fabric") {
                continue;
            }

            let asset_source = asset_sources
                .iter()
                .filter(|source| {
                    mod_file
                        .strip_suffix(".jar")
                        .unwrap()
                        .starts_with(source.strip_suffix(".assetSource").unwrap())
                })
                .max_by_key(|v| v.len());

            let asset_source = match asset_source {
                Some(source) => {
                    let contents = fs::read_to_string(path.as_ref().join(source)).await?;
                    Some(Self::parse_mod_source(&contents))
                }
                None => None,
            };

            let mod_path = path.as_ref().join(mod_file);
            let mod_file_contents = fs::read(&mod_path).await?;
            let crc = crc32fast::hash(&mod_file_contents);
            let entry = ModEntry {
                file_name: mod_file.clone(),
                crc,
                asset_source,
            };

            if mod_file.starts_with("modpack-updater") {
                updater = Some(entry);
            } else {
                built_mods.push(entry);
            }
        }

        let extra_mods_list = path.as_ref().join("extra_mods.txt");
        let extra_mods_list = fs::read_to_string(extra_mods_list).await?;
        let extra_mods: Vec<_> = extra_mods_list
            .lines()
            .filter(|line| !line.is_empty())
            .map(Self::parse_mod_source)
            .collect();

        Ok(Self {
            built_mods,
            extra_mods,
            updater: updater.expect("mod-updater jar file is required"),
        })
    }
    
    pub fn random_curse_entry(&self) -> Option<(u64, u64)> {
        let built = self.built_mods.iter().filter_map(|built| {
            if let Some(ModSource::CurseForge { project_id, file_id }) = &built.asset_source {
                Some((*project_id, *file_id))
            } else {
                None
            }
        }).next();
        if built.is_some() {
            return built;
        }
        
        self.extra_mods.iter().filter_map(|extra| {
            if let ModSource::CurseForge { project_id, file_id } = extra {
                Some((*project_id, *file_id))
            } else {
                None
            }
        }).next()
    }

    fn parse_mod_source(line: &str) -> ModSource {
        let mut tokens = line.split_whitespace();

        match tokens.next().unwrap() {
            "curseforge" => {
                let project_id = tokens.next().unwrap().parse().unwrap();
                let file_id = tokens.next().unwrap().parse().unwrap();
                ModSource::CurseForge {
                    project_id,
                    file_id,
                }
            }
            "modrinth" => {
                let version = tokens.next().unwrap().to_string();
                ModSource::Modrinth { version }
            }
            etc => panic!("Unknown mod source {}", etc),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "rocket::serde")]
pub struct ModEntry {
    file_name: String,
    #[serde(with = "SerHex::<Compact>")]
    crc: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    asset_source: Option<ModSource>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(crate = "rocket::serde", tag = "type", rename_all = "lowercase")]
pub enum ModSource {
    CurseForge { project_id: u64, file_id: u64 },
    Modrinth { version: String },
}

#[cfg(test)]
mod test {
    use crate::registry::Registry;

    #[test]
    fn test_registry() {
        let data = include_str!("test-registry.json");
        let registry: Registry = rocket::serde::json::from_str(data).unwrap();
        println!("{:#?}", registry);
    }
}
