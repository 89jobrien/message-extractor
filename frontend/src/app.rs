//! Renders the interactive browser interface for viewing extracted messages.

use crate::types::{ConnectionStatus, MessageEvent};
use gloo_console as console;
use gloo_net::http::Request;
use gloo_timers::callback::Interval;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};
use yew::prelude::*;

/// Renders the message viewer and manages its filters, polling, and exports.
#[function_component(App)]
pub fn app() -> Html {
    let messages = use_state(Vec::<MessageEvent>::new);
    let connection_status = use_state(|| ConnectionStatus::Connecting);
    let show_controls = use_state(|| false);
    let filter_mode = use_state(|| "chat".to_string());
    let selected_provider = use_state(|| None::<String>);
    let search_query = use_state(|| String::new());
    let dark_mode = use_state(|| load_dark_mode());
    let message_limit = use_state(load_message_limit);
    let last_fetch_error = use_state(|| None::<String>);
    let last_fetch_count = use_state(|| None::<usize>);
    let is_loading = use_state(|| false);

    let fetch_messages = {
        let messages = messages.clone();
        let connection_status = connection_status.clone();
        let last_fetch_error = last_fetch_error.clone();
        let last_fetch_count = last_fetch_count.clone();
        let is_loading = is_loading.clone();
        let message_limit = message_limit.clone();

        Callback::from(move |load_all: bool| {
            let messages = messages.clone();
            let connection_status = connection_status.clone();
            let last_fetch_error = last_fetch_error.clone();
            let last_fetch_count = last_fetch_count.clone();
            let is_loading = is_loading.clone();
            let message_limit = message_limit.clone();
            let url = if load_all {
                "http://localhost:3030/messages?all=true".to_string()
            } else {
                format!("http://localhost:3030/messages?limit={}", *message_limit)
            };

            spawn_local(async move {
                is_loading.set(true);
                last_fetch_error.set(None);
                connection_status.set(ConnectionStatus::Connecting);
                match Request::get(&url).send().await {
                    Ok(response) => match response.json::<Vec<MessageEvent>>().await {
                        Ok(data) => {
                            last_fetch_count.set(Some(data.len()));
                            messages.set(data);
                            connection_status.set(ConnectionStatus::Connected);
                        }
                        Err(err) => {
                            let message = format!("{:?}", err);
                            last_fetch_error.set(Some(message.clone()));
                            connection_status
                                .set(ConnectionStatus::Error("Failed to parse messages".to_string()));
                            console::error!("Failed to parse messages:", message);
                        }
                    },
                    Err(err) => {
                        let message = format!("{:?}", err);
                        last_fetch_error.set(Some(message.clone()));
                        connection_status
                            .set(ConnectionStatus::Error("Request failed".to_string()));
                        console::error!("Failed to fetch messages:", message);
                    }
                }
                is_loading.set(false);
            });
        })
    };

    {
        let fetch_messages = fetch_messages.clone();
        let is_loading = is_loading.clone();
        use_effect_with((), move |_| {
            fetch_messages.emit(false);
            let interval_fetch = fetch_messages.clone();
            let handle = Interval::new(5000, move || {
                if *is_loading {
                    return;
                }
                interval_fetch.emit(false);
            });
            || drop(handle)
        });
    }

    // Auto-scroll to bottom when messages update
    {
        let messages = messages.clone();
        use_effect_with(messages.len(), move |_| {
            if let Some(window) = web_sys::window() {
                window.scroll_to_with_x_and_y(
                    0.0,
                    window
                        .document()
                        .and_then(|d| d.document_element())
                        .map(|e| e.scroll_height() as f64)
                        .unwrap_or(0.0),
                );
            }
            || {}
        });
    }

    // Filter messages
    let filtered_messages: Vec<MessageEvent> = messages
        .iter()
        .filter(|m| {
            // Provider filter
            if let Some(provider) = selected_provider.as_ref() {
                if &m.provider != provider {
                    return false;
                }
            }
            match filter_mode.as_str() {
                "chat" => {
                    if !is_chat_message(m) {
                        return false;
                    }
                }
                "conversational" => {
                    if !is_conversational(m) {
                        return false;
                    }
                }
                _ => {}
            }
            // Search filter
            if !search_query.is_empty() {
                if !m
                    .message
                    .content
                    .to_lowercase()
                    .contains(&search_query.to_lowercase())
                {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    html! {
        <div style={format!(
            "min-height: 100vh; font-family: 'SF Mono', 'Monaco', 'Courier New', monospace; {}",
            if *dark_mode {
                "background: #0a0e14; --bg-color: #0a0e14; --card-color: #151b24; --text-color: #e6edf3; --border-color: #30363d; --muted-text: #8b949e;"
            } else {
                "background: #f6f8fa; --bg-color: #f6f8fa; --card-color: #ffffff; --text-color: #0d1117; --border-color: #d0d7de; --muted-text: #57606a;"
            }
        )}>
            <div style="max-width: 1200px; margin: 0 auto; padding: 16px;">
                <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; padding-bottom: 8px; border-bottom: 1px solid var(--border-color);">
                    <h1 style="margin: 0; color: var(--text-color); font-size: 14px; font-weight: 600; text-transform: uppercase; letter-spacing: 2px;">
                        {"MSG_WATCHER"}
                    </h1>
                    <button
                        onclick={{
                            let show_controls = show_controls.clone();
                            move |_| show_controls.set(!*show_controls)
                        }}
                        style="background: transparent; color: #3b82f6; border: 1px solid #3b82f6; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 1px; transition: all 0.2s ease;"
                    >
                        {"CTRL"} {if *show_controls { " ▼" } else { " ▶" }}
                    </button>
                </div>

                // Control panel
                {
                    if *show_controls {
                        html! {
                            <div style="background: var(--card-color); border: 0; border-left: 2px solid #3b82f6; padding: 8px 12px; margin-bottom: 8px;">
                                <div style="display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 8px;">
                                    <div>
                                        <label style="display: block; font-size: 10px; font-weight: 600; color: #3b82f6; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 3px;">
                                            {"Filter Mode"}
                                        </label>
                                        <select
                                            onchange={{
                                                let filter_mode = filter_mode.clone();
                                                move |e: Event| {
                                                    let target = e.target().unwrap();
                                                    let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                                    filter_mode.set(select.value());
                                                }
                                            }}
                                            style="width: 100%; padding: 5px 8px; border: 1px solid var(--border-color); border-radius: 0; font-size: 12px; background: var(--bg-color); color: var(--text-color); font-family: inherit;"
                                        >
                                            <option value="chat" selected={filter_mode.as_str() == "chat"}>{"Chat Only"}</option>
                                            <option value="conversational" selected={filter_mode.as_str() == "conversational"}>{"Conversational"}</option>
                                            <option value="all" selected={filter_mode.as_str() == "all"}>{"Show All"}</option>
                                        </select>
                                    </div>
                                    <div>
                                        <label style="display: block; font-size: 10px; font-weight: 600; color: #3b82f6; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 3px;">
                                            {"Provider"}
                                        </label>
                                        <select
                                            onchange={{
                                                let selected_provider = selected_provider.clone();
                                                move |e: Event| {
                                                    let target = e.target().unwrap();
                                                    let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                                    let value = select.value();
                                                    selected_provider.set(if value.is_empty() { None } else { Some(value) });
                                                }
                                            }}
                                            style="width: 100%; padding: 5px 8px; border: 1px solid var(--border-color); border-radius: 0; font-size: 12px; background: var(--bg-color); color: var(--text-color); font-family: inherit;"
                                        >
                                            <option value="" selected={selected_provider.is_none()}>{"All"}</option>
                                            {
                                                for get_providers(&messages).iter().map(|p| {
                                                    let is_selected = selected_provider.as_ref() == Some(p);
                                                    html! {
                                                        <option value={p.clone()} selected={is_selected}>
                                                            {p.clone()}
                                                        </option>
                                                    }
                                                })
                                            }
                                        </select>
                                    </div>
                                    <div>
                                        <label style="display: block; font-size: 10px; font-weight: 600; color: #3b82f6; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 3px;">
                                            {"Fetch Limit"}
                                        </label>
                                        <input
                                            type="number"
                                            min="1"
                                            value={message_limit.to_string()}
                                            oninput={{
                                                let message_limit = message_limit.clone();
                                                move |e: InputEvent| {
                                                    let target = e.target().unwrap();
                                                    let input = target.dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                    if let Ok(value) = input.value().parse::<usize>() {
                                                        if value > 0 {
                                                            message_limit.set(value);
                                                            save_message_limit(value);
                                                        }
                                                    }
                                                }
                                            }}
                                            style="width: 100%; padding: 5px 8px; border: 1px solid var(--border-color); border-radius: 0; font-size: 12px; background: var(--bg-color); color: var(--text-color); font-family: inherit;"
                                        />
                                    </div>
                                    <div style="grid-column: 1 / -1;">
                                        <label style="display: block; font-size: 10px; font-weight: 600; color: #3b82f6; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 3px;">
                                            {"Search Messages"}
                                        </label>
                                        <div style="display: flex; gap: 8px;">
                                            <input
                                                type="text"
                                                placeholder="Search messages..."
                                                value={(*search_query).clone()}
                                                oninput={{
                                                    let search_query = search_query.clone();
                                                    move |e: InputEvent| {
                                                        let target = e.target().unwrap();
                                                        let input = target.dyn_into::<web_sys::HtmlInputElement>().unwrap();
                                                        search_query.set(input.value());
                                                    }
                                                }}
                                                style="flex: 1; padding: 5px 8px; border: 1px solid var(--border-color); border-radius: 0; font-size: 12px; background: var(--bg-color); color: var(--text-color); font-family: inherit;"
                                            />
                                            {
                                                if !search_query.is_empty() {
                                                    html! {
                                                        <button
                                                            onclick={{
                                                                let search_query = search_query.clone();
                                                                move |_| search_query.set(String::new())
                                                            }}
                                                            style="background: #ef4444; color: white; border: 1px solid currentColor; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 14px;"
                                                        >
                                                            {"CLR"}
                                                        </button>
                                                    }
                                                } else {
                                                    html! {}
                                                }
                                            }
                                        </div>
                                    </div>
                                    <div style="grid-column: 1 / -1; display: flex; gap: 8px;">
                                        <button
                                            onclick={{
                                                let dark_mode = dark_mode.clone();
                                                move |_| {
                                                    let new_value = !*dark_mode;
                                                    save_dark_mode(new_value);
                                                    dark_mode.set(new_value);
                                                }
                                            }}
                                            style={format!(
                                                "background: {}; color: white; border: 1px solid currentColor; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 14px;",
                                                if *dark_mode { "#f59e0b" } else { "#6b7280" }
                                            )}
                                        >
                                            {if *dark_mode { "LIGHT" } else { "DARK" }}
                                        </button>
                                        <button
                                            onclick={{
                                                let messages = messages.clone();
                                                let filter_mode = filter_mode.clone();
                                                let selected_provider = selected_provider.clone();
                                                let search_query = search_query.clone();
                                                move |_| {
                                                    let filtered: Vec<&MessageEvent> = messages.iter()
                                                        .filter(|m| {
                                                            // Provider filter
                                                            if let Some(provider) = selected_provider.as_ref() {
                                                                if &m.provider != provider {
                                                                    return false;
                                                                }
                                                            }
                                                            match filter_mode.as_str() {
                                                                "chat" => {
                                                                    if !is_chat_message(m) {
                                                                        return false;
                                                                    }
                                                                }
                                                                "conversational" => {
                                                                    if !is_conversational(m) {
                                                                        return false;
                                                                    }
                                                                }
                                                                _ => {}
                                                            }
                                                            // Search filter
                                                            if !search_query.is_empty() {
                                                                if !m.message.content.to_lowercase()
                                                                    .contains(&search_query.to_lowercase()) {
                                                                    return false;
                                                                }
                                                            }
                                                            true
                                                        })
                                                        .collect();
                                                    export_messages(&filtered);
                                                }
                                            }}
                                            style="background: #3b82f6; color: white; border: 1px solid currentColor; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 14px;"
                                        >
                                            {"EXPORT"}
                                        </button>
                                    </div>
                                </div>
                            </div>
                        }
                    } else {
                        html! {}
                    }
                }

                // Status bar
                <div style="background: var(--card-color); border-radius: 2px; padding: 12px; margin-bottom: 16px; border: 1px solid var(--border-color);">
                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span>{ (*connection_status).indicator() }</span>
                        <span style={format!("color: {}; font-weight: 500;", (*connection_status).color())}>
                            { (*connection_status).text() }
                        </span>
                    </div>
                    <div style="display: flex; align-items: center; gap: 8px; margin-top: 8px;">
                        <button
                            onclick={{
                                let fetch_messages = fetch_messages.clone();
                                move |_| fetch_messages.emit(false)
                            }}
                            disabled={*is_loading}
                            style="background: transparent; color: #3b82f6; border: 1px solid #3b82f6; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 1px;"
                        >
                            {"Refresh"}
                        </button>
                        <button
                            onclick={{
                                let fetch_messages = fetch_messages.clone();
                                move |_| fetch_messages.emit(true)
                            }}
                            disabled={*is_loading}
                            style="background: transparent; color: #16a34a; border: 1px solid #16a34a; border-radius: 0; padding: 4px 10px; cursor: pointer; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 1px;"
                        >
                            {"Load All"}
                        </button>
                        {
                            if *is_loading {
                                html! { <span style="color: var(--muted-text); font-size: 11px;">{"Loading..."}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </div>
                    <div style="margin-top: 8px; padding: 6px 8px; border: 1px dashed var(--border-color); background: var(--bg-color); font-size: 11px; color: var(--text-color);">
                        <span style="color: var(--muted-text); text-transform: uppercase; letter-spacing: 0.5px;">{"Debug"}</span>
                        <span style="margin-left: 8px;">{"Total: "}{messages.len()}</span>
                        <span style="margin-left: 8px;">{"Visible: "}{filtered_messages.len()}</span>
                        <span style="margin-left: 8px;">{"Limit: "}{*message_limit}</span>
                        {
                            if let Some(count) = &*last_fetch_count {
                                html! { <span style="margin-left: 8px;">{"Last fetch: "}{count}{" messages"}</span> }
                            } else {
                                html! {}
                            }
                        }
                        {
                            if let Some(error) = &*last_fetch_error {
                                html! { <span style="margin-left: 8px; color: #ef4444;">{"Fetch error: "}{error}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </div>
                </div>

                <div style="display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 12px;">
                    <div style="display: flex; align-items: center; gap: 8px;">
                        <span style="color: var(--muted-text); font-size: 10px; text-transform: uppercase; letter-spacing: 0.5px;">{"Filter"}</span>
                        <select
                            onchange={{
                                let filter_mode = filter_mode.clone();
                                move |e: Event| {
                                    let target = e.target().unwrap();
                                    let select = target.dyn_into::<web_sys::HtmlSelectElement>().unwrap();
                                    filter_mode.set(select.value());
                                }
                            }}
                            style="padding: 4px 8px; border: 1px solid var(--border-color); border-radius: 0; font-size: 11px; background: var(--bg-color); color: var(--text-color); font-family: inherit;"
                        >
                            <option value="chat" selected={filter_mode.as_str() == "chat"}>{"Chat Only"}</option>
                            <option value="conversational" selected={filter_mode.as_str() == "conversational"}>{"Conversational"}</option>
                            <option value="all" selected={filter_mode.as_str() == "all"}>{"Show All"}</option>
                        </select>
                    </div>
                </div>

                <ChatHistory
                    messages={filtered_messages.clone()}
                    total_messages={messages.len()}
                    search_query={(*search_query).clone()}
                />
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct TickerProps {
    messages: Vec<MessageEvent>,
}

#[function_component(Ticker)]
fn ticker(props: &TickerProps) -> Html {
    // Show only last 5 messages in the ticker for a focused feed
    let recent_messages: Vec<_> = props.messages.iter().rev().take(5).collect();

    html! {
        <div style="background: var(--card-color); border: 0; border-bottom: 1px solid var(--border-color); margin-bottom: 16px; overflow: hidden; position: relative; height: 32px;">
            <div style="
                display: flex;
                gap: 48px;
                animation: scroll 20s linear infinite;
                white-space: nowrap;
                padding: 8px 0;
            ">
                {
                    // Duplicate messages twice for seamless loop
                    for recent_messages.iter().cycle().take(10).map(|msg| {
                        let preview = truncate_text(&msg.message.content, 60);

                        html! {
                            <span style="
                                display: inline-flex;
                                align-items: center;
                                gap: 8px;
                                font-family: 'SF Mono', 'Monaco', 'Courier New', monospace;
                                font-size: 11px;
                            ">
                                <span style="color: #3b82f6; font-weight: 600; text-transform: uppercase;">
                                    { &msg.provider }
                                </span>
                                <span style="color: var(--muted-text);">{"/"}</span>
                                <span style="color: var(--text-color); text-transform: uppercase;">
                                    { &msg.message.role }
                                </span>
                                <span style="color: var(--muted-text);">{":"}</span>
                                <span style="color: var(--text-color);">
                                    { preview }
                                </span>
                            </span>
                        }
                    })
                }
            </div>

            // CSS animation
            <style>
                {"
                    @keyframes scroll {
                        0% { transform: translateX(0); }
                        100% { transform: translateX(-50%); }
                    }
                "}
            </style>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ChatHistoryProps {
    messages: Vec<MessageEvent>,
    total_messages: usize,
    search_query: String,
}

#[function_component(ChatHistory)]
fn chat_history(props: &ChatHistoryProps) -> Html {
    html! {
        <div>
            <div style="display: flex; justify-content: space-between; align-items: center; color: var(--muted-text); font-size: 10px; margin-bottom: 8px;">
                <span>
                    {props.messages.len()} {" messages"}
                    {
                        if props.messages.len() != props.total_messages {
                            html! {
                                <span>{" (filtered from "}{props.total_messages}{")"}</span>
                            }
                        } else {
                            html! {}
                        }
                    }
                </span>
                <span style="text-transform: uppercase; letter-spacing: 0.5px;">
                    {"CHAT HISTORY"}
                </span>
            </div>
            <div style="display: flex; flex-direction: column; gap: 4px; overflow-y: auto; padding-right: 4px; max-height: 65vh;">
                {
                    if props.messages.is_empty() {
                        if props.total_messages == 0 {
                            html! { <p style="color: var(--muted-text); font-size: 12px;">{"Waiting for messages..."}</p> }
                        } else {
                            html! { <p style="color: var(--muted-text); font-size: 12px;">{"No messages match the current filters."}</p> }
                        }
                    } else {
                        html! {
                            <>
                                { for props.messages.iter().map(|m| html! {
                                    <ChatMessage
                                        event={(*m).clone()}
                                        search_query={props.search_query.clone()}
                                    />
                                }) }
                            </>
                        }
                    }
                }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ChatMessageProps {
    event: MessageEvent,
    search_query: String,
}

#[function_component(ChatMessage)]
fn chat_message(props: &ChatMessageProps) -> Html {
    let is_user = props.event.message.role.to_lowercase() == "user";
    let is_expanded = use_state(|| false);

    let toggle_expanded = {
        let is_expanded = is_expanded.clone();
        Callback::from(move |_| is_expanded.set(!*is_expanded))
    };

    // Extract session filename from path
    let session_name = props
        .event
        .file_path
        .split('/')
        .last()
        .unwrap_or("unknown")
        .trim_end_matches(".jsonl")
        .trim_end_matches(".json");

    html! {
        <div style={format!(
            "display: flex; flex-direction: column; align-items: {}; margin-bottom: 2px;",
            if is_user { "flex-end" } else { "flex-start" }
        )}>
            // Metadata bar
            <div style="display: flex; gap: 6px; align-items: center; margin-bottom: 2px; font-size: 10px; flex-wrap: wrap;">
                <span style="color: #3b82f6; font-weight: 600; text-transform: uppercase; letter-spacing: 0.3px;">
                    { &props.event.provider }
                </span>
                <span style="color: var(--muted-text);">{"/"}</span>
                <span style={format!(
                    "color: {}; text-transform: uppercase; font-weight: 600;",
                    if is_user { "#10b981" } else { "#8b5cf6" }
                )}>
                    { &props.event.message.role }
                </span>
                <span style="color: var(--muted-text); font-size: 9px; font-style: italic; max-width: 200px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;" title={props.event.file_path.clone()}>
                    { session_name }
                </span>
                {
                    if let Some(ts) = &props.event.message.timestamp {
                        html! {
                            <span style="color: var(--muted-text); font-size: 9px;">
                                { format_relative_time(ts) }
                            </span>
                        }
                    } else {
                        html! {}
                    }
                }
                <span style="color: var(--muted-text); font-size: 9px; cursor: pointer;" onclick={toggle_expanded.clone()}>
                    {if *is_expanded { "▼" } else { "▶" }}
                </span>
            </div>

            // Message bubble
            <div
                style={format!(
                    "background: {}; border: 0; border-left: 2px solid {}; padding: 6px 10px; max-width: 80%; font-family: 'SF Mono', 'Monaco', 'Courier New', monospace; font-size: 12px; line-height: 1.4; cursor: pointer; {}",
                    if is_user { "var(--card-color)" } else { "var(--card-color)" },
                    if is_user { "#10b981" } else { "#8b5cf6" },
                    if *is_expanded { "" } else { "max-height: 140px; overflow-y: auto;" }
                )}
                onclick={toggle_expanded}
            >
                {
                    if *is_expanded {
                        html! {
                            <div style="color: var(--text-color);">
                                { highlight_code(&props.event.message.content, &props.search_query) }
                            </div>
                        }
                    } else {
                        html! {
                            <div style="color: var(--muted-text);">
                                { highlight_code(&props.event.message.content, &props.search_query) }
                            </div>
                        }
                    }
                }
            </div>
        </div>
    }
}

/// Filters for conversational messages between user and assistant.
///
/// Excludes:
/// - System messages
/// - Messages containing XML tags (e.g., </thinking>, <observation/>)
fn is_conversational(event: &&MessageEvent) -> bool {
    if !is_chat_message(event) {
        return false;
    }

    // Check content doesn't contain XML tags
    !event.message.content.contains("</") && !event.message.content.contains("/>")
}

fn is_chat_message(event: &&MessageEvent) -> bool {
    matches!(
        event.message.role.to_lowercase().as_str(),
        "user" | "assistant"
    )
}

/// Load dark mode preference from localStorage
fn load_dark_mode() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("dark_mode").ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(false)
}

fn load_message_limit() -> usize {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("message_limit").ok().flatten())
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(500)
}

/// Save dark mode preference to localStorage
fn save_dark_mode(enabled: bool) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("dark_mode", if enabled { "true" } else { "false" });
    }
}

fn save_message_limit(value: usize) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("message_limit", &value.to_string());
    }
}

/// Format timestamp as relative time (e.g., "2 mins ago")
fn format_relative_time(timestamp: &str) -> String {
    // Try to parse ISO 8601 timestamp
    let _parsed = timestamp
        .split('T')
        .nth(1)
        .and_then(|time| time.split(['Z', '+', '-']).next())
        .and_then(|time_str| {
            let parts: Vec<&str> = time_str.split(':').collect();
            if parts.len() >= 3 {
                let h = parts[0].parse::<u32>().ok()?;
                let m = parts[1].parse::<u32>().ok()?;
                let s = parts[2].split('.').next()?.parse::<u32>().ok()?;
                Some(h * 3600 + m * 60 + s)
            } else {
                None
            }
        });

    // For now, just show timestamp as-is (proper relative time requires current time)
    // In production, we'd use js_sys::Date to get current time and calculate difference
    format!("{}", timestamp)
}

/// Export filtered messages to JSON file
fn export_messages(messages: &[&MessageEvent]) {
    // Serialize to JSON
    let json = match serde_json::to_string_pretty(&messages) {
        Ok(j) => j,
        Err(e) => {
            console::error!("Failed to serialize messages:", format!("{:?}", e));
            return;
        }
    };

    // Create blob
    let array = js_sys::Array::new();
    array.push(&JsValue::from_str(&json));

    let options = BlobPropertyBag::new();
    options.set_type("application/json");

    let blob = match Blob::new_with_str_sequence_and_options(&array, &options) {
        Ok(b) => b,
        Err(e) => {
            console::error!("Failed to create blob:", format!("{:?}", e));
            return;
        }
    };

    // Create download link
    let url = match Url::create_object_url_with_blob(&blob) {
        Ok(u) => u,
        Err(e) => {
            console::error!("Failed to create object URL:", format!("{:?}", e));
            return;
        }
    };

    // Get current timestamp for filename
    let timestamp = js_sys::Date::new_0().to_iso_string();
    let filename = format!(
        "messages-{}.json",
        timestamp
            .as_string()
            .unwrap_or_else(|| "export".to_string())
            .replace(':', "-")
            .split('.')
            .next()
            .unwrap_or("export")
    );

    // Create and click download link
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            if let Ok(a) = document.create_element("a") {
                let _ = a.set_attribute("href", &url);
                let _ = a.set_attribute("download", &filename);
                if let Ok(element) = a.dyn_into::<HtmlElement>() {
                    element.click();
                }
            }
        }
    }

    // Release the temporary object URL after triggering the download.
    let _ = Url::revoke_object_url(&url);
}

/// Get unique provider list from messages
fn get_providers(messages: &[MessageEvent]) -> Vec<String> {
    let mut providers: Vec<String> = messages
        .iter()
        .map(|m| m.provider.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    providers.sort();
    providers
}

fn truncate_text(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", truncated)
    } else {
        truncated
    }
}

/// Highlight search matches in text
fn highlight_search(text: &str, query: &str) -> Html {
    if query.is_empty() {
        return html! { { text } };
    }

    let lower_text = text.to_lowercase();
    let lower_query = query.to_lowercase();
    let mut parts = Vec::new();
    let mut last_end = 0;

    while let Some(pos) = lower_text[last_end..].find(&lower_query) {
        let start = last_end + pos;
        let end = start + query.len();

        // Add text before match
        if start > last_end {
            parts.push(html! { <span>{ &text[last_end..start] }</span> });
        }

        // Add highlighted match
        parts.push(html! {
            <mark style="background: #fef08a; padding: 1px 2px; border-radius: 0px;">
                { &text[start..end] }
            </mark>
        });

        last_end = end;
    }

    // Add remaining text
    if last_end < text.len() {
        parts.push(html! { <span>{ &text[last_end..] }</span> });
    }

    html! { <span>{ for parts }</span> }
}

/// Apply basic syntax highlighting to code blocks with optional search highlighting
fn highlight_code(content: &str, search_query: &str) -> Html {
    if !content.contains("```") {
        return html! {
            <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">
                { highlight_search(content, search_query) }
            </pre>
        };
    }

    let mut parts = Vec::new();
    let mut remaining = content;

    while let Some(start) = remaining.find("```") {
        // Add text before code block
        if start > 0 {
            parts.push(
                html! { <span>{ highlight_search(&remaining[..start], search_query) }</span> },
            );
        }

        remaining = &remaining[start + 3..];

        // Find end of code block
        if let Some(end) = remaining.find("```") {
            let code_block = &remaining[..end];

            // Extract language (first line)
            let (lang, code) = if let Some(newline) = code_block.find('\n') {
                (&code_block[..newline], &code_block[newline + 1..])
            } else {
                ("", code_block)
            };

            parts.push(html! {
                <div style="background: #1f2937; border-radius: 2px; padding: 10px; margin: 6px 0;">
                    {if !lang.is_empty() {
                        html! { <div style="color: #9ca3af; font-size: 12px; margin-bottom: 8px;">{ lang }</div> }
                    } else {
                        html! {}
                    }}
                    <pre style="font-family: monospace; white-space: pre-wrap; margin: 0; color: #f9fafb;">
                        { highlight_search(code, search_query) }
                    </pre>
                </div>
            });

            remaining = &remaining[end + 3..];
        } else {
            // Unclosed code block, treat rest as code
            parts.push(html! {
                <pre style="font-family: monospace; white-space: pre-wrap; margin: 0;">
                    { highlight_search(remaining, search_query) }
                </pre>
            });
            break;
        }
    }

    // Add any remaining text
    if !remaining.is_empty() {
        parts.push(html! { <span>{ highlight_search(remaining, search_query) }</span> });
    }

    html! { <div>{ for parts }</div> }
}
