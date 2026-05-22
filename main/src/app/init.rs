use yew::prelude::*;
use crate::app::class_info::class::PlayerSettings;
use crate::app::class_info::info::GlossaryPanel;


#[function_component(App)]
pub fn app() -> Html {
    html! { <div> <GlossaryPanel /> <PlayerSettings /> </div> }
}
