
#[cfg(any(target_family = "wasm", feature = "native"))]
extern crate gpui_kit as gpui;
mod titleband;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod titleband_view;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod terminal;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod view_bounds;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_harness;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_section;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod app;
#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod apps;
#[cfg(any(target_family = "wasm", feature = "native"))]
use pero_chat_ui::assets;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod components;
#[cfg(any(target_family = "wasm", feature = "native"))]
use pero_chat_ui::theme;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod view;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod sessions_view;
#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod session_workspace;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod documents;
#[cfg(any(target_family="wasm",feature="native"))]
mod web_documents;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_requests;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_changes;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_diff;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_checks;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_commits;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_reviews;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_discussions;
#[cfg(any(target_family="wasm",feature="native"))]
mod pull_request_index;
#[cfg(any(target_family="wasm",feature="native"))]
mod source_navigation;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod content_links;
#[cfg(any(target_family="wasm",feature="native"))]
mod icon_themes;

// Rendered only by the wasm Workbench; native builds compile it for its tests.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod cloud;
#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod project_compute;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod local_roadmap;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod project_view;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod project_deliveries;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod project_insights;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod research_projects;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod project_agent;
#[cfg(any(target_family = "wasm", feature = "native"))]
#[cfg(test)]
mod insights;
#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod projects;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_menu;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_view;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_pages;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_controls;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_computer;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_engram;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_mcp;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod settings_window;

#[cfg(any(target_family = "wasm", feature = "native"))]
mod contributions;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod remote;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod remote_connection;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod remote_view;

#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod cloud_links;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod desktop_login;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
pub mod native;
#[cfg(all(feature = "native-shell", target_os = "macos"))]
mod native_shell;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_distribution;
#[cfg(all(feature="native",not(target_family="wasm")))]
pub(crate) mod native_web;
#[cfg(all(feature="native",target_os="macos"))]
mod native_browser;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_chrome_relay;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_browser_sidebar;
#[cfg(all(feature = "native", feature = "native-probe", target_os = "macos"))]
mod native_browser_probe;
#[cfg(all(feature="native-probe",not(target_family="wasm")))]
mod native_web_probe;
#[cfg(all(feature = "native-probe", target_os = "macos"))]
mod native_web_composition_probe;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_cloud;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_desktop_chooser;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_run_desktop;

#[cfg(any(target_family = "wasm", feature = "native"))]
mod local_execution;

#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_device;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_harness;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_secrets;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_connectors;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_computer_hotkey;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_computer_permissions;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_screen_picker;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_live_pick;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_computer_preview;

#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod workspace;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod workspace_view;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod chat_dock_view;

#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod chat_dock;

#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod layout;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_restore;

#[cfg(any(target_family="wasm",feature="native"))]
mod document_save_as;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_sources;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_pane_views;

#[cfg(any(target_family = "wasm", feature = "native"))]
mod workspace_surface_views;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_draft_upload;

#[cfg_attr(not(any(target_family = "wasm", feature = "native")), allow(dead_code))]
mod workspace_close;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_pane_tabs;
#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_tab_actions;

#[cfg(any(target_family="wasm",feature="native"))]
mod workspace_recent;
#[cfg(any(target_family = "wasm", feature = "native"))]
mod spotlight;

#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_apps;
#[cfg(all(feature = "protocol-ready-harness", not(target_family = "wasm")))]
mod native_protocol_ready;
mod capability_dispatch;
#[cfg(all(not(target_family = "wasm"), any(test, feature = "native")))]
mod native_docling;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_docling_dialog;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_reproduction_dialog;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_python;
mod paper_workspace;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_app_surface;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_app_sdk;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_app_webview;
#[cfg(all(feature = "native", not(target_family = "wasm")))]
mod native_research_navigation;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_app_panels;
#[cfg(all(feature = "native", target_os = "macos"))]
mod native_accessibility;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod mcp_app;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_artifact_preview;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_mcp_view;
#[cfg(all(feature="native",not(target_family="wasm")))]
mod native_artifact_transport;
#[cfg(target_family="wasm")]
mod artifact_preview;

#[cfg(all(feature="native-probe",not(target_family="wasm")))]
mod native_app_probe;
#[cfg(all(feature = "native-probe", target_os = "macos"))]
mod native_computer_probe;
#[cfg(all(feature = "native-probe", not(target_family = "wasm")))]
mod native_connector_probe;

#[cfg(any(target_family="wasm", feature="native"))]
mod workspace_tools;

#[cfg(any(target_family="wasm", feature="native"))]
mod compute_view;

#[cfg(any(target_family="wasm", feature="native"))]
mod shortcuts;
#[cfg(any(target_family="wasm", feature="native"))]
mod settings_shortcuts;
