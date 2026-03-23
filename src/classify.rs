use std::sync::LazyLock;

use regex::Regex;
use rumbok::Getter;
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Debug, Deserialize, Serialize, Clone)]
pub enum EventType {
    InvalidUser,
    FailedPassword,
    Accepted,
    TooManyAuthFailures,
    Other,
}
static IP_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{1,3}(\.\d{1,3}){3}").unwrap());
static DATE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^((Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \d{1,2} \d{2}:\d{2}:\d{2})")
        .unwrap()
});

#[derive(Getter)]
pub struct Event {
    pub event_type: EventType,
    pub ip: Option<String>,
    pub date: String,
}

impl Event {
    const FIRST_SPLITEN: &str = ": ";
    pub fn new<S: AsRef<str>>(line: S) -> Self {
        let line = line.as_ref();
        let spliten_msg = line.splitn(2, Self::FIRST_SPLITEN).collect::<Vec<&str>>();
        let main_log = spliten_msg.last().unwrap();

        let event_type = classify(main_log);
        let ip = extract_from_re(main_log, &IP_REGEX);
        let date = extract_from_re(line, &DATE_REGEX)
            .expect(&format!("failed to extract date line:{}", line));

        Self {
            event_type,
            ip,
            date,
        }
    }
}

fn classify(msg: &str) -> EventType {
    if msg.contains("Invalid user") {
        EventType::InvalidUser
    } else if msg.contains("Failed password") {
        EventType::FailedPassword
    } else if msg.starts_with("Accepted") {
        // Acceptedのみは先頭判定する。(文の途中で含まれるものもあるため)
        EventType::Accepted
    } else if msg.contains("Too many authentication failures") {
        EventType::TooManyAuthFailures
    } else {
        EventType::Other
    }
}

fn extract_from_re(msg: &str, re: &LazyLock<Regex>) -> Option<String> {
    re.find(msg).map(|f| f.as_str().to_string())
}
