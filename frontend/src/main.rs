//! Starts the Yew message-viewer application in the browser.

mod app;
mod types;

use app::App;

fn main() {
    yew::Renderer::<App>::new().render();
}
