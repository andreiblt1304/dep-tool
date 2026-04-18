use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::error::{AppError, AppResult, CratesError};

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
}

#[derive(Deserialize, Debug)]
pub struct CratesIOResponse {
    #[serde(rename(deserialize = "crate"))]
    pub inner_crate: Crate,
    pub versions: Vec<Version>,
}
