use super::{
    AppError, AppErrorKind, AppResult, CalculationRuntime, RealApplication, ResourceRepository,
};
use mirabile_core::{
    ChartSlotId, ChartSource, InstanceId, StepDirection, TimeInterval, TimeZoneAssertion,
    ViewInstanceId, WorkingChart, step_time,
};

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    pub(super) fn step_chart_time(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        interval: TimeInterval,
        direction: StepDirection,
    ) -> AppResult<()> {
        self.change_working_chart(view_id, slot, |chart| {
            chart.record.time = step_time(&chart.record.time, interval, direction)
                .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
            Ok(())
        })
    }

    pub(super) fn chart_now(&self, view_id: ViewInstanceId, slot: ChartSlotId) -> AppResult<()> {
        let now = (self.clock)();
        self.change_working_chart(view_id, slot, |chart| {
            if chart.record.time.calendar != mirabile_core::CalendarSpec::ProlepticGregorian {
                return Err(AppError::new(
                    AppErrorKind::InvalidIntent,
                    "Now requires a proleptic Gregorian calendar",
                ));
            }
            let offset = match chart.record.time.zone {
                TimeZoneAssertion::UniversalTime => 0,
                TimeZoneAssertion::FixedOffset(offset) => i64::from(offset.seconds()),
                _ => {
                    return Err(AppError::new(
                        AppErrorKind::InvalidIntent,
                        "Now requires UTC or a fixed offset",
                    ));
                }
            };
            chart.record.time.civil_datetime =
                crate::startup::utc_civil_datetime(now.saturating_add(offset * 1000));
            Ok(())
        })
    }

    pub(super) fn change_working_chart(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
        change: impl FnOnce(&mut WorkingChart) -> AppResult<()>,
    ) -> AppResult<()> {
        use mirabile_core::DomainValidate;
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the chart editor first",
            ));
        }
        let mut session = state.session()?.clone();
        let documents = state.resolve_view_documents(&session.document)?;
        if !documents.get(&view_id).is_some_and(|document| {
            document
                .chart_slots
                .iter()
                .any(|candidate| candidate.id == slot && candidate.required)
        }) {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "Choose an active chart slot as the time target",
            ));
        }
        let assigned = session
            .effective_chart_assignment(view_id, &slot)
            .ok_or_else(|| {
                AppError::new(AppErrorKind::InvalidIntent, "The target slot is unassigned")
            })?;
        let (instance, mut chart) =
            if let Some(chart) = session.document.working_charts.get(&assigned) {
                (assigned, chart.clone())
            } else {
                let saved = session
                    .document
                    .chart_instances
                    .iter()
                    .find(|chart| chart.instance_id == assigned)
                    .ok_or_else(|| {
                        AppError::new(
                            AppErrorKind::InvalidIntent,
                            "Save or Cancel the unfinished chart first",
                        )
                    })?;
                let definition = state
                    .catalog
                    .chart_definition(saved.definition)
                    .ok_or_else(|| super::not_found("ChartDefinition", saved.definition))?;
                let ChartSource::Radix { record } = definition.payload.source else {
                    return Err(AppError::new(
                        AppErrorKind::InvalidIntent,
                        "Derived chart stepping is not supported",
                    ));
                };
                let record = state
                    .catalog
                    .chart_record(record)
                    .ok_or_else(|| super::not_found("ChartRecord", record))?;
                (
                    InstanceId::new(),
                    WorkingChart {
                        title: definition.title.clone(),
                        record: record.payload.clone(),
                        calculation: definition.payload.calculation.clone(),
                        source_definition: Some(saved.definition),
                    },
                )
            };
        change(&mut chart)?;
        chart
            .record
            .domain_validate()
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        chart
            .calculation
            .domain_validate()
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        session.document.working_charts.insert(instance, chart);
        let view = session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "View not found"))?;
        view.charts.insert(slot, instance);
        session.active_chart = Some(instance);
        session.mark_document_dirty();
        super::validation::validate_session_references(&session, &state.catalog)
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }

    pub(super) fn reset_working_chart(
        &self,
        view_id: ViewInstanceId,
        slot: ChartSlotId,
    ) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the chart editor first",
            ));
        }
        let mut session = state.session()?.clone();
        let assigned = session
            .effective_chart_assignment(view_id, &slot)
            .ok_or_else(|| {
                AppError::new(AppErrorKind::InvalidIntent, "The target slot is unassigned")
            })?;
        let source = session
            .document
            .working_charts
            .get(&assigned)
            .and_then(|chart| chart.source_definition)
            .ok_or_else(|| {
                AppError::new(
                    AppErrorKind::InvalidIntent,
                    "This chart has no saved source",
                )
            })?;
        if state.catalog.chart_definition(source).is_none() {
            return Err(super::not_found("ChartDefinition", source));
        }
        // A separate saved instance prevents aliasing the other ring's assignment.
        let instance = InstanceId::new();
        session
            .document
            .chart_instances
            .push(mirabile_core::WorkspaceDocumentChart {
                instance_id: instance,
                definition: source,
            });
        session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "View not found"))?
            .charts
            .insert(slot, instance);
        session.active_chart = Some(instance);
        session.mark_document_dirty();
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }

    pub(super) fn swap_chart_slots(&self, view_id: ViewInstanceId) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the chart editor first",
            ));
        }
        let mut session = state.session()?.clone();
        let assignments = session.effective_chart_assignments(view_id);
        if assignments.len() != 2 {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "Swap requires two assigned slots",
            ));
        }
        let pairs = assignments.into_iter().collect::<Vec<_>>();
        let view = session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "View not found"))?;
        view.charts.insert(pairs[0].0.clone(), pairs[1].1);
        view.charts.insert(pairs[1].0.clone(), pairs[0].1);
        session.draft_chart_assignments.remove(&view_id);
        session.mark_document_dirty();
        super::validation::validate_session_references(&session, &state.catalog)
            .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?;
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }
}

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    pub(super) fn set_composition_mode(
        &self,
        view_id: ViewInstanceId,
        biwheel: bool,
    ) -> AppResult<()> {
        let mut state = self.state.borrow_mut();
        if state.chart_editor.is_some() {
            return Err(AppError::new(
                AppErrorKind::Unavailable,
                "Save or Cancel the chart editor first",
            ));
        }
        let mut session = state.session()?.clone();
        let assignments = session.effective_chart_assignments(view_id);
        let view = session
            .document
            .views
            .iter_mut()
            .find(|view| view.id == view_id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "View not found"))?;
        let mut document = super::resolve_typed_binding(
            &view.document,
            &state.catalog,
            super::ConfigurationLayer::View,
        )
        .map_err(|error| AppError::new(AppErrorKind::InvalidIntent, error.to_string()))?
        .value;
        if document.chart_slots.len() != 2 {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "Composition mode requires a two-slot wheel",
            ));
        }
        if biwheel
            && (assignments.len() != 2
                || assignments.values().next() == assignments.values().nth(1))
        {
            return Err(AppError::new(
                AppErrorKind::InvalidIntent,
                "Choose two distinct chart instances before enabling biwheel",
            ));
        }
        document.chart_slots[1].required = biwheel;
        view.document = mirabile_core::ResourceBinding::Inline { value: document };
        session.mark_document_dirty();
        state.session = Some(session);
        self.refresh_working_view(&mut state)?;
        state.advance()
    }
}

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    pub(super) async fn set_chart_favorite(
        &self,
        definition_id: mirabile_core::ResourceId,
        favorite: bool,
    ) -> AppResult<()> {
        let mut preferences = {
            let state = self.state.borrow();
            if state.catalog.chart_definition(definition_id).is_none() {
                return Err(super::not_found("ChartDefinition", definition_id));
            }
            state.preferences.clone()
        };
        if favorite {
            preferences.favorites.insert(definition_id);
        } else {
            preferences.favorites.remove(&definition_id);
        }
        self.repository
            .save_preferences(&preferences)
            .await
            .map_err(|error| super::repository_app_error("Could not save favorites", &error))?;
        let mut state = self.state.borrow_mut();
        state.preferences = preferences;
        state.advance()
    }
}

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    pub(super) async fn remember_preferences(
        &self,
        recent: Option<mirabile_core::ResourceId>,
    ) -> AppResult<()> {
        let preferences = {
            let state = self.state.borrow();
            let mut preferences = state.preferences.clone();
            preferences.retain_charts(|id| state.catalog.chart_definition(id).is_some());
            if let Some(id) = recent {
                preferences.select_chart(id);
            }
            if let Some(crate::WorkspaceDocumentBacking::Saved { document_id, .. }) =
                state.session.as_ref().map(|session| &session.backing)
            {
                preferences.last_workspace = Some(*document_id);
            }
            if preferences == state.preferences {
                return Ok(());
            }
            preferences
        };
        self.repository
            .save_preferences(&preferences)
            .await
            .map_err(|error| {
                super::repository_app_error("Could not save local preferences", &error)
            })?;
        let mut state = self.state.borrow_mut();
        state.preferences = preferences;
        state.advance()
    }
}

impl<R: ResourceRepository + Clone, C: CalculationRuntime> RealApplication<R, C> {
    fn refresh_working_view(&self, state: &mut super::RealState) -> AppResult<()> {
        if let Err(error) = self.submit_active_view_refresh(state) {
            if let Some(view_id) = state.session()?.active_view {
                let runtime = state.views.entry(view_id).or_default();
                runtime.expected = None;
                runtime.multi = None;
                runtime.computation = crate::ViewComputationState::Failed(error.clone());
                state
                    .inflight
                    .retain(|_, pending| pending.view_id != view_id);
            }
            state.notice = Some(crate::AppNotice {
                kind: crate::AppNoticeKind::Warning,
                message: format!(
                    "Could not update the wheel; the last good wheel remains visible. Check this chart's calculation settings and retry: {}",
                    error.message
                ),
            });
        }
        Ok(())
    }
}
