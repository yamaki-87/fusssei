use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Seek},
    time::Instant,
};

use rumbok::Getter;

use crate::{
    app_error::AppError,
    classify::{Event, EventType},
    grouping::GroupingLogic,
    types::{ConfigDtoRef, GroupingIn},
};

#[derive(Getter, Clone)]
pub struct ExtractEventDto {
    pub event_type: EventType,
    pub ip: Option<String>,
    pub date: String,
    pub now: Instant,
    pub user: Option<String>,
}

impl From<Event> for ExtractEventDto {
    fn from(value: Event) -> Self {
        Self {
            event_type: value.event_type,
            ip: value.ip,
            date: value.date,
            now: Instant::now(),
            user: value.user,
        }
    }
}

#[derive(Default)]
pub struct MainExtractService;

pub struct MainExtractServiceResult {
    pub grouping_map: GroupingIn,
    pub new_offset: u64,
}

impl MainExtractServiceResult {
    pub fn new(grouping_map: GroupingIn, new_offset: u64) -> Self {
        Self {
            grouping_map,
            new_offset,
        }
    }
}

pub struct MainExtractServiceIn {
    config: ConfigDtoRef,
}

impl MainExtractServiceIn {
    pub fn new(cofig_dto: ConfigDtoRef) -> Self {
        Self { config: cofig_dto }
    }
}

impl MainExtractService {
    pub fn execute(
        self,
        config_dto: MainExtractServiceIn,
    ) -> Result<MainExtractServiceResult, AppError> {
        let config_dto = config_dto.config.borrow();

        let file = File::open(config_dto.get_target_path())?;
        let mut reader = BufReader::new(file);
        reader.seek(std::io::SeekFrom::Start(*config_dto.get_offset()))?;
        let mut result_map = HashMap::new();

        let mut line = String::new();
        let grouping_logic = GroupingLogic::default();

        while reader.read_line(&mut line)? > 0 {
            grouping_logic.grouping(&mut result_map, &line);
            line.clear();
        }

        Ok(MainExtractServiceResult::new(
            result_map,
            reader.stream_position()?,
        ))
    }
}
