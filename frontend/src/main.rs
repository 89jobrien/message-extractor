mod types;

use yew::prelude::*;

#[function_component(App)]
fn app() -> Html {
    html! {
        <div>
            <h1>{"Message Watcher"}</h1>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
