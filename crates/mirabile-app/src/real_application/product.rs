use super::{
    AppError, AppErrorKind, AppResult, CalculationRuntime, CalculationSpec, ChartMutation,
    ChartSource, InstanceId, RealApplication, RealState, ResourceId, ResourceRepository,
    ViewComputationState, ViewInstanceId, WorkspaceDocumentChart, not_found,
};
use mirabile_core::{ChartSlotId, WorkingChart};

impl RealState {
    pub(super) fn slot_aspected_points(
        &self,
        view_id: ViewInstanceId,
        slot: &ChartSlotId,
        base: &mirabile_core::PointSet,
    ) -> mirabile_core::PointSet {
        let mut points = base.clone();
        if let Some(excluded) = self
            .session
            .as_ref()
            .and_then(|session| {
                session
                    .document
                    .views
                    .iter()
                    .find(|view| view.id == view_id)
            })
            .and_then(|view| view.overrides.excluded_aspected_points_by_slot.get(slot))
        {
            points.points.retain(|selector| match selector {
                mirabile_core::PointSelector::Point(id) => !excluded.contains(id),
                mirabile_core::PointSelector::Category(_) => true,
            });
        }
        points
    }

    pub(super) fn chart_facts(&self, id: InstanceId) -> AppResult<WorkingChart> {
        if let Some(draft) = self
            .chart_editor
            .as_ref()
            .filter(|editor| editor.instance_id() == id)
            .map(|editor| &editor.last_valid)
            .or_else(|| {
                self.session
                    .as_ref()?
                    .draft_charts
                    .iter()
                    .find(|chart| chart.instance_id == id)
                    .map(|chart| &chart.draft)
            })
        {
            return Ok(WorkingChart {
                title: draft.title.clone(),
                record: draft.record.clone(),
                calculation: draft.calculation.clone(),
                source_definition: None,
            });
        }
        if let Some(chart) = self.session()?.document.working_charts.get(&id) {
            return Ok(chart.clone());
        }
        let saved = self
            .session()?
            .document
            .chart_instances
            .iter()
            .find(|chart| chart.instance_id == id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Chart instance not found"))?;
        let definition = self
            .catalog
            .chart_definition(saved.definition)
            .ok_or_else(|| not_found("ChartDefinition", saved.definition))?;
        let ChartSource::Radix { record } = definition.payload.source else {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Derived chart facts are unavailable",
            ));
        };
        let record = self
            .catalog
            .chart_record(record)
            .ok_or_else(|| not_found("ChartRecord", record))?;
        Ok(WorkingChart {
            title: definition.title.clone(),
            record: record.payload.clone(),
            calculation: definition.payload.calculation.clone(),
            source_definition: Some(saved.definition),
        })
    }

    pub(super) fn product_read_model(&self) -> crate::ProductReadModel {
        let mut result = crate::ProductReadModel::default();
        let Ok(session) = self.session() else {
            return result;
        };
        let Some(view_id) = session.active_view else {
            return result;
        };
        let Ok(mut documents) = self.resolve_view_documents(&session.document) else {
            return result;
        };
        let Some(document) = documents.remove(&view_id) else {
            return result;
        };
        let Some(view) = session
            .document
            .views
            .iter()
            .find(|view| view.id == view_id)
        else {
            return result;
        };
        let Ok(effective) = self.effective_configuration(&CalculationSpec::default(), view) else {
            return result;
        };
        result.aspects = effective.aspect_set.value.aspects;
        result.aspect_points = effective
            .aspected_points
            .value
            .direct_points()
            .cloned()
            .collect();
        for (index, slot) in document.chart_slots.iter().enumerate() {
            let Some(id) = session.effective_chart_assignment(view_id, &slot.id) else {
                continue;
            };
            let Ok(chart) = self.chart_facts(id) else {
                continue;
            };
            let runtime = self.views.get(&view_id);
            let pending_key = runtime
                .and_then(|runtime| runtime.multi.as_ref())
                .and_then(|multi| multi.expected.get(&slot.id))
                .or_else(|| {
                    runtime
                        .filter(|_| slot.required)
                        .and_then(|runtime| runtime.expected.as_ref())
                })
                .map(|expected| expected.calc_key.to_string());
            let key = pending_key.or_else(|| {
                runtime
                    .and_then(|runtime| runtime.last_slot_keys.get(&slot.id))
                    .map(ToString::to_string)
            });
            let status = slot_status(slot.required, runtime.map(|runtime| &runtime.computation));
            result.slots.push(crate::ProductChartSlot {
                view_id,
                slot: slot.id.clone(),
                label: if index == 0 { "Inner" } else { "Outer" }.into(),
                active: slot.required,
                instance_id: id,
                title: chart.title,
                record: chart.record,
                calculation: chart.calculation,
                working: !session.contains_saved_chart(id),
                source_definition: chart.source_definition,
                calculation_key: key,
                calculation_state: status.into(),
                aspected_points: self
                    .slot_aspected_points(view_id, &slot.id, &effective.aspected_points.value)
                    .direct_points()
                    .cloned()
                    .collect(),
            });
        }
        result.time_target = self
            .time_target
            .clone()
            .filter(|target| {
                result
                    .slots
                    .iter()
                    .any(|slot| slot.active && slot.slot == *target)
            })
            .or_else(|| {
                result
                    .slots
                    .iter()
                    .rev()
                    .find(|slot| slot.active)
                    .map(|slot| slot.slot.clone())
            });
        result.editor_slot = self
            .chart_editor
            .as_ref()
            .and_then(|editor| editor.destination.as_ref().map(|(_, slot)| slot.clone()));
        result
    }
}

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    pub(super) fn select_product_chart(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        definition_id: ResourceId,
    ) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the editor first",
            ));
        }
        if state.catalog.chart_definition(definition_id).is_none() {
            return Err(not_found("ChartDefinition", definition_id));
        }
        let mut session = state.session()?.clone();
        let document = state
            .resolve_view_documents(&session.document)?
            .remove(&view_id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "View not found"))?;
        if !document
            .chart_slots
            .iter()
            .any(|candidate| candidate.id == slot)
        {
            return Err(AppError::new(AppErrorKind::InvalidIntent, "Slot not found"));
        }
        let id = session
            .document
            .chart_instances
            .iter()
            .find(|chart| chart.definition == definition_id)
            .map_or_else(InstanceId::new, |chart| chart.instance_id);
        if session
            .effective_chart_assignments(view_id)
            .iter()
            .any(|(other, assigned)| *other != slot && *assigned == id)
        {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "This chart is already assigned to the other slot. Choose a different chart or create a working variation.",
            ));
        }
        if !session.contains_saved_chart(id) {
            session
                .document
                .chart_instances
                .push(WorkspaceDocumentChart {
                    instance_id: id,
                    definition: definition_id,
                });
        }
        session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .expect("view validated")
            .charts
            .insert(slot, id);
        session.active_chart = Some(id);
        session.mark_document_dirty();
        super::validation::validate_session_references(&session, &state.catalog)
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }

    pub(super) fn cast_product_now(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
    ) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the editor first",
            ));
        }
        let mut session = state.session()?.clone();
        let documents = state.resolve_view_documents(&session.document)?;
        if !documents
            .get(&view_id)
            .is_some_and(|doc| doc.chart_slots.iter().any(|candidate| candidate.id == slot))
        {
            return Err(AppError::new(AppErrorKind::InvalidIntent, "Slot not found"));
        }
        let id = InstanceId::new();
        session
            .document
            .working_charts
            .insert(id, crate::development_fixture::washington_now(self.now()));
        session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .expect("validated view")
            .charts
            .insert(slot, id);
        session.active_chart = Some(id);
        session.mark_document_dirty();
        super::validation::validate_session_references(&session, &state.catalog)
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }

    pub(super) fn begin_slot_editor(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        edit: bool,
    ) -> AppResult<()> {
        let (assigned, saved, facts) = {
            let state = self.state.borrow();
            if state.chart_editor.is_some() {
                return Err(AppError::new(
                    AppErrorKind::Unavailable,
                    "Save or Cancel the editor first",
                ));
            }
            let session = state.session()?;
            let documents = state.resolve_view_documents(&session.document)?;
            if !documents
                .get(&view_id)
                .is_some_and(|doc| doc.chart_slots.iter().any(|candidate| candidate.id == slot))
            {
                return Err(AppError::new(AppErrorKind::InvalidIntent, "Slot not found"));
            }
            let assigned = session.effective_chart_assignment(view_id, &slot);
            (
                assigned,
                assigned.is_some_and(|id| session.contains_saved_chart(id)),
                if edit {
                    Some(state.chart_facts(assigned.ok_or_else(|| {
                        AppError::new(AppErrorKind::InvalidIntent, "Choose a chart first")
                    })?)?)
                } else {
                    None
                },
            )
        };
        if edit && saved {
            self.begin_saved_chart_edit(assigned.expect("saved assignment"))?;
            self.state
                .borrow_mut()
                .chart_editor
                .as_mut()
                .expect("opened editor")
                .destination = Some((view_id, slot));
            return Ok(());
        }
        let id = InstanceId::new();
        let facts = facts.unwrap_or_else(|| {
            let mut chart = crate::development_fixture::washington_now(self.now());
            chart.title = "Untitled Chart".into();
            chart
        });
        let mut editor = crate::ChartAuthoringEditor::new(
            id,
            facts.record.time.civil_datetime,
            facts.calculation.corrections.clone(),
        );
        editor.apply(ChartMutation::SetRecordDetails(Box::new(facts.record)));
        editor.apply(ChartMutation::SetCalculation(facts.calculation));
        editor.apply(ChartMutation::SetTitle(facts.title));
        editor.destination = Some((view_id, slot.clone()));
        editor.working_source = if edit { assigned } else { None };
        let mut state = self.state.borrow_mut();
        let session = state.session.as_mut().expect("ready session");
        session
            .draft_charts
            .push(crate::WorkspaceSessionDraftChart {
                instance_id: id,
                draft: editor.last_valid.clone(),
            });
        session
            .draft_chart_assignments
            .entry(view_id)
            .or_default()
            .insert(slot, id);
        session.active_chart = Some(id);
        state.chart_editor = Some(editor);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }

    pub(super) fn save_working_editor(&self) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        let editor = state
            .chart_editor
            .as_ref()
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidIntent, "No editor"))?;
        if !editor.validation.is_empty() {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "Complete every invalid chart field before saving",
            ));
        }
        let source = editor
            .working_source
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidIntent, "No working source"))?;
        let id = editor.instance_id();
        let draft = editor.last_valid.clone();
        let session = state.session.as_mut().expect("ready session");
        let chart = session
            .document
            .working_charts
            .get_mut(&source)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Working source not found"))?;
        chart.title = draft.title;
        chart.record = draft.record;
        chart.calculation = draft.calculation;
        session.draft_charts.retain(|chart| chart.instance_id != id);
        session.remove_draft_assignments(id);
        session.active_chart = Some(source);
        session.mark_document_dirty();
        state.chart_editor = None;
        self.refresh_working_view(&mut state)?;
        state.advance()
    }
}

fn slot_status(active: bool, computation: Option<&ViewComputationState>) -> &'static str {
    match (active, computation) {
        (false, _) => "dormant",
        (true, Some(ViewComputationState::Fresh)) => "fresh",
        (true, Some(ViewComputationState::Failed(_))) => "failed",
        (true, _) => "updating",
    }
}
