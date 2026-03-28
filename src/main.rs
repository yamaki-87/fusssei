use crate::{app_error::AppError, facade::FacadeLogic};

mod alert;
mod analyze;
mod app_error;
mod classify;
mod consts;
mod extract;
mod facade;
mod grouping;
mod log;
mod maintenance;
mod types;
mod utils;
mod white_list;
fn main() -> Result<(), AppError> {
    let facade = FacadeLogic::default();
    facade.execte()
}
