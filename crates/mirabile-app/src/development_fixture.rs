//! Removable personal development fixture. No existing identity is overwritten or revived.
use mirabile_core::{
    CalculationSpec, CalendarSpec, CanonicalResource, ChartDefinition, ChartRecord, ChartSource,
    CivilDate, CivilDateTime, CivilTime, CoordinateSystem, CorrectionSpec, EventKind, HouseSystem,
    Latitude, LocationAssertion, Longitude, Offset, ResourceEnvelope, ResourceId, SourceProvenance,
    SourceType, TemporalAssertion, TimeZoneAssertion, Timestamp, WorkingChart, ZodiacSpec,
};
use mirabile_store::{RepositoryError, ResourceRepository};

pub(crate) fn emmy_definition_id() -> ResourceId {
    "ed198511-2103-4900-8500-000000000002"
        .parse()
        .expect("fixture identity")
}
fn emmy_record_id() -> ResourceId {
    "ed198511-2103-4900-8500-000000000001"
        .parse()
        .expect("fixture identity")
}

pub(crate) fn washington_now(unix_millis: i64) -> WorkingChart {
    WorkingChart {
        title: "Washington Now".into(),
        record: ChartRecord {
            event_kind: EventKind::Event,
            subject: None,
            time: TemporalAssertion {
                civil_datetime: crate::startup::utc_civil_datetime(unix_millis),
                calendar: CalendarSpec::ProlepticGregorian,
                zone: TimeZoneAssertion::UniversalTime,
                disambiguation: None,
            },
            location: Some(LocationAssertion {
                display_name: "Washington, DC".into(),
                country_region: Some("US".into()),
                atlas_provenance: None,
                latitude: Latitude::from_degrees(38.9072).expect("preset latitude"),
                longitude: Longitude::from_degrees(-77.0369).expect("preset longitude"),
            }),
            source: SourceProvenance {
                description: "Captured system clock; approximate city-center coordinates".into(),
                source_type: SourceType::SystemClock,
                recorded_by: None,
            },
            notes: Vec::new(),
            life_events: Vec::new(),
        },
        calculation: CalculationSpec {
            zodiac: ZodiacSpec::Tropical,
            houses: HouseSystem::Placidus,
            coordinates: CoordinateSystem::Geocentric,
            corrections: CorrectionSpec {
                aberration: true,
                light_time: true,
                nutation: true,
            },
            ..CalculationSpec::default()
        },
        source_definition: None,
    }
}

pub(crate) async fn initialize<R: ResourceRepository>(
    repository: &R,
) -> Result<(), RepositoryError> {
    // A tombstone is evidence of deliberate deletion. Leave even a partial existing pair alone.
    if repository.get_head(emmy_record_id()).await?.is_some()
        || repository.get_head(emmy_definition_id()).await?.is_some()
    {
        return Ok(());
    }
    let mut seed = washington_now(0);
    seed.title = "Emmy".into();
    seed.record.event_kind = EventKind::Birth;
    seed.record.time.civil_datetime = CivilDateTime {
        date: CivilDate::new(1985, 11, 21).expect("fixture date"),
        time: CivilTime::new(3, 9, 0).expect("fixture time"),
    };
    seed.record.time.zone =
        TimeZoneAssertion::FixedOffset(Offset::from_seconds(-18000).expect("fixture offset"));
    seed.record.location = Some(LocationAssertion {
        display_name: "Columbia, SC".into(),
        country_region: Some("US".into()),
        atlas_provenance: None,
        latitude: Latitude::from_degrees(34.0007).expect("fixture latitude"),
        longitude: Longitude::from_degrees(-81.0348).expect("fixture longitude"),
    });
    seed.record.source = SourceProvenance {
        description: "Development fixture; approximate city-center coordinates".into(),
        source_type: SourceType::UserAssertion,
        recorded_by: None,
    };
    let timestamp = Timestamp::from_unix_millis(0);
    let result = repository
        .create_batch(vec![
            CanonicalResource::ChartRecord(ResourceEnvelope::with_id(
                emmy_record_id(),
                "Emmy source",
                seed.record,
                timestamp,
            )),
            CanonicalResource::ChartDefinition(ResourceEnvelope::with_id(
                emmy_definition_id(),
                "Emmy",
                ChartDefinition {
                    source: ChartSource::Radix {
                        record: emmy_record_id(),
                    },
                    calculation: seed.calculation,
                },
                timestamp,
            )),
        ])
        .await;
    match result {
        Err(RepositoryError::AlreadyExists(_)) => Ok(()),
        other => other,
    }
}

pub(crate) fn session(unix_millis: i64, include_emmy: bool) -> crate::WorkspaceSession {
    use mirabile_core::{
        AspectLayerVisibility, ChartSlot, ChartSlotId, InstanceId, PointRole, ResourceBinding,
        RingGeometry, RingSpec, WorkspaceDocumentChart,
    };
    let mut session = crate::startup::current_transits_session(
        unix_millis,
        crate::StartupCalculationProfile::Baseline,
    );
    session.draft_charts.clear();
    session.draft_chart_assignments.clear();
    let now = InstanceId::new();
    session
        .document
        .working_charts
        .insert(now, washington_now(unix_millis));
    let inner = ChartSlotId::new("primary").expect("built-in slot");
    let outer = ChartSlotId::new("comparison").expect("built-in slot");
    let view = &mut session.document.views[0];
    view.title = "Wheel".into();
    view.charts.insert(inner.clone(), now);
    session.active_chart = Some(now);
    if let ResourceBinding::Inline { value } = &mut view.document {
        value.chart_slots[0].label = "Inner".into();
    }
    if let ResourceBinding::Inline { value } = &mut session.document.profile.wheel {
        value.houses.show_cusps = true;
        value.houses.show_numbers = true;
    }
    if include_emmy {
        let emmy = InstanceId::new();
        session
            .document
            .chart_instances
            .push(WorkspaceDocumentChart {
                instance_id: emmy,
                definition: emmy_definition_id(),
            });
        view.charts.insert(inner, emmy);
        view.charts.insert(outer.clone(), now);
        if let ResourceBinding::Inline { value } = &mut view.document {
            value.chart_slots.push(ChartSlot {
                id: outer.clone(),
                label: "Outer".into(),
                required: true,
            });
        }
        if let ResourceBinding::Inline { value } = &mut session.document.profile.wheel {
            value.rings[0].geometry = RingGeometry {
                inner_radius: 108.0,
                outer_radius: 124.0,
            };
            value.rings.push(RingSpec {
                chart_slot: outer,
                point_role: PointRole::Comparison,
                geometry: RingGeometry {
                    inner_radius: 134.0,
                    outer_radius: 150.0,
                },
            });
        }
        view.overrides.aspect_layers = AspectLayerVisibility {
            radix_intra: false,
            comparison_intra: false,
            cross_chart: true,
        };
        session.active_chart = Some(emmy);
    }
    session
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;
    #[test]
    fn seed_is_idempotent_and_tombstones_are_not_revived() {
        let repository = mirabile_store::MemoryRepository::default();
        block_on(initialize(&repository)).unwrap();
        block_on(initialize(&repository)).unwrap();
        assert_eq!(repository.revision_count(), 2);
        block_on(repository.delete(
            emmy_definition_id(),
            mirabile_core::Revision::INITIAL,
            Timestamp::from_unix_millis(1),
        ))
        .unwrap();
        block_on(initialize(&repository)).unwrap();
        assert_eq!(repository.revision_count(), 3);
        assert!(matches!(
            block_on(repository.get_head(emmy_definition_id())).unwrap(),
            Some(mirabile_store::ResourceState::Deleted(_))
        ));
    }
}
