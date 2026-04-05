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
    Regex::new(r"^((Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\s+\d{1,2} \d{2}:\d{2}:\d{2})")
        .unwrap()
});
// Accptedのみの場合のユーザ名を取得
static USER_ACCPTED_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"for\s*(\S+)\s*from").unwrap());

#[derive(Getter)]
pub struct Event {
    pub event_type: EventType,
    pub ip: Option<String>,
    pub date: String,
    pub user: Option<String>,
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
        let user = extract_from_re_cap(main_log, &USER_ACCPTED_REGEX);

        Self {
            event_type,
            ip,
            date,
            user,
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

fn extract_from_re_cap(msg: &str, re: &LazyLock<Regex>) -> Option<String> {
    re.captures(msg)
        .and_then(|cap| cap.get(1))
        .map(|m| m.as_str().to_string())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    pub fn success_accpetd() {
        let line = "Mar 28 13:09:15 aws1-334-27154 sshd[2965724]: Accepted publickey for root from 255.255.255.255 port 60762 ssh2: ED25519 SHA256:abc";
        let event = Event::new(line);

        assert_eq!("Mar 28 13:09:15", &event.date);
        assert_eq!(EventType::Accepted, event.event_type);
        assert_eq!("root", &event.user.unwrap());
        assert_eq!("255.255.255.255", &event.ip.unwrap());
    }

    #[test]
    pub fn success_invaliduser() {
        let line = "Apr  5 00:00:04 google-334-27154 sshd[2945285]: Invalid user cyber from 176.120.22.17 port 20852";
        let event = Event::new(line);

        assert_eq!("Apr  5 00:00:04", &event.date);
        assert_eq!(EventType::InvalidUser, event.event_type);
        assert!(event.user.is_none());
        assert_eq!("176.120.22.17", &event.ip.unwrap());
    }
}
