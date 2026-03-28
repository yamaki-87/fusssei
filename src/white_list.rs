use std::{fs::File, io::BufReader, path::PathBuf, sync::OnceLock};

use serde::{Deserialize, Serialize};

use crate::app_error::AppError;

pub struct WhiteListPatchLogic {
    white_list_patch_path: PathBuf,
    white_list_patch: Option<Vec<WhiteListPatchDto>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhiteListPatchDto {
    ip: String,
    user: Option<String>,
}

impl WhiteListPatchLogic {
    pub fn new(white_list_patch_path: PathBuf) -> Self {
        Self {
            white_list_patch_path: white_list_patch_path,
            white_list_patch: None,
        }
    }
    pub fn get_white_lists(&mut self) -> Result<&Vec<WhiteListPatchDto>, AppError> {
        if self.white_list_patch.is_none() {
            let list = if self.white_list_patch_path.exists() {
                let file = File::open(&self.white_list_patch_path)?;
                let reader = BufReader::new(file);
                serde_json::from_reader(reader)?
            } else {
                Vec::new()
            };

            self.white_list_patch = Some(list);
        }

        Ok(self.white_list_patch.as_ref().unwrap())
    }

    pub fn is_white_list(
        &mut self,
        ip: Option<&str>,
        user: Option<&str>,
    ) -> Result<bool, AppError> {
        let Some(ip) = ip else {
            return Ok(false);
        };

        let white_lists = self.get_white_lists()?;

        Ok(white_lists.iter().any(|e| {
            e.ip == ip
                && match e.user.as_deref() {
                    Some(white_user) => Some(white_user) == user,
                    None => true,
                }
        }))
    }
}
