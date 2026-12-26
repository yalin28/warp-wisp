#[cfg(any(test, feature = "ai_providers"))]
use warp_errors::report_error;
#[cfg(any(test, feature = "ai_providers"))]
use warpui::ModelContext;
use warpui::{Entity, SingletonEntity};

#[cfg(any(test, feature = "ai_providers"))]
use crate::auth::AuthStateProvider;
#[cfg(any(test, feature = "ai_providers"))]
use crate::auth::auth_manager::{AuthManager, AuthManagerEvent};
#[cfg(any(test, feature = "ai_providers"))]
use crate::network::{NetworkStatus, NetworkStatusEvent, NetworkStatusKind};
#[cfg(any(test, feature = "ai_providers"))]
use crate::server::server_api::ServerApiProvider;
use crate::server::server_api::ai::ConnectedSelfHostedWorker;
#[cfg(any(test, feature = "ai_providers"))]
use crate::workspaces::user_workspaces::{UserWorkspaces, UserWorkspacesEvent};
pub const WARP_WORKER_HOST: &str = "warp";

pub enum ConnectedSelfHostedWorkersEvent {
    #[cfg_attr(not(any(test, feature = "ai_providers")), expect(dead_code))]
    Changed,
}

#[derive(Default)]
pub struct ConnectedSelfHostedWorkersModel {
    workers: Vec<ConnectedSelfHostedWorker>,
}

impl ConnectedSelfHostedWorkersModel {
    #[cfg(any(test, feature = "ai_providers"))]
    pub fn new(ctx: &mut ModelContext<Self>) -> Self {
        ctx.subscribe_to_model(&NetworkStatus::handle(ctx), |me, _, event, ctx| {
            if let NetworkStatusEvent::NetworkStatusChanged {
                new_status: NetworkStatusKind::Online,
            } = event
            {
                me.refresh(ctx);
            }
        });

        ctx.subscribe_to_model(&AuthManager::handle(ctx), |me, _, event, ctx| match event {
            AuthManagerEvent::AuthComplete => {
                me.refresh(ctx);
            }
            #[cfg(any(test, feature = "server_transport"))]
            AuthManagerEvent::AuthFailed(_) => {
                me.clear_workers(ctx);
            }
            AuthManagerEvent::NeedsReauth => {
                me.clear_workers(ctx);
            }
        });

        ctx.subscribe_to_model(&UserWorkspaces::handle(ctx), |me, _, event, ctx| {
            if let UserWorkspacesEvent::TeamsChanged = event {
                me.refresh(ctx);
            }
        });

        let mut me = Self::default();
        me.refresh(ctx);
        me
    }

    pub fn worker_hosts_excluding(&self, excluded: Option<&str>) -> Vec<String> {
        let mut hosts: Vec<String> = self
            .workers
            .iter()
            .map(|worker| worker.worker_host.clone())
            .filter(|host| !host.trim().is_empty())
            .filter(|host| !host.eq_ignore_ascii_case(WARP_WORKER_HOST))
            .filter(|host| match excluded {
                Some(excluded) => !host.eq_ignore_ascii_case(excluded),
                None => true,
            })
            .collect();
        hosts.sort();
        hosts.dedup();
        hosts
    }

    #[cfg(any(test, feature = "ai_providers"))]
    pub fn refresh(&mut self, ctx: &mut ModelContext<Self>) {
        if !AuthStateProvider::as_ref(ctx).get().is_logged_in() {
            self.clear_workers(ctx);
            return;
        }

        let ai_client = ServerApiProvider::as_ref(ctx).get_ai_client();
        ctx.spawn(
            async move { ai_client.list_connected_self_hosted_workers().await },
            |me, result, ctx| match result {
                Ok(response) => {
                    let mut workers = response.workers;
                    workers.sort_by(|left, right| left.worker_host.cmp(&right.worker_host));
                    if workers != me.workers {
                        me.workers = workers;
                        ctx.emit(ConnectedSelfHostedWorkersEvent::Changed);
                    }
                }
                Err(e) => {
                    report_error!(e.context("Failed to fetch connected self-hosted workers"));
                }
            },
        );
    }

    #[cfg(any(test, feature = "ai_providers"))]
    fn clear_workers(&mut self, ctx: &mut ModelContext<Self>) {
        if self.clear_worker_cache() {
            ctx.emit(ConnectedSelfHostedWorkersEvent::Changed);
        }
    }

    #[cfg(any(test, feature = "ai_providers"))]
    fn clear_worker_cache(&mut self) -> bool {
        if self.workers.is_empty() {
            return false;
        }
        self.workers.clear();
        true
    }
}

#[cfg(test)]
impl ConnectedSelfHostedWorkersModel {
    /// Test hook: set the connected workers and emit `Changed`.
    pub fn set_workers_for_test(&mut self, worker_hosts: &[&str], ctx: &mut ModelContext<Self>) {
        self.workers = worker_hosts
            .iter()
            .map(|host| ConnectedSelfHostedWorker {
                worker_host: (*host).to_string(),
                connection_count: 1,
                connected_at: String::new(),
                last_seen_at: String::new(),
            })
            .collect();
        ctx.emit(ConnectedSelfHostedWorkersEvent::Changed);
    }
}

impl Entity for ConnectedSelfHostedWorkersModel {
    type Event = ConnectedSelfHostedWorkersEvent;
}

impl SingletonEntity for ConnectedSelfHostedWorkersModel {}

#[cfg(test)]
#[path = "connected_self_hosted_workers_tests.rs"]
mod tests;
