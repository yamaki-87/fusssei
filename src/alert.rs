use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
};

use rumbok::Data;
use serde::{Deserialize, Serialize};

use crate::{
    analyze::AnalyzeDto, app_error::AppError, classify::EventType, types::ConfigDtoRef,
    utils::dateutils,
};

#[derive(Default)]
pub struct AlertService;

#[derive(Data)]
pub struct AlertServiceIn {
    alerts: Vec<AnalyzeDto>,
    output_path: String,
    send_path: String,
}

impl AlertServiceIn {
    pub fn new(alerts: Vec<AnalyzeDto>, config_dto: ConfigDtoRef) -> Self {
        let b = config_dto.borrow();
        Self {
            alerts,
            output_path: b.get_alert_path().clone(),
            send_path: b.get_send_path().clone(),
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct AlertOutputDto {
    event_type: EventType,
    ip: Option<String>,
    date: String,
    counter: usize,
}

impl From<AnalyzeDto> for AlertOutputDto {
    fn from(value: AnalyzeDto) -> Self {
        Self {
            event_type: value.event_type,
            ip: value.ip,
            date: value.date,
            counter: value.counter,
        }
    }
}

impl AlertService {
    pub fn alert_file_create(self, in_data: AlertServiceIn) -> Result<(), AppError> {
        let mut now = dateutils::get_now_fmt();
        let mut output_path = PathBuf::from(&in_data.output_path);
        let current_fname = output_path.file_name().unwrap().to_str().unwrap();
        now.push_str("_");
        now.push_str(current_fname);

        output_path.set_file_name(now.clone());

        let file = fs::File::create(&output_path)?;
        let mut writer = BufWriter::new(file);

        for extract in in_data.alerts {
            let alert = AlertOutputDto::from(extract);
            serde_json::to_writer_pretty(&mut writer, &alert)?;
        }

        self.move_send_dir(&output_path, &in_data.send_path, now)?;

        Ok(())
    }

    fn move_send_dir<P: AsRef<Path>>(
        &self,
        from_path: P,
        send_path: &str,
        fname: String,
    ) -> Result<(), AppError> {
        let mut send_path = PathBuf::from(send_path);
        send_path.push(fname);
        std::fs::rename(from_path, send_path)?;

        Ok(())
    }
}
