use crate::{
    classify::{Event, EventType},
    extract::ExtractEventDto,
    types,
};

#[derive(Default)]
pub struct GroupingLogic;

impl GroupingLogic {
    pub fn grouping<S: AsRef<str>>(&self, result_map: &mut types::GroupingIn, line: S) {
        let line = line.as_ref();
        let event = Event::new(line);

        if let Some(ip) = event.get_ip().clone() {
            if EventType::Other != *event.get_event_type() {
                if result_map.contains_key(&ip) {
                    let value: &mut Vec<ExtractEventDto> = result_map.get_mut(&ip).unwrap();
                    value.push(ExtractEventDto::from(event));
                } else {
                    result_map.insert(ip, vec![ExtractEventDto::from(event)]);
                }
            }
        }
    }
}
