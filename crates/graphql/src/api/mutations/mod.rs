#[cfg(any(test, feature = "transport"))]
pub mod add_invite_link_domain_restriction;
#[cfg(feature = "cloud_sync")]
pub mod add_object_guests;
#[cfg(feature = "cloud_sync")]
pub mod bulk_create_objects;
#[cfg(any(test, feature = "transport"))]
pub mod confirm_file_artifact_upload;
#[cfg(any(test, feature = "transport"))]
pub mod create_agent_task;
pub mod create_anonymous_user;
#[cfg(any(test, feature = "transport"))]
pub mod create_file_artifact_upload_target;
#[cfg(feature = "cloud_sync")]
pub mod create_folder;
#[cfg(feature = "cloud_sync")]
pub mod create_generic_string_object;
#[cfg(any(test, feature = "transport"))]
pub mod create_managed_mcp_client_config;
#[cfg(any(test, feature = "transport"))]
pub mod create_managed_secret;
#[cfg(feature = "cloud_sync")]
pub mod create_notebook;
#[cfg(any(test, feature = "transport"))]
pub mod create_simple_integration;
#[cfg(any(test, feature = "transport"))]
pub mod create_team;
#[cfg(feature = "cloud_sync")]
pub mod create_workflow;
#[cfg(any(test, feature = "transport"))]
pub mod delete_ai_conversation;
#[cfg(any(test, feature = "transport"))]
pub mod delete_invite_link_domain_restriction;
#[cfg(any(test, feature = "transport"))]
pub mod delete_managed_secret;
#[cfg(feature = "cloud_sync")]
pub mod delete_object;
#[cfg(any(test, feature = "transport"))]
pub mod delete_runner;
#[cfg(any(test, feature = "transport"))]
pub mod delete_team_invite;
#[cfg(feature = "cloud_sync")]
pub mod empty_trash;
#[cfg(feature = "api_keys")]
pub mod expire_api_key;
#[cfg(feature = "api_keys")]
pub mod generate_api_key;
#[cfg(feature = "codebase_indexing")]
pub mod generate_code_embeddings;
#[cfg(feature = "cloud_sync")]
pub mod give_up_notebook_edit_access;
#[cfg(feature = "cloud_sync")]
pub mod grab_notebook_edit_access;
#[cfg(any(test, feature = "transport"))]
pub mod issue_task_identity_token;
#[cfg(any(test, feature = "transport"))]
pub mod join_team_with_team_discovery;
#[cfg(feature = "cloud_sync")]
pub mod leave_object;
#[cfg(any(test, feature = "transport"))]
pub mod mint_custom_token;
#[cfg(feature = "cloud_sync")]
pub mod move_object;
#[cfg(feature = "codebase_indexing")]
pub mod populate_merkle_tree_cache;
#[cfg(any(test, feature = "transport"))]
pub mod purchase_addon_credits;
#[cfg(feature = "cloud_sync")]
pub mod record_object_action;
#[cfg(feature = "cloud_sync")]
pub mod remove_object_guest;
#[cfg(feature = "cloud_sync")]
pub mod remove_object_link_permissions;
#[cfg(any(test, feature = "transport"))]
pub mod remove_user_from_team;
#[cfg(any(test, feature = "transport"))]
pub mod rename_team;
#[cfg(any(test, feature = "transport"))]
pub mod request_bonus;
#[cfg(any(test, feature = "transport"))]
pub mod reset_invite_links;
#[cfg(any(test, feature = "transport"))]
pub mod send_team_invite_email;
#[cfg(any(test, feature = "transport"))]
pub mod set_is_invite_link_enabled;
#[cfg(feature = "cloud_sync")]
pub mod set_object_link_permissions;
#[cfg(any(test, feature = "transport"))]
pub mod set_team_discoverability;
#[cfg(any(test, feature = "transport"))]
pub mod set_team_member_role;
#[cfg(any(test, feature = "transport"))]
pub mod share_block;
#[cfg(any(test, feature = "transport"))]
pub mod stripe_billing_portal;
#[cfg(feature = "cloud_sync")]
pub mod transfer_generic_string_object_owner;
#[cfg(feature = "cloud_sync")]
pub mod transfer_notebook_owner;
#[cfg(any(test, feature = "transport"))]
pub mod transfer_team_ownership;
#[cfg(feature = "cloud_sync")]
pub mod transfer_workflow_owner;
#[cfg(feature = "cloud_sync")]
pub mod trash_object;
#[cfg(any(test, feature = "transport"))]
pub mod unshare_block;
#[cfg(feature = "cloud_sync")]
pub mod untrash_object;
#[cfg(any(test, feature = "transport"))]
pub mod update_agent_task;
#[cfg(feature = "cloud_sync")]
pub mod update_folder;
#[cfg(feature = "cloud_sync")]
pub mod update_generic_string_object;
#[cfg(any(test, feature = "transport"))]
pub mod update_managed_secret;
#[cfg(feature = "codebase_indexing")]
pub mod update_merkle_tree;
#[cfg(feature = "cloud_sync")]
pub mod update_notebook;
#[cfg(feature = "cloud_sync")]
pub mod update_object_guests;
#[cfg(any(test, feature = "transport"))]
pub mod update_onboarding_survey_status;
#[cfg(any(test, feature = "transport"))]
pub mod update_user_settings;
#[cfg(feature = "cloud_sync")]
pub mod update_workflow;
#[cfg(any(test, feature = "transport"))]
pub mod update_workspace_settings;
#[cfg(any(test, feature = "transport"))]
pub mod upsert_runner;
