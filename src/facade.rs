use std::{cell::RefCell, rc::Rc};

use crate::{
    alert::{AlertService, AlertServiceIn},
    analyze::{AnalyzeLogic, AnalyzeLogicIn},
    app_error::AppError,
    extract::{MainExtractService, MainExtractServiceIn},
    maintenance::{Config, MaintenanceService},
};

#[derive(Default)]
pub struct FacadeLogic;

impl FacadeLogic {
    pub fn execte(self) -> Result<(), AppError> {
        // メンテナンスファイル読み込み及び、対象ログチェック
        let maintenance_service = MaintenanceService::new();
        let config_dto = maintenance_service.check_pre_extract()?;
        let config_dto_rc = Rc::new(RefCell::new(config_dto));

        // logger_init
        crate::log::logger_init();

        // 抽出
        let main_extract_service = MainExtractService::default();
        let extract_out =
            main_extract_service.execute(MainExtractServiceIn::new(Rc::clone(&config_dto_rc)))?;

        // 抽出した結果の分析
        let analyze_service = AnalyzeLogic::default();
        let config_2 = Rc::clone(&config_dto_rc);
        let analyze_out =
            analyze_service.analyze(AnalyzeLogicIn::new(extract_out.grouping_map, config_2))?;

        // 分析結果の通知対象ファイル作成
        let alert_service = AlertService::default();
        let config_3 = Rc::clone(&config_dto_rc);
        alert_service.alert_file_create(AlertServiceIn::new(analyze_out.alerts, config_3))?;

        // configファイルのoffset更新
        {
            let cofig_1 = Rc::clone(&config_dto_rc);
            let mut config_mut_dto = cofig_1.borrow_mut();
            config_mut_dto.set_offset(extract_out.new_offset);
        }
        // configファイル再作成
        let config_4 = Rc::clone(&config_dto_rc);
        let new_config = Config::from(config_4);
        maintenance_service.create_maintence_file(&new_config)?;

        Ok(())
    }
}
