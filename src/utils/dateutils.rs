use chrono::Local;

const FORMAT: &str = "%Y%m%d_%H%M";

pub fn get_now_fmt() -> String {
    let now = Local::now();
    now.format(FORMAT).to_string()
}
