use mirabile_core::{
    CalculationSpec, ChartRecord, ChartSlotId, InstanceId, ResourceId, ViewInstanceId,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ProductReadModel {
    pub slots: Vec<ProductChartSlot>,
    pub aspects: Vec<mirabile_core::AspectDefinition>,
    pub aspect_points: Vec<mirabile_core::PointId>,
    pub time_target: Option<ChartSlotId>,
    pub editor_slot: Option<ChartSlotId>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ProductChartSlot {
    pub view_id: ViewInstanceId,
    pub slot: ChartSlotId,
    pub label: String,
    pub active: bool,
    pub instance_id: InstanceId,
    pub title: String,
    pub record: ChartRecord,
    pub calculation: CalculationSpec,
    pub working: bool,
    pub source_definition: Option<ResourceId>,
    pub calculation_key: Option<String>,
    pub calculation_state: String,
    pub aspected_points: Vec<mirabile_core::PointId>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProductAction {
    SelectChart {
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        definition_id: ResourceId,
    },
    BeginEditor {
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        edit: bool,
    },
    CastNow {
        view_id: ViewInstanceId,
        slot: ChartSlotId,
    },
    SetTimeTarget(ChartSlotId),
    SetCalculation {
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        calculation: CalculationSpec,
    },
}
