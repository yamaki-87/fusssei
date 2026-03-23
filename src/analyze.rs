use std::path::PathBuf;

use crate::{
    classify::EventType,
    consts,
    extract::ExtractEventDto,
    types::{ConfigDtoRef, GroupingIn},
};

#[derive(Default)]
pub struct AnalyzeLogic;
pub struct AnalyzeLogicIn {
    grouping_map: GroupingIn,
    alert_path: PathBuf,
    white_list_path: PathBuf,
}

impl AnalyzeLogicIn {
    pub fn new(grouping_map: GroupingIn, config_dto: ConfigDtoRef) -> Self {
        let config_dto = config_dto.borrow();
        Self {
            grouping_map,
            alert_path: PathBuf::from(config_dto.get_alert_path()),
            white_list_path: PathBuf::from(config_dto.get_white_list_path()),
        }
    }
}

pub struct AnalyzeLogicOut {
    pub alerts: Vec<AnalyzeDto>,
}

pub struct AnalyzeDto {
    pub event_type: EventType,
    pub ip: Option<String>,
    pub date: String,
    pub counter: usize,
}

impl From<ExtractEventDto> for AnalyzeDto {
    fn from(value: ExtractEventDto) -> Self {
        Self {
            event_type: value.event_type,
            ip: value.ip,
            date: value.date,
            counter: 0,
        }
    }
}

impl AnalyzeLogic {
    const ALERT_THREASHOLD: usize = 5;

    pub fn analyze(self, analyze_in: AnalyzeLogicIn) -> AnalyzeLogicOut {
        let grouping_map = analyze_in.grouping_map;
        let mut accepted_vec = vec![];

        let accepted_fn = |e: &ExtractEventDto| *e.get_event_type() == EventType::Accepted;

        for (_ip, v) in grouping_map {
            let is_accepted = v.iter().any(accepted_fn);
            if is_accepted {
                let accepteds: Vec<AnalyzeDto> = v
                    .into_iter()
                    .filter(accepted_fn)
                    .map(AnalyzeDto::from)
                    .collect();
                accepted_vec.push(accepteds);
                continue;
            }

            let size = v.len();
            if size >= Self::ALERT_THREASHOLD {
                let first = v.first().cloned().unwrap();
                let mut analyze_dto = AnalyzeDto::from(first);
                analyze_dto.counter = size;

                let mut tmp = Vec::with_capacity(consts::CAPACITY_ANALYZE_VEC);
                tmp.push(analyze_dto);
                accepted_vec.push(tmp);
            }
        }

        let output = accepted_vec
            .into_iter()
            .flatten()
            .collect::<Vec<AnalyzeDto>>();

        AnalyzeLogicOut { alerts: output }
    }
}
