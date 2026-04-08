use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Crate {
    pub name: String,
    pub updated_at: String,
    pub max_version: String,
    pub repository: String,
}

#[derive(Deserialize, Debug)]
pub struct Version {
    #[serde(rename(deserialize = "id"))]
    pub crates_id: u32,
    pub num: String,
    pub dl_path: String,
    pub created_at: String,
}

#[derive(Deserialize, Debug)]
pub struct CratesIOResponse {
    #[serde(rename(deserialize = "crate"))]
    pub specs: Crate,
    pub versions: Vec<Version>,
}
