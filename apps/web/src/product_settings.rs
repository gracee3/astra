use crate::{
    chart_editor::{
        coordinate_options, coordinate_value, house_options, house_value, parse_coordinates,
        parse_houses, zodiac_options,
    },
    dispatcher::WorkbenchCoordinator,
    product_pages::{dispatch, option},
    workbench_controls::{BufferedNumberField, EnumSelect, Toggle},
};
use leptos::prelude::*;
use mirabile_app::{
    AppIntent, AppReadModel, ChartSlotId, ProductAction, Theme, ThemeSelectionV1,
    ViewDisplayPatchV1, ZodiacSpec,
};

fn patch(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
    address: &str,
    patch: ViewDisplayPatchV1,
) {
    if let Some(view_id) = model.get_untracked().workspace.active_view {
        dispatch(
            dispatcher,
            address,
            AppIntent::ApplyViewDisplayPatch { view_id, patch },
        );
    }
}

#[component]
pub(super) fn ProductSettings(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
) -> impl IntoView {
    let disabled = Signal::derive(move || {
        model.get().active_view.is_none() || model.get().chart_editor.is_some()
    });
    let rotation = RwSignal::new(String::new());
    let rotation_error = RwSignal::new(None);
    view! {
        <div class="page-heading"><div><h1>"Settings"</h1><p>"Display changes apply to this view and are saved with the workspace."</p></div></div>
        <div class="settings-sections">
        <section><h2>"Points"</h2><p>"Displayed points"</p>
            <For each=move||model.get().active_view.map(|v|v.display.slots.into_iter().map(|s|s.slot).collect::<Vec<_>>()).unwrap_or_default() key=|slot|slot.clone() children=move|slot|{
                let slot=StoredValue::new(slot);
                view!{<fieldset><legend>{move||model.get().product.slots.into_iter().find(|s|s.slot==slot.get_value()).map_or_else(||slot.get_value().to_string(), |s|s.label)}</legend>
                <For each=move||model.get().active_view.and_then(|v|v.display.slots.into_iter().find(|s|s.slot==slot.get_value())).map(|s|s.points.into_iter().map(|p|(p.point_id,p.label)).collect::<Vec<_>>()).unwrap_or_default() key=|p|p.0.clone() children=move|(point,label)|{
                    let point=StoredValue::new(point);let address=format!("product.point[point={},slot={}]",point.get_value(),slot.get_value());let origin=address.clone();
                    view!{<Toggle address label checked=Signal::derive(move||model.get().active_view.and_then(|v|v.display.slots.into_iter().find(|s|s.slot==slot.get_value())).and_then(|s|s.points.into_iter().find(|p|p.point_id==point.get_value())).is_some_and(|p|p.visible)) disabled
                    on_change=Callback::new(move|visible:bool|{let mut value=ViewDisplayPatchV1::default();value.point_visibility.entry(slot.get_value().to_string()).or_default().hidden.insert(point.get_value(),!visible);patch(model,dispatcher,&origin,value);})/>}
                }/></fieldset>}
            }/>
        </section>
        <section><h2>"Aspects"</h2><AspectSettings model dispatcher/>
            {[ ("inner","Within Inner"),("outer","Within Outer"),("cross","Between charts") ].into_iter().map(|(id,label)|{let address=format!("product.aspect-layer[layer={id}]");let origin=address.clone();view!{
                <Toggle address label=label.into() disabled checked=Signal::derive(move||model.get().active_view.is_some_and(|v|match id{"inner"=>v.display.aspect_layers.radix_intra,"outer"=>v.display.aspect_layers.comparison_intra,_=>v.display.aspect_layers.cross_chart}))
                on_change=Callback::new(move|enabled:bool|{let mut value=ViewDisplayPatchV1::default();match id{"inner"=>value.radix_intra_aspects=Some(enabled),"outer"=>value.comparison_intra_aspects=Some(enabled),_=>value.cross_chart_aspects=Some(enabled)}patch(model,dispatcher,&origin,value);})/>
            }}).collect_view()}
        </section>
        <section><h2>"Wheel Appearance"</h2>
            <For each=move||model.get().active_view.map(|v|v.display.slots.into_iter().map(|s|s.slot).collect::<Vec<_>>()).unwrap_or_default() key=|slot|slot.clone() children=move|slot|{
                let slot=StoredValue::new(slot);let address=format!("product.ring[slot={}]",slot.get_value());let origin=address.clone();let label=format!("{} ring",if slot.get_value().as_str()=="comparison"{"Outer"}else{"Inner"});view!{
                    <Toggle address label disabled checked=Signal::derive(move||model.get().active_view.and_then(|v|v.display.slots.into_iter().find(|s|s.slot==slot.get_value())).is_some_and(|s|s.visible)) on_change=Callback::new(move|visible:bool|{let mut value=ViewDisplayPatchV1::default();value.ring_visibility.insert(slot.get_value().to_string(),visible);patch(model,dispatcher,&origin,value);})/>
                }
            }/>
            {[("zodiac-boundaries","Zodiac boundaries"),("zodiac-labels","Zodiac labels"),("house-cusps","House cusps"),("house-numbers","House numbers"),("degree-labels","Degree labels"),("retrograde-markers","Retrograde markers")].into_iter().map(|(id,label)|{
                let address=format!("product.appearance[field={id}]");let origin=address.clone();view!{
                    <Toggle address label=label.into() disabled checked=Signal::derive(move||model.get().active_view.is_some_and(|v|{let w=v.display.wheel;match id{"zodiac-boundaries"=>w.zodiac_boundaries,"zodiac-labels"=>w.zodiac_labels,"house-cusps"=>w.house_cusps,"house-numbers"=>w.house_numbers,"degree-labels"=>w.degree_labels,_=>w.retrograde_markers}}))
                    on_change=Callback::new(move|enabled:bool|{let mut value=ViewDisplayPatchV1::default();match id{"zodiac-boundaries"=>value.zodiac_boundaries=Some(enabled),"zodiac-labels"=>value.zodiac_labels=Some(enabled),"house-cusps"=>value.house_cusps=Some(enabled),"house-numbers"=>value.house_numbers=Some(enabled),"degree-labels"=>value.degree_labels=Some(enabled),_=>value.retrograde_markers=Some(enabled)}patch(model,dispatcher,&origin,value);})/>
                }
            }).collect_view()}
            <BufferedNumberField address="product.rotation".into() label="Rotation (degrees)".into() authoritative=Signal::derive(move||model.get().active_view.and_then(|v|v.display.rotation).map_or(0.0,mirabile_app::Angle::degrees).to_string()) disabled buffer=rotation error=rotation_error
                parser=Callback::new(|text:String|text.parse::<f64>().ok().filter(|v|v.is_finite()).map(|v|v.to_string()).ok_or_else(||"Enter a finite angle".into()))
                on_commit=Callback::new(move|text:String|if let Ok(value)=text.parse(){patch(model,dispatcher,"product.rotation",ViewDisplayPatchV1{rotation_degrees:Some(value),..Default::default()});})/>
            <EnumSelect address="product.theme".into() label="Theme".into() disabled value=Signal::derive(move||if model.get().active_view.is_some_and(|v|v.display.theme==Theme::high_contrast_light()){"light"}else{"dark"}.into()) options=Signal::derive(||vec![option("dark","Mirabile Dark"),option("light","High Contrast Light")])
                on_change=Callback::new(move|value:String|patch(model,dispatcher,"product.theme",ViewDisplayPatchV1{theme:Some(if value=="light"{ThemeSelectionV1::HighContrastLight}else{ThemeSelectionV1::MirabileDark}),..Default::default()}))/>
        </section>
        <section><h2>"Chart Calculations"</h2><p>"Changing a saved chart creates a working variation."</p><CalculationSettings model dispatcher/></section>
        </div>
    }
}

#[component]
fn CalculationSettings(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
) -> impl IntoView {
    let target = Memo::new(move |_| {
        let snapshot = model.get();
        snapshot
            .product
            .slots
            .into_iter()
            .find(|s| Some(&s.slot) == snapshot.product.time_target.as_ref())
    });
    let disabled =
        Signal::derive(move || target.get().is_none() || model.get().chart_editor.is_some());
    view! {
        <EnumSelect address="product.calculation.target".into() label="Target chart".into() disabled value=Signal::derive(move||target.get().map(|s|s.slot.to_string()).unwrap_or_default()) options=Signal::derive(move||model.get().product.slots.into_iter().filter(|s|s.active).map(|s|option(s.slot.to_string(),format!("{} · {}",s.label,s.title))).collect())
            on_change=Callback::new(move|value:String|if let Ok(slot)=ChartSlotId::new(value){dispatch(dispatcher,"product.calculation.target",AppIntent::Product(ProductAction::SetTimeTarget(slot)));})/>
        {[("zodiac","Zodiac"),("houses","House system"),("coordinates","Coordinate system")].into_iter().map(|(id,label)|{let address=format!("product.calculation[field={id}]");let origin=address.clone();view!{
            <EnumSelect address label=label.into() disabled value=Signal::derive(move||target.get().map(|s|match id{"houses"=>house_value(s.calculation.houses),"coordinates"=>coordinate_value(s.calculation.coordinates),_=>match s.calculation.zodiac{ZodiacSpec::Tropical=>"tropical",ZodiacSpec::Sidereal { .. }=>"sidereal"}}.into()).unwrap_or_default())
                options=Signal::derive(move||match id{"houses"=>house_options(&model.get()),"coordinates"=>coordinate_options(&model.get()),_=>zodiac_options(&model.get())})
                on_change=Callback::new(move|value:String|if let Some(chart)=target.get_untracked(){let mut calculation=chart.calculation;match id{"houses"=>if let Some(value)=parse_houses(&value){calculation.houses=value},"coordinates"=>if let Some(value)=parse_coordinates(&value){calculation.coordinates=value},_=>if value=="tropical"{calculation.zodiac=ZodiacSpec::Tropical}}dispatch(dispatcher,&origin,AppIntent::Product(ProductAction::SetCalculation{view_id:chart.view_id,slot:chart.slot,calculation}));})/>
        }}).collect_view()}
        <ul class="capability-reasons">{move||{let authoring=model.get().authoring;authoring.house_systems.into_iter().filter_map(|c|c.disabled_reason.map(|reason|format!("{}: {reason}",c.label))).chain(authoring.coordinate_systems.into_iter().filter_map(|c|c.disabled_reason.map(|reason|format!("{}: {reason}",c.label)))).chain(authoring.zodiac_modes.into_iter().filter_map(|c|c.disabled_reason.map(|reason|format!("{}: {reason}",c.label)))).map(|reason|view!{<li>{reason}</li>}).collect_view()}}</ul>
    }
}

#[component]
fn AspectSettings(
    model: RwSignal<AppReadModel>,
    dispatcher: WorkbenchCoordinator,
) -> impl IntoView {
    let disabled = Signal::derive(move || model.get().chart_editor.is_some());
    view! {
        <p>"Points included in aspect analysis"</p>
        <For each=move||model.get().product.slots key=|s|s.slot.clone() children=move|chart|{
            let slot=StoredValue::new(chart.slot);view!{<fieldset><legend>{chart.label}</legend>
            <For each=move||model.get().product.aspect_points key=|p|p.clone() children=move|point|{
                let point=StoredValue::new(point);let label=point.get_value().to_string();let address=format!("product.aspect-point[point={},slot={}]",point.get_value(),slot.get_value());let origin=address.clone();
                view!{<Toggle address label disabled checked=Signal::derive(move||model.get().product.slots.into_iter().find(|s|s.slot==slot.get_value()).is_some_and(|s|s.aspected_points.contains(&point.get_value())))
                    on_change=Callback::new(move|included:bool|{let mut value=ViewDisplayPatchV1::default();value.aspect_membership.entry(slot.get_value().to_string()).or_default().insert(point.get_value(),included);patch(model,dispatcher,&origin,value);})/>}
            }/></fieldset>}
        }/>
        <p>"Aspect definitions"</p>
        <For each=move||model.get().product.aspects key=|a|a.id.clone() children=move|aspect|{
            let id=StoredValue::new(aspect.id);let buffer=RwSignal::new(String::new());let error=RwSignal::new(None);let toggle=format!("product.aspect-enabled[aspect={}]",id.get_value());let toggle_origin=toggle.clone();let orb=format!("product.aspect-orb[aspect={}]",id.get_value());let orb_origin=orb.clone();
            view!{<div class="aspect-definition">
                <Toggle address=toggle label=aspect.name disabled checked=Signal::derive(move||model.get().product.aspects.into_iter().find(|a|a.id==id.get_value()).is_some_and(|a|a.enabled)) on_change=Callback::new(move|enabled:bool|{let mut value=ViewDisplayPatchV1::default();value.aspect_enabled.insert(id.get_value(),enabled);patch(model,dispatcher,&toggle_origin,value);})/>
                <BufferedNumberField address=orb label="Orb (degrees)".into() disabled buffer error authoritative=Signal::derive(move||model.get().product.aspects.into_iter().find(|a|a.id==id.get_value()).map(|a|a.orbs.maximum.degrees().to_string()).unwrap_or_default())
                    parser=Callback::new(|text:String|text.parse::<f64>().ok().filter(|v|v.is_finite() && *v>=0.0 && *v<=180.0).map(|v|v.to_string()).ok_or_else(||"Enter an orb from 0 to 180 degrees".into()))
                    on_commit=Callback::new(move|text:String|if let Ok(degrees)=text.parse(){let mut value=ViewDisplayPatchV1::default();value.aspect_orbs_degrees.insert(id.get_value(),degrees);patch(model,dispatcher,&orb_origin,value);})/>
            </div>}
        }/>
    }
}
