use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use reqwest::Client;
use serde::Deserialize;
use tokio::sync::MutexGuard;
use tool::Tool;

use crate::error::{AppError, AppResult, CratesError};

const CRATES_URL: &str = "https://crates.io/api/v1/crates";

#[derive(Deserialize, Eq, PartialEq, Hash, Debug, Clone)]
pub struct Crate {
    pub name: String,
    pub updated_at: String,
    pub max_version: String,
    pub repository: String,
}

#[derive(Deserialize, Eq, PartialEq, Hash, Debug, Clone)]
pub struct Version {
    #[serde(rename(deserialize = "id"))]
    pub crates_id: u32,
    pub num: String,
    pub dl_path: String,
    pub created_at: String,
}

#[derive(Eq, PartialEq, Debug, Default, Clone)]
pub struct CrateInfo {
    pub name: String,
    pub updated_at: String,
    pub max_version: String,
    pub repository: String,
    pub versions: Vec<Version>,
}

impl CrateInfo {
    pub fn new_from_res(res: CratesIOResponse) -> Self {
        Self {
            name: res.inner_crate.name,
            updated_at: res.inner_crate.updated_at,
            max_version: res.inner_crate.max_version,
            repository: res.inner_crate.repository,
            versions: res.versions,
        }
    }
}

//#[derive(Eq, PartialEq, Debug, Hash)]
//pub struct CrateName(String);

#[derive(Eq, PartialEq, Debug, Default)]
pub struct CratesState {
    pub seen: HashSet<String>,
    pub map: HashMap<String, CrateInfo>,
}

impl CratesState {
    pub fn insert_res(&mut self, res: CratesIOResponse) -> AppResult<()> {
        let crate_name = res.inner_crate.name.clone();
        *self.map.entry(crate_name).or_default() = CrateInfo::new_from_res(res);

        Ok(())
    }

    pub fn get_latest_versions(&self, name: &str, current: &str) -> AppResult<Vec<Version>> {
        use AppError::Crates;
        use CratesError::*;

        let Some(crate_info) = self.map.get(name).cloned() else {
            return Err(Crates(CrateNotFound));
        };
        if current == crate_info.max_version {
            return Err(Crates(AlreadyLatest));
        }
        let Some(current_idx) = crate_info.versions.iter().position(|v| v.num == current) else {
            return Err(Crates(VersionNotFound));
        };

        let mut latest = Vec::from(&crate_info.versions[..current_idx]);
        latest.reverse();

        Ok(latest)
    }

    pub async fn handle(
        &mut self,
        client_lock: &MutexGuard<'_, Client>,
        tool: Tool,
        input: &Vec<&str>,
    ) -> AppResult<String> {
        use AppError::Crates;
        use CratesError::*;

        let mut client_res = String::new();
        match tool {
            Tool::Inspect => {
                let mut kv_split = input.first().unwrap().split(";").collect::<Vec<&str>>();
                kv_split.retain(|kv| !kv.is_empty());

                for kv in kv_split {
                    let comma_split = kv.split(",").collect::<Vec<&str>>();
                    if comma_split.len() > 2 {
                        return Err(Crates(InvalidRequestFormat));
                    }

                    let (cr, version) =
                        (*comma_split.first().unwrap(), *comma_split.last().unwrap());
                    let crate_url = CRATES_URL.to_string() + "/" + cr;

                    let res = client_lock
                        .get(crate_url)
                        .header("User-Agent", "dep-tool")
                        .send()
                        .await
                        .map_err(|e| Crates(FetchError(e.to_string())))?;

                    let res = res
                        .json::<CratesIOResponse>()
                        .await
                        .map_err(|e| Crates(ParseError(e.to_string())))?;
                    self.insert_res(res)?;
                    let latest = self.get_latest_versions(cr, version)?;

                    client_res.push_str(&(cr.to_string() + "="));

                    for v in latest {
                        client_res.push_str(&(v.num + ";"));
                    }
                }
            }
            Tool::Info => {}
            _ => return Err(Crates(InvalidTool)),
        }

        Ok(client_res)
    }
}

#[derive(Deserialize, Debug)]
pub struct CratesIOResponse {
    #[serde(rename(deserialize = "crate"))]
    pub inner_crate: Crate,
    pub versions: Vec<Version>,
}

#[derive(Deserialize, Debug, Default, PartialEq, Clone)]
pub struct VersionNum {
    major: u32,
    minor: u32,
    patch: u32,
}

impl FromStr for VersionNum {
    type Err = String;

    fn from_str(v: &str) -> Result<Self, Self::Err> {
        let split = v.split('.').collect::<Vec<&str>>();

        let (major, minor, patch) =
            parse_releases(split).map_err(|_| "Error at parsing releases")?;

        Ok(Self {
            major,
            minor,
            patch,
        })
    }
}

fn parse_releases(split: Vec<&str>) -> Result<(u32, u32, u32), String> {
    let major = match split.first() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing major release".to_string()),
    };
    let minor = match split.get(1) {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing minor release".to_string()),
    };
    let patch = match split.last() {
        Some(v) => v.chars().filter(|c| c.is_numeric()).collect::<String>(),
        None => return Err("Missing patch release".to_string()),
    };

    let major = major
        .parse::<u32>()
        .map_err(|_| "Major release not valid number")?;
    let minor = minor
        .parse::<u32>()
        .map_err(|_| "Minor release not valid number")?;
    let patch = patch
        .parse::<u32>()
        .map_err(|_| "Patch release not valid number")?;

    Ok((major, minor, patch))
}
