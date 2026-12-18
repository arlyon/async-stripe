#![recursion_limit = "256"]
#![deny(clippy::large_stack_frames)]
#![allow(clippy::large_enum_variant)]
#![allow(rustdoc::broken_intra_doc_links)]
#![allow(rustdoc::invalid_html_tags)]
#![allow(non_camel_case_types)]

//! This crate provides Rust bindings to the Stripe HTTP API, specifically
//! for requests mentioned in the `Terminal` section of the [Stripe API docs](https://stripe.com/docs/api)

extern crate self as stripe_terminal;

miniserde::make_place!(Place);
#[doc(hidden)]
pub mod deleted_terminal_configuration;
#[doc(inline)]
pub use deleted_terminal_configuration::*;
#[doc(hidden)]
pub mod deleted_terminal_device_deploy_group;
#[doc(inline)]
pub use deleted_terminal_device_deploy_group::*;
#[doc(hidden)]
pub mod deleted_terminal_location;
#[doc(inline)]
pub use deleted_terminal_location::*;
#[doc(hidden)]
pub mod deleted_terminal_reader;
#[doc(inline)]
pub use deleted_terminal_reader::*;
pub use terminal_configuration::types::*;
pub mod terminal_configuration;
pub use terminal_connection_token::types::*;
pub mod terminal_connection_token;
pub use terminal_deploy_plan::types::*;
pub mod terminal_deploy_plan;
pub use terminal_device_asset::types::*;
pub mod terminal_device_asset;
pub use terminal_device_asset_version::types::*;
pub mod terminal_device_asset_version;
pub use terminal_device_deploy_group::types::*;
pub mod terminal_device_deploy_group;
pub use terminal_location::types::*;
pub mod terminal_location;
pub use terminal_onboarding_link::types::*;
pub mod terminal_onboarding_link;
pub use terminal_reader::types::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_cellular_config;
pub mod terminal_reader;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_cellular_config::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_currency_specific_config;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_currency_specific_config::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_device_type_specific_config;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_device_type_specific_config::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_enterprise_peap_wifi;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_enterprise_peap_wifi::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_enterprise_tls_wifi;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_enterprise_tls_wifi::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_offline_config;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_offline_config::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_personal_psk_wifi;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_personal_psk_wifi::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_reader_security_config;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_reader_security_config::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_reboot_window;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_reboot_window::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_tipping;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_tipping::*;
#[doc(hidden)]
pub mod terminal_configuration_configuration_resource_wifi_config;
#[doc(inline)]
pub use terminal_configuration_configuration_resource_wifi_config::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_deferred_mandatory_update_configuration;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_deferred_mandatory_update_configuration::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_installation_status;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_installation_status::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_mandatory_update_configuration_v2;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_mandatory_update_configuration_v2::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_progress;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_progress::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_rollout_stage_info;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_rollout_stage_info::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_uninstallation_status;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_uninstallation_status::*;
#[doc(hidden)]
pub mod terminal_deploy_plan_deploy_plan_resource_uninstallation_status_progress;
#[doc(inline)]
pub use terminal_deploy_plan_deploy_plan_resource_uninstallation_status_progress::*;
#[doc(hidden)]
pub mod terminal_device_asset_device_asset_resource_android_apk;
#[doc(inline)]
pub use terminal_device_asset_device_asset_resource_android_apk::*;
#[doc(hidden)]
pub mod terminal_device_asset_version_device_asset_version_resource_android_apk;
#[doc(inline)]
pub use terminal_device_asset_version_device_asset_version_resource_android_apk::*;
#[doc(hidden)]
pub mod terminal_device_asset_version_device_asset_version_resource_app_review;
#[doc(inline)]
pub use terminal_device_asset_version_device_asset_version_resource_app_review::*;
#[doc(hidden)]
pub mod terminal_onboarding_link_apple_terms_and_conditions;
#[doc(inline)]
pub use terminal_onboarding_link_apple_terms_and_conditions::*;
#[doc(hidden)]
pub mod terminal_onboarding_link_link_options;
#[doc(inline)]
pub use terminal_onboarding_link_link_options::*;
#[doc(hidden)]
pub mod terminal_preferred_device_assets_v2;
#[doc(inline)]
pub use terminal_preferred_device_assets_v2::*;
#[doc(hidden)]
pub mod terminal_preferred_device_assets_v2_resource_android_apk;
#[doc(inline)]
pub use terminal_preferred_device_assets_v2_resource_android_apk::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_cart;
#[doc(inline)]
pub use terminal_reader_reader_resource_cart::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_choice;
#[doc(inline)]
pub use terminal_reader_reader_resource_choice::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_inputs_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_inputs_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_collect_payment_method_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_collect_payment_method_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_confirm_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_confirm_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_confirm_payment_intent_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_confirm_payment_intent_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_custom_text;
#[doc(inline)]
pub use terminal_reader_reader_resource_custom_text::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_deployment_details;
#[doc(inline)]
pub use terminal_reader_reader_resource_deployment_details::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_email;
#[doc(inline)]
pub use terminal_reader_reader_resource_email::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_file_metadata;
#[doc(inline)]
pub use terminal_reader_reader_resource_file_metadata::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_input;
#[doc(inline)]
pub use terminal_reader_reader_resource_input::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_line_item;
#[doc(inline)]
pub use terminal_reader_reader_resource_line_item::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_numeric;
#[doc(inline)]
pub use terminal_reader_reader_resource_numeric::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_phone;
#[doc(inline)]
pub use terminal_reader_reader_resource_phone::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_print_content;
#[doc(inline)]
pub use terminal_reader_reader_resource_print_content::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_process_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_payment_intent_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_process_payment_intent_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_setup_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_process_setup_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_process_setup_intent_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_process_setup_intent_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_reader_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_reader_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_refund_payment_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_refund_payment_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_refund_payment_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_refund_payment_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_selection;
#[doc(inline)]
pub use terminal_reader_reader_resource_selection::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_set_reader_display_action;
#[doc(inline)]
pub use terminal_reader_reader_resource_set_reader_display_action::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_signature;
#[doc(inline)]
pub use terminal_reader_reader_resource_signature::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_software;
#[doc(inline)]
pub use terminal_reader_reader_resource_software::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_text;
#[doc(inline)]
pub use terminal_reader_reader_resource_text::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_tipping_config;
#[doc(inline)]
pub use terminal_reader_reader_resource_tipping_config::*;
#[doc(hidden)]
pub mod terminal_reader_reader_resource_toggle;
#[doc(inline)]
pub use terminal_reader_reader_resource_toggle::*;
