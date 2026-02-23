use crate::types::{ConnectionStatus, MessageEvent};
use yew::prelude::*;

#[function_component(App)]
pub fn app() -> Html {
    let _messages = use_state(Vec::<MessageEvent>::new);  // Will be used in Task 4
    let connection_status = use_state(|| ConnectionStatus::Connecting);

    html! {
        <div style="min-height: 100vh; background: #f9fafb;">
            <div style="max-width: 1200px; margin: 0 auto; padding: 20px;">
                <h1 style="margin: 0 0 20px 0; color: #111827;">
                    {"Message Watcher"}
                </h1>

                // Status bar
                <div style="background: white; border-radius: 8px; padding: 16px; margin-bottom: 20px; border: 1px solid #e5e7eb;">
                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span>{ (*connection_status).indicator() }</span>
                        <span style={format!("color: {}; font-weight: 500;", (*connection_status).color())}>
                            { (*connection_status).text() }
                        </span>
                    </div>
                </div>

                // Message list
                <div style="display: flex; flex-direction: column; gap: 12px;">
                    <p style="color: #6b7280;">{"Waiting for messages..."}</p>
                </div>
            </div>
        </div>
    }
}
