use std::{
    fs::{self, File, read_to_string},
    io::BufWriter,
    path::{Path, PathBuf},
};

use rumbok::{Data, Getter};
use serde::{Deserialize, Serialize};

use crate::{app_error::AppError, consts, types::ConfigDtoRef};

pub struct MaintenanceService {
    maintenance_path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Logconf {
    offset: u64,
    target_path: String,
    pre_filesize: u64,
}
impl Logconf {
    pub fn new() -> Self {
        Self {
            offset: 0,
            target_path: consts::TARGET_PATH.to_string(),
            pre_filesize: 0,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Output {
    alert_path: String,
    white_list_path: String,
    send_path: String,
}

impl Output {
    const ALERT_FILE_NAME: &str = "alert_99T.json";
    const WHITE_LIST_FILE_NAME: &str = "white_list_patch.json";
    const SEND_PATH: &str = "/send/fussei/";
    pub fn new() -> Self {
        Self {
            alert_path: Self::ALERT_FILE_NAME.to_string(),
            white_list_path: Self::WHITE_LIST_FILE_NAME.to_string(),
            send_path: Self::SEND_PATH.to_string(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    logconf: Logconf,
    output: Output,
}

impl Config {
    pub fn new_default() -> Self {
        Self {
            logconf: Logconf::new(),
            output: Output::new(),
        }
    }
}

impl From<ConfigDtoRef> for Config {
    fn from(value: ConfigDtoRef) -> Self {
        let b = value.borrow();
        Self {
            logconf: Logconf {
                offset: b.offset,
                target_path: b.target_path.clone(),
                pre_filesize: b.pre_filesize,
            },
            output: Output {
                alert_path: b.alert_path.clone(),
                white_list_path: b.white_list_path.clone(),
                send_path: b.send_path.clone(),
            },
        }
    }
}

#[derive(Data)]
pub struct MaintenanceConfigYmlDto {
    offset: u64,
    target_path: String,
    pre_filesize: u64,
    alert_path: String,
    white_list_path: String,
    send_path: String,
}

impl From<Config> for MaintenanceConfigYmlDto {
    fn from(value: Config) -> Self {
        Self {
            offset: value.logconf.offset,
            target_path: value.logconf.target_path,
            pre_filesize: value.logconf.pre_filesize,
            alert_path: value.output.alert_path,
            white_list_path: value.output.white_list_path,
            send_path: value.output.send_path,
        }
    }
}

impl MaintenanceService {
    const LOG_YML: &str = "unyou.yml";

    pub fn new() -> Self {
        let path = PathBuf::from(Self::LOG_YML);
        Self {
            maintenance_path: path,
        }
    }

    pub fn check_pre_extract(&self) -> Result<MaintenanceConfigYmlDto, AppError> {
        let mut config = self.get_config()?;

        let current_fsize = self.get_current_fsize(&config.logconf)?;
        if current_fsize <= config.logconf.pre_filesize {
            config.logconf.offset = 0;
        }
        config.logconf.pre_filesize = current_fsize;

        self.create_maintence_file(&config)?;
        Ok(MaintenanceConfigYmlDto::from(config))
    }

    fn get_current_fsize(&self, config: &Logconf) -> Result<u64, AppError> {
        let path = Path::new(&config.target_path);
        let metadata = fs::metadata(path)?;

        let current_fsize = metadata.len();

        Ok(current_fsize)
    }

    fn get_config(&self) -> Result<Config, AppError> {
        let config: Config = if self.maintenance_path.exists() {
            let yaml = read_to_string(&self.maintenance_path)?;
            serde_yaml::from_str(&yaml)?
        } else {
            let maintenance_yml = Config::new_default();
            maintenance_yml
        };

        Ok(config)
    }

    pub fn create_maintence_file(&self, yml: &Config) -> Result<(), AppError> {
        let file = File::create(&self.maintenance_path)?;
        let writer = BufWriter::new(file);
        serde_yaml::to_writer(writer, yml)?;

        Ok(())
    }
}
