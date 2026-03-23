use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{extract::ExtractEventDto, maintenance::MaintenanceConfigYmlDto};

pub type GroupingIn = HashMap<String, Vec<ExtractEventDto>>;
pub type ConfigDtoRef = Rc<RefCell<MaintenanceConfigYmlDto>>;
