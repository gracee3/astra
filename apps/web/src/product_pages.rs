use crate::{
    chart_editor::ChartAuthoring,
    dispatcher::WorkbenchCoordinator,
    view_host::ViewHost,
    workbench_controls::{ActionControl, EnumSelect},
};
use leptos::{html, prelude::*};
use mirabile_app::{
    ActionSource, AppAction, AppIntent, AppReadModel, ChartRecord, ChartSlotId,
    ControlOptionDescriptor, ProductAction, StepDirection, TimeInterval, TimeZoneAssertion,
    WorkspaceSwitchAction,
};

pub(super) fn dispatch(dispatcher: WorkbenchCoordinator, address: &str, intent: AppIntent) {
    dispatcher.dispatch_from(
        intent,
        ActionSource::Human,
        Some(address.parse().expect("product semantic address")),
    );
}
pub(super) fn option(
    value: impl Into<String>,
    label: impl Into<String>,
) -> ControlOptionDescriptor {
    ControlOptionDescriptor {
        value: value.into(),
        label: label.into(),
        enabled: true,
        disabled_reason: None,
    }
}
pub(super) fn exact_time(record: &ChartRecord) -> String {
    let date = record.time.civil_datetime.date;
    let time = record.time.civil_datetime.time;
    let offset = match record.time.zone {
        TimeZoneAssertion::UniversalTime => "UTC +00:00".into(),
        TimeZoneAssertion::FixedOffset(offset) => {
            let seconds = offset.seconds();
            format!(
                "{}{:02}:{:02}",
                if seconds < 0 { "−" } else { "+" },
                seconds.abs() / 3600,
                seconds.abs() % 3600 / 60
            )
        }
        _ => format!("{:?}", record.time.zone),
    };
    format!(
        "{:04}-{:02}-{:02} · {:02}:{:02}:{:02} {offset}",
        date.year(),
        date.month(),
        date.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

#[component]
pub(super) fn ProductPages(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
) -> impl IntoView {
    let page = RwSignal::new("charts");
    let picker = RwSignal::new(None::<ChartSlotId>);
    let locked = Signal::derive(move || model.get().chart_editor.is_some());
    view! {
        <header class="product-header">
            <a class="product-brand" href="#" data-mirabile-control="product.home" data-mirabile-address="product.home" data-mirabile-kind="action" data-mirabile-enabled="true" on:click=move|event| {event.prevent_default();page.set("charts");}>"Mirabile"</a>
            <nav aria-label="Main navigation">
                {[ ("charts","Charts"),("wheel","Wheel"),("settings","Settings") ].into_iter().map(|(value,label)| view! {
                    <button type="button" class:active=move||page.get()==value aria-current=move||(page.get()==value).then_some("page")
                        data-mirabile-control="product.page" data-mirabile-address=format!("product.page[page={value}]") data-mirabile-kind="action" data-mirabile-enabled="true"
                        on:click=move|_|page.set(value)>{label}</button>
                }).collect_view()}
            </nav>
            <div class="product-workspace">
                <span class="workspace-name">{move||model.get().workspace.title}</span>
                <ActionControl address="product.workspace.save".into() label="Save workspace".into()
                    disabled=Signal::derive(move||model.get().chart_editor.is_some() || !model.get().availability(AppAction::SaveWorkspace).is_enabled())
                    on_activate=Callback::new(move|()|dispatch(dispatcher,"product.workspace.save",AppIntent::SaveWorkspace)) />
                <EnumSelect address="product.workspace.open".into() label="Open workspace".into() value=Signal::derive(String::new)
                    options=Signal::derive(move||std::iter::once(option("","Choose workspace…")).chain(model.get().library.workspaces.into_iter().map(|item|option(item.resource_id.to_string(),item.title))).collect())
                    disabled=Signal::derive(||false) on_change=Callback::new(move|value:String|if let Ok(resource_id)=value.parse(){dispatch(dispatcher,"product.workspace.open",AppIntent::OpenWorkspace{resource_id});}) />
            </div>
        </header>
        <div class="product-notice" role="status" aria-live="polite">{move||model.get().notice.filter(|notice|matches!(notice.kind,mirabile_app::AppNoticeKind::Warning|mirabile_app::AppNoticeKind::Conflict)).map(|notice|notice.message)}</div>
        {move||model.get().workspace.switch_decision.map(|decision|view!{
            <section class="product-switch" role="alert"><p>"Save changes before opening another workspace?"</p><p>{decision.reasons.join(" · ")}</p>
                {[("save","Save and open",WorkspaceSwitchAction::SaveAndSwitch),("discard","Discard and open",WorkspaceSwitchAction::DiscardAndSwitch),("stay","Stay here",WorkspaceSwitchAction::Stay)].into_iter().map(|(id,label,action)|{
                    let address=format!("product.workspace.switch[action={id}]"); let origin=address.clone();
                    view!{<ActionControl address label=label.into() disabled=Signal::derive(move||id=="save" && !decision.save_and_switch_enabled) on_activate=Callback::new(move|()|dispatch(dispatcher,&origin,AppIntent::ResolveWorkspaceSwitch{action}))/>}
                }).collect_view()}
            </section>
        })}
        <main class="product-page charts-page" data-product-page="charts" hidden=move||page.get()!="charts">
            <div class="page-heading"><div><h1>"Charts"</h1><p>"Choose the charts for your wheel."</p></div>
                <ActionControl address="product.view-wheel".into() label="View Wheel".into() disabled=Signal::derive(move||model.get().active_view.is_none()) on_activate=Callback::new(move|()|page.set("wheel"))/>
            </div>
            <div class="composition-controls">
                <EnumSelect address="product.composition".into() label="Composition".into()
                    value=Signal::derive(move||if model.get().product.slots.iter().filter(|slot|slot.active).count()>1 {"biwheel"}else{"single"}.into())
                    options=Signal::derive(||vec![option("single","Single"),option("biwheel","Biwheel")])
                    disabled=Signal::derive(move||locked.get()||!(1..=2).contains(&model.get().product.slots.len()))
                    on_change=Callback::new(move|value:String|if let Some(view_id)=model.get_untracked().workspace.active_view {dispatch(dispatcher,"product.composition",AppIntent::SetCompositionMode{view_id,biwheel:value=="biwheel"});})/>
                <ActionControl address="product.swap".into() label="Swap Inner / Outer".into() disabled=Signal::derive(move||locked.get()||model.get().product.slots.len()!=2)
                    on_activate=Callback::new(move|()|if let Some(view_id)=model.get_untracked().workspace.active_view{dispatch(dispatcher,"product.swap",AppIntent::SwapChartSlots{view_id});})/>
            </div>
            <div class="chart-cards">
                <For each={move||model.get().product.slots.into_iter().map(|slot|slot.slot).collect::<Vec<_>>()} key=|slot|slot.clone() children=move|slot|view!{<ChartCard model dispatcher chart_slot=slot picker/>}/>
            </div>
            <details class="product-editor" open=move||model.get().chart_editor.is_some()>
                <summary data-mirabile-control="product.editor" data-mirabile-address="product.editor" data-mirabile-kind="action" data-mirabile-enabled="true">"Chart editor"{move||model.get().product.editor_slot.map(|slot|format!(" · {}",if slot.as_str()=="comparison"{"Outer"}else{"Inner"}))}</summary>
                <ChartAuthoring model dispatcher/>
            </details>
        </main>
        <section class="product-page wheel-page" data-product-page="wheel" hidden=move||page.get()!="wheel">
            <div class="page-heading"><h1>"Wheel"</h1></div>
            <div class="wheel-chart-titles">{move||model.get().product.slots.into_iter().filter(|slot|slot.active).map(|slot|view!{<div><strong>{format!("{} · {}",slot.label,slot.title)}</strong><span>{exact_time(&slot.record)}</span></div>}).collect_view()}</div>
            <TimeControls model dispatcher/>
            <ViewHost model/>
            <ActionControl address="product.retry".into() label="Refresh wheel".into() disabled=Signal::derive(move||model.get().active_view.is_none()) on_activate=Callback::new(move|()|dispatch(dispatcher,"product.retry",AppIntent::RefreshActiveView))/>
        </section>
        <main class="product-page settings-page" data-product-page="settings" hidden=move||page.get()!="settings"><crate::product_settings::ProductSettings model dispatcher/></main>
        <ChartPicker model dispatcher picker/>
    }
}

#[component]
fn ChartCard(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
    chart_slot: ChartSlotId,
    picker: RwSignal<Option<ChartSlotId>>,
) -> impl IntoView {
    let slot = StoredValue::new(chart_slot);
    let card = Memo::new(move |_| {
        model
            .get()
            .product
            .slots
            .into_iter()
            .find(|candidate| candidate.slot == slot.get_value())
    });
    let locked = Signal::derive(move || model.get().chart_editor.is_some());
    view! {
        <article class="chart-card" hidden=move||card.get().is_some_and(|card|!card.active) data-slot=move||slot.get_value().to_string()>
            <p class="slot-role">{move||card.get().map(|card|if card.active {card.label}else{format!("{} · retained for biwheel",card.label)})}</p>
            <h2>{move||card.get().map(|card|card.title)}</h2>
            <p class="chart-time">{move||card.get().map(|card|exact_time(&card.record))}</p>
            <p>{move||card.get().and_then(|card|card.record.location).map(|location|format!("{} · {:.4}, {:.4}",location.display_name,location.latitude.degrees(),location.longitude.degrees()))}</p>
            <p class="chart-status">{move||card.get().map(|card|format!("{} · {}",if card.working{"Working chart"}else{"Saved chart"},card.calculation_state))}</p>
            <div class="card-actions">
                <ActionControl address=format!("product.choose[slot={}]",slot.get_value()) label="Choose Chart".into() disabled=locked on_activate=Callback::new(move|()|picker.set(Some(slot.get_value())))/>
                {[("now","Now"),("new","New Chart"),("edit","Edit")].into_iter().map(|(id,label)|{
                    let address=format!("product.{id}[slot={}]",slot.get_value()); let origin=address.clone();
                    view!{<ActionControl address label=label.into() disabled=locked on_activate=Callback::new(move|()|if let Some(card)=card.get_untracked(){let action=if id=="now"{ProductAction::CastNow{view_id:card.view_id,slot:card.slot}}else{ProductAction::BeginEditor{view_id:card.view_id,slot:card.slot,edit:id=="edit"}};dispatch(dispatcher,&origin,AppIntent::Product(action));})/>}
                }).collect_view()}
            </div>
            <div class="card-actions" hidden=move||!card.get().is_some_and(|card|card.working)>
                <ActionControl address=format!("product.reset[slot={}]",slot.get_value()) label="Reset to Saved".into() disabled=Signal::derive(move||locked.get()||card.get().is_none_or(|card| card.source_definition.is_none()))
                    on_activate=Callback::new(move|()|if let Some(card)=card.get_untracked(){dispatch(dispatcher,&format!("product.reset[slot={}]",card.slot),AppIntent::ResetWorkingChart{view_id:card.view_id,slot:card.slot});})/>
                <ActionControl address=format!("product.save-chart[slot={}]",slot.get_value()) label="Save as New Chart".into() disabled=locked on_activate=Callback::new(move|()|if let Some(card)=card.get_untracked(){dispatch(dispatcher,&format!("product.save-chart[slot={}]",card.slot),AppIntent::SaveChartDraft{instance_id:card.instance_id});})/>
            </div>
        </article>
    }
}

#[component]
fn ChartPicker(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
    picker: RwSignal<Option<ChartSlotId>>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let query = RwSignal::new(String::new());
    Effect::new(move || {
        if let Some(dialog) = dialog.get() {
            if picker.get().is_some() {
                let _ = dialog.show_modal();
            } else {
                dialog.close();
            }
        }
    });
    view! {
        <dialog class="chart-picker" node_ref=dialog on:cancel=move|_:web_sys::Event|picker.set(None)>
            <div class="page-heading"><h2>"Choose Chart"</h2><ActionControl address="product.picker.close".into() label="Close".into() disabled=Signal::derive(||false) on_activate=Callback::new(move|()|picker.set(None))/></div>
            <label>"Search charts"<input autofocus type="search" prop:value=move||query.get() on:input=move|event|query.set(event_target_value(&event)) data-mirabile-control="product.picker.search" data-mirabile-address="product.picker.search" data-mirabile-kind="text" data-mirabile-enabled="true"/></label>
            {["Favorites","Recent","All Charts"].into_iter().map(|group|view!{<section><h3>{group}</h3>{move||{
                let snapshot=model.get();let search=query.get().to_lowercase();
                let mut charts=snapshot.library.charts.into_iter().filter(|chart|format!("{} {}",chart.title,chart.subtitle).to_lowercase().contains(&search)).filter(|chart|match group{"Favorites"=>snapshot.local_preferences.favorites.contains(&chart.definition_id),"Recent"=>snapshot.local_preferences.recent_charts.contains(&chart.definition_id),_=>true}).collect::<Vec<_>>();
                if group=="Recent" {charts.sort_by_key(|chart|snapshot.local_preferences.recent_charts.iter().position(|id|*id==chart.definition_id));}
                charts.into_iter().map(|chart|{
                    let id=chart.definition_id;let favorite=snapshot.local_preferences.favorites.contains(&id);let group_id=if group=="All Charts"{"all"}else if group=="Recent"{"recent"}else{"favorites"};
                    let select=format!("product.picker.select[group={group_id},resource={id}]");let select_origin=select.clone();let star=format!("product.favorite[group={group_id},resource={id}]");let star_origin=star.clone();
                    view!{<div class="picker-row"><div><ActionControl address=select label=chart.title disabled=Signal::derive(||false) on_activate=Callback::new(move|()|if let (Some(slot),Some(view_id))=(picker.get_untracked(),model.get_untracked().workspace.active_view){dispatch(dispatcher,&select_origin,AppIntent::Product(ProductAction::SelectChart{view_id,slot,definition_id:id}));picker.set(None);})/><p>{chart.subtitle}</p></div>
                        <ActionControl address=star label=if favorite{"★ Unstar"}else{"☆ Star"}.into() disabled=Signal::derive(||false) on_activate=Callback::new(move|()|dispatch(dispatcher,&star_origin,AppIntent::SetChartFavorite{definition_id:id,favorite:!favorite}))/></div>}
                }).collect_view()
            }}</section>}).collect_view()}
        </dialog>
    }
}

#[component]
fn TimeControls(model: RwSignal<AppReadModel>, dispatcher: WorkbenchCoordinator) -> impl IntoView {
    let interval = RwSignal::new(TimeInterval::Day);
    let disabled = Signal::derive(move || {
        model.get().chart_editor.is_some() || model.get().product.time_target.is_none()
    });
    view! {
        <div class="time-controls">
            <EnumSelect address="product.time.target".into() label="Time target".into() value=Signal::derive(move||model.get().product.time_target.map(|slot|slot.to_string()).unwrap_or_default())
                options=Signal::derive(move||model.get().product.slots.into_iter().filter(|slot|slot.active).map(|slot|option(slot.slot.to_string(),format!("{} · {}",slot.label,slot.title))).collect()) disabled
                on_change=Callback::new(move|value:String|if let Ok(slot)=ChartSlotId::new(value){dispatch(dispatcher,"product.time.target",AppIntent::Product(ProductAction::SetTimeTarget(slot)));})/>
            <EnumSelect address="product.time.interval".into() label="Interval".into() value=Signal::derive(move||interval.get().label().into()) options=Signal::derive(||TimeInterval::ALL.into_iter().map(|value|option(value.label(),value.label())).collect()) disabled
                on_change=Callback::new(move|value:String|if let Some(selected)=TimeInterval::ALL.into_iter().find(|item|item.label()==value){interval.set(selected);})/>
            {[("backward","← Backward",StepDirection::Backward),("forward","Forward →",StepDirection::Forward)].into_iter().map(|(id,label,direction)|{
                let address=format!("product.time.{id}");let origin=address.clone();view!{<ActionControl address label=label.into() disabled on_activate=Callback::new(move|()|{let snapshot=model.get_untracked();if let(Some(view_id),Some(slot))=(snapshot.workspace.active_view,snapshot.product.time_target){dispatch(dispatcher,&origin,AppIntent::StepChartTime{view_id,slot,interval:interval.get_untracked(),direction});}})/>}
            }).collect_view()}
            <ActionControl address="product.time.now".into() label="Now".into() disabled on_activate=Callback::new(move|()|{let snapshot=model.get_untracked();if let(Some(view_id),Some(slot))=(snapshot.workspace.active_view,snapshot.product.time_target){dispatch(dispatcher,"product.time.now",AppIntent::ChartNow{view_id,slot});}})/>
        </div>
    }
}
