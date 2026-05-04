use rocket::serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct CurseHash {
    hash: String,
    algorithm: HashAlgorithm
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
enum HashAlgorithm {
    Sha1 = 1,
    Md5 = 2,
}
