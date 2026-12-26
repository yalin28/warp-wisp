#[cfg(any(test, feature = "warp_managed_secrets"))]
use std::collections::HashMap;
#[cfg(feature = "warp_managed_secrets")]
use std::time::Duration;

#[cfg(feature = "warp_managed_secrets")]
use instant::Instant;
use serde::{Deserialize, Serialize};
use warp_cli::agent::Harness;
use warp_core::features::FeatureFlag;
#[cfg(any(test, feature = "ai_providers"))]
use warp_core::user_preferences::GetUserPreferences;
#[cfg(any(test, feature = "ai_providers"))]
use warp_errors::report_error;
#[cfg(feature = "warp_managed_secrets")]
use warp_managed_secrets::ManagedSecretManager;
#[cfg(any(test, feature = "warp_managed_secrets"))]
use warp_managed_secrets::{ManagedSecretValue, SecretOwner};
#[cfg(any(test, feature = "ai_providers"))]
use warpui::ModelContext;
#[cfg(feature = "warp_managed_secrets")]
use warpui::RequestState;
use warpui::{Entity, SingletonEntity};

use crate::ai::harness_display;
#[cfg(any(test, feature = "ai_providers"))]
use crate::auth::AuthStateProvider;
#[cfg(any(test, feature = "ai_providers"))]
use crate::auth::auth_manager::{AuthManager, AuthManagerEvent};
#[cfg(any(test, feature = "ai_providers"))]
use crate::network::{NetworkStatus, NetworkStatusEvent, NetworkStatusKind};
#[cfg(feature = "warp_managed_secrets")]
use crate::server::retry_strategies::{
    OUT_OF_BAND_REQUEST_RETRY_STRATEGY, is_transient_graphql_or_http_error,
};
#[cfg(any(test, feature = "ai_providers"))]
use crate::server::server_api::ServerApiProvider;
#[cfg(any(test, feature = "ai_providers"))]
use crate::workspaces::user_workspaces::{UserWorkspaces, UserWorkspacesEvent};

#[cfg(any(test, feature = "ai_providers"))]
const CACHE_KEY: &str = "AvailableHarnesses";
#[cfg(feature = "warp_managed_secrets")]
const AUTH_SECRET_FETCH_FAILURE_COOLDOWN: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HarnessModelInfo {
    pub id: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_level: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HarnessAvailability {
    pub harness: Harness,
    pub display_name: String,
    pub enabled: bool,
    #[serde(default)]
    pub available_models: Vec<HarnessModelInfo>,
}

/// Default fallback used before the server responds.
/// Oz is enabled by default so the UI is usable pre-fetch; the server
/// list (which respects admin overrides) replaces this once available.
#[cfg(any(test, feature = "ai_providers"))]
fn default_harnesses() -> Vec<HarnessAvailability> {
    vec![HarnessAvailability {
        harness: Harness::Oz,
        display_name: harness_display::display_name(Harness::Oz).to_string(),
        enabled: true,
        available_models: vec![],
    }]
}

#[derive(Debug, Clone)]
#[cfg(any(test, feature = "warp_managed_secrets"))]
pub enum AuthSecretFetchState {
    NotFetched,
    #[cfg_attr(not(feature = "warp_managed_secrets"), expect(dead_code))]
    Loading,
    Loaded(Vec<AuthSecretEntry>),
    #[cfg_attr(not(feature = "warp_managed_secrets"), expect(dead_code))]
    Failed(#[allow(dead_code)] String),
}

#[derive(Debug, Clone)]
#[cfg(any(test, feature = "warp_managed_secrets"))]
pub struct AuthSecretEntry {
    pub name: String,
    pub owner: SecretOwner,
}

pub enum HarnessAvailabilityEvent {
    #[cfg_attr(not(any(test, feature = "ai_providers")), expect(dead_code))]
    Changed,
    #[cfg_attr(not(feature = "warp_managed_secrets"), expect(dead_code))]
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretsLoaded,
    /// Emitted when a lazy auth-secrets fetch fails. Subscribers should
    /// re-render so any "Loading…" placeholders can transition to an
    /// error state — without this signal the picker would otherwise be
    /// stuck on the loading placeholder until the next refetch.
    #[cfg_attr(not(feature = "warp_managed_secrets"), expect(dead_code))]
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretsFetchFailed,
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretCreated {
        harness: Harness,
        name: String,
    },
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretCreationFailed {
        error: String,
    },
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretDeleted {
        harness: Harness,
        name: String,
        owner: SecretOwner,
    },
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    AuthSecretDeletionFailed {
        harness: Harness,
        name: String,
        owner: SecretOwner,
        error: String,
    },
}

#[derive(Default)]
pub struct HarnessAvailabilityModel {
    harnesses: Vec<HarnessAvailability>,
    #[cfg(any(test, feature = "warp_managed_secrets"))]
    auth_secrets: HashMap<Harness, AuthSecretFetchState>,
    #[cfg(feature = "warp_managed_secrets")]
    auth_secret_retry_after: HashMap<Harness, Instant>,
}

impl HarnessAvailabilityModel {
    #[cfg(any(test, feature = "ai_providers"))]
    pub fn new(ctx: &mut ModelContext<Self>) -> Self {
        let harnesses = get_cached(ctx).unwrap_or_else(default_harnesses);

        ctx.subscribe_to_model(&NetworkStatus::handle(ctx), |me, _, event, ctx| {
            if let NetworkStatusEvent::NetworkStatusChanged {
                new_status: NetworkStatusKind::Online,
            } = event
            {
                me.refresh(ctx);
            }
        });

        ctx.subscribe_to_model(&AuthManager::handle(ctx), |me, _, event, ctx| {
            if let AuthManagerEvent::AuthComplete = event {
                #[cfg(any(test, feature = "warp_managed_secrets"))]
                {
                    let cached_harnesses: Vec<Harness> = me.auth_secrets.keys().copied().collect();
                    for harness in cached_harnesses {
                        me.invalidate_auth_secrets(harness);
                    }
                }
                me.refresh(ctx);
            }
        });

        ctx.subscribe_to_model(&UserWorkspaces::handle(ctx), |me, _, event, ctx| {
            if let UserWorkspacesEvent::TeamsChanged = event {
                me.refresh(ctx);
            }
        });

        let me = Self {
            harnesses,
            #[cfg(any(test, feature = "warp_managed_secrets"))]
            auth_secrets: HashMap::new(),
            #[cfg(feature = "warp_managed_secrets")]
            auth_secret_retry_after: HashMap::new(),
        };
        me.refresh(ctx);
        me
    }

    pub fn available_harnesses(&self) -> &[HarnessAvailability] {
        &self.harnesses
    }

    pub fn display_name_for(&self, harness: Harness) -> &str {
        self.harnesses
            .iter()
            .find(|h| h.harness == harness)
            .map(|h| h.display_name.as_str())
            .unwrap_or_else(|| harness_display::display_name(harness))
    }

    /// Whether the harness selector should be shown (>1 known harness, including disabled).
    pub fn should_show_harness_selector(&self) -> bool {
        FeatureFlag::AgentHarness.is_enabled() && self.harnesses.len() > 1
    }

    /// Whether a harness is both known and enabled.
    pub fn is_harness_enabled(&self, harness: Harness) -> bool {
        self.harnesses
            .iter()
            .any(|h| h.harness == harness && h.enabled)
    }

    pub fn models_for(&self, harness: Harness) -> Option<&[HarnessModelInfo]> {
        self.harnesses
            .iter()
            .find(|h| h.harness == harness)
            .map(|h| h.available_models.as_slice())
            .filter(|m| !m.is_empty())
    }

    #[cfg(any(test, feature = "warp_managed_secrets"))]
    pub fn auth_secrets_for(&self, harness: Harness) -> &AuthSecretFetchState {
        self.auth_secrets
            .get(&harness)
            .unwrap_or(&AuthSecretFetchState::NotFetched)
    }

    #[cfg(feature = "warp_managed_secrets")]
    pub fn ensure_auth_secrets_fetched(&mut self, harness: Harness, ctx: &mut ModelContext<Self>) {
        match self.auth_secrets_for(harness) {
            AuthSecretFetchState::NotFetched => self.fetch_auth_secrets(harness, ctx),
            AuthSecretFetchState::Failed(_) if self.can_retry_auth_secret_fetch(harness) => {
                self.fetch_auth_secrets(harness, ctx);
            }
            AuthSecretFetchState::Failed(_)
            | AuthSecretFetchState::Loading
            | AuthSecretFetchState::Loaded(_) => {}
        }
    }

    #[cfg(feature = "warp_managed_secrets")]
    fn fetch_auth_secrets(&mut self, harness: Harness, ctx: &mut ModelContext<Self>) {
        let Some(agent_harness) = harness_to_graphql_harness(harness) else {
            return;
        };

        if !AuthStateProvider::as_ref(ctx).get().is_logged_in() {
            return;
        }

        self.auth_secrets
            .insert(harness, AuthSecretFetchState::Loading);
        self.auth_secret_retry_after.remove(&harness);

        let api = ServerApiProvider::as_ref(ctx).get_managed_secrets_client();
        ctx.spawn_with_retry_on_error_when(
            move || {
                let api = api.clone();
                let agent_harness = agent_harness.clone();
                async move { api.list_harness_auth_secrets(agent_harness).await }
            },
            OUT_OF_BAND_REQUEST_RETRY_STRATEGY,
            is_transient_graphql_or_http_error,
            move |me,
                  result: RequestState<Vec<warp_graphql::managed_secrets::ManagedSecret>>,
                  ctx| match result {
                RequestState::RequestSucceeded(secrets) => {
                    let entries = secrets
                        .into_iter()
                        .map(|s| AuthSecretEntry {
                            owner: secret_owner_from_space(&s.owner),
                            name: s.name,
                        })
                        .collect();
                    me.auth_secrets
                        .insert(harness, AuthSecretFetchState::Loaded(entries));
                    me.auth_secret_retry_after.remove(&harness);
                    ctx.emit(HarnessAvailabilityEvent::AuthSecretsLoaded);
                }
                RequestState::RequestFailedRetryPending(e) => {
                    log::warn!("Failed to fetch harness auth secrets; retrying: {e:#}");
                }
                RequestState::RequestFailed(e) => {
                    let msg = e.to_string();
                    report_error!(e.context("Failed to fetch harness auth secrets"));
                    me.auth_secrets
                        .insert(harness, AuthSecretFetchState::Failed(msg));
                    me.auth_secret_retry_after
                        .insert(harness, Instant::now() + AUTH_SECRET_FETCH_FAILURE_COOLDOWN);
                    // Notify subscribers so they can drop any
                    // "Loading…" placeholder rendered during the
                    // in-flight fetch and surface the error state.
                    ctx.emit(HarnessAvailabilityEvent::AuthSecretsFetchFailed);
                }
            },
        );
    }

    #[cfg(feature = "warp_managed_secrets")]
    fn can_retry_auth_secret_fetch(&self, harness: Harness) -> bool {
        self.auth_secret_retry_after
            .get(&harness)
            .map(|retry_after| Instant::now() >= *retry_after)
            .unwrap_or(true)
    }

    #[cfg(any(test, feature = "warp_managed_secrets"))]
    pub fn invalidate_auth_secrets(&mut self, harness: Harness) {
        self.auth_secrets.remove(&harness);
        #[cfg(feature = "warp_managed_secrets")]
        self.auth_secret_retry_after.remove(&harness);
    }

    #[cfg(any(test, feature = "warp_managed_secrets"))]
    pub fn create_auth_secret(
        &mut self,
        harness: Harness,
        name: String,
        value: ManagedSecretValue,
        owner: SecretOwner,
        ctx: &mut ModelContext<Self>,
    ) {
        #[cfg(feature = "warp_managed_secrets")]
        let create_future = {
            let manager = ManagedSecretManager::handle(ctx);
            manager.as_ref(ctx).create_secret(owner, name, value, None)
        };
        #[cfg(not(feature = "warp_managed_secrets"))]
        let create_future = {
            drop((name, value, owner));
            std::future::ready(Err::<warp_graphql::managed_secrets::ManagedSecret, _>(
                anyhow::anyhow!("Managed secrets are unavailable in this build"),
            ))
        };
        ctx.spawn(create_future, move |me, result, ctx| match result {
            Ok(secret) => {
                let entry = AuthSecretEntry {
                    name: secret.name.clone(),
                    owner: secret_owner_from_space(&secret.owner),
                };
                match me.auth_secrets.get_mut(&harness) {
                    Some(AuthSecretFetchState::Loaded(entries)) => {
                        entries.push(entry);
                    }
                    _ => {
                        me.auth_secrets
                            .insert(harness, AuthSecretFetchState::Loaded(vec![entry]));
                    }
                }
                ctx.emit(HarnessAvailabilityEvent::AuthSecretCreated {
                    harness,
                    name: secret.name,
                });
            }
            Err(e) => {
                let msg = e.to_string();
                report_error!(e.context("Failed to create harness auth secret"));
                ctx.emit(HarnessAvailabilityEvent::AuthSecretCreationFailed { error: msg });
            }
        });
    }

    #[cfg(any(test, feature = "warp_managed_secrets"))]
    pub fn delete_auth_secret(
        &mut self,
        harness: Harness,
        name: String,
        owner: SecretOwner,
        ctx: &mut ModelContext<Self>,
    ) {
        #[cfg(feature = "warp_managed_secrets")]
        let delete_future = {
            let manager = ManagedSecretManager::handle(ctx);
            manager
                .as_ref(ctx)
                .delete_secret(owner.clone(), name.clone())
        };
        #[cfg(not(feature = "warp_managed_secrets"))]
        let delete_future = std::future::ready(Err(anyhow::anyhow!(
            "Managed secrets are unavailable in this build"
        )));
        ctx.spawn(delete_future, move |me, result, ctx| match result {
            Ok(()) => {
                if let Some(AuthSecretFetchState::Loaded(entries)) =
                    me.auth_secrets.get_mut(&harness)
                {
                    remove_deleted_auth_secret_entry(entries, &name, &owner);
                }
                ctx.emit(HarnessAvailabilityEvent::AuthSecretDeleted {
                    harness,
                    name,
                    owner,
                });
            }
            Err(e) => {
                let msg = e.to_string();
                report_error!(e.context("Failed to delete harness auth secret"));
                ctx.emit(HarnessAvailabilityEvent::AuthSecretDeletionFailed {
                    harness,
                    name,
                    owner,
                    error: msg,
                });
            }
        });
    }

    #[cfg(any(test, feature = "ai_providers"))]
    pub fn refresh(&self, ctx: &mut ModelContext<Self>) {
        // The endpoint queries `user`, which requires auth.
        if !AuthStateProvider::as_ref(ctx).get().is_logged_in() {
            return;
        }

        let ai_client = ServerApiProvider::as_ref(ctx).get_ai_client();
        ctx.spawn(
            async move { ai_client.get_available_harnesses().await },
            |me, result, ctx| match result {
                Ok(new_harnesses) => {
                    let new_harnesses = normalize_harness_display_names(new_harnesses);
                    if new_harnesses != me.harnesses {
                        me.harnesses = new_harnesses;
                        me.cache(ctx);
                        // Invalidate cached auth secrets so the next menu open refetches.
                        #[cfg(any(test, feature = "warp_managed_secrets"))]
                        {
                            let stale: Vec<Harness> = me.auth_secrets.keys().copied().collect();
                            for harness in stale {
                                me.invalidate_auth_secrets(harness);
                            }
                        }
                        ctx.emit(HarnessAvailabilityEvent::Changed);
                    }
                }
                Err(e) => {
                    report_error!(e.context("Failed to fetch available harnesses"));
                }
            },
        );
    }

    #[cfg(any(test, feature = "ai_providers"))]
    fn cache(&self, ctx: &ModelContext<Self>) {
        if let Ok(serialized) = serde_json::to_string(&self.harnesses)
            && let Err(e) = ctx
                .private_user_preferences()
                .write_value(CACHE_KEY, serialized)
        {
            report_error!(anyhow::anyhow!(e).context("Failed to cache available harnesses"));
        }
    }
}

#[cfg(any(test, feature = "ai_providers"))]
fn get_cached(ctx: &ModelContext<HarnessAvailabilityModel>) -> Option<Vec<HarnessAvailability>> {
    let raw = ctx
        .private_user_preferences()
        .read_value(CACHE_KEY)
        .ok()??;
    serde_json::from_str::<Vec<HarnessAvailability>>(&raw)
        .ok()
        .map(normalize_harness_display_names)
}

#[cfg(any(test, feature = "ai_providers"))]
fn normalize_harness_display_names(
    harnesses: Vec<HarnessAvailability>,
) -> Vec<HarnessAvailability> {
    harnesses
        .into_iter()
        .map(|mut harness| {
            if harness.harness == Harness::Oz {
                harness.display_name = harness_display::display_name(Harness::Oz).to_string();
            }
            harness
        })
        .collect()
}

#[cfg(any(test, feature = "warp_managed_secrets"))]
fn secret_owner_from_space(space: &warp_graphql::object::Space) -> SecretOwner {
    match space.type_ {
        warp_graphql::object::SpaceType::Team => SecretOwner::Team {
            team_uid: space.uid.clone().into_inner(),
        },
        warp_graphql::object::SpaceType::User => SecretOwner::CurrentUser,
    }
}

#[cfg(any(test, feature = "warp_managed_secrets"))]
fn remove_deleted_auth_secret_entry(
    entries: &mut Vec<AuthSecretEntry>,
    name: &str,
    owner: &SecretOwner,
) {
    entries.retain(|entry| entry.name.as_str() != name || &entry.owner != owner);
}
#[cfg(feature = "warp_managed_secrets")]
fn harness_to_graphql_harness(harness: Harness) -> Option<warp_graphql::ai::AgentHarness> {
    match harness {
        Harness::Oz => Some(warp_graphql::ai::AgentHarness::Oz),
        Harness::Claude => Some(warp_graphql::ai::AgentHarness::ClaudeCode),
        Harness::Gemini => Some(warp_graphql::ai::AgentHarness::Gemini),
        Harness::Codex => Some(warp_graphql::ai::AgentHarness::Codex),
        Harness::OpenCode | Harness::Unknown => None,
    }
}

impl Entity for HarnessAvailabilityModel {
    type Event = HarnessAvailabilityEvent;
}

impl SingletonEntity for HarnessAvailabilityModel {}
