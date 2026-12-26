#[cfg(feature = "manager")]
pub mod client;
#[cfg(feature = "manager")]
mod envelope;
#[cfg(feature = "manager")]
mod gcp;
#[cfg(feature = "manager")]
mod manager;
mod secret_value;

#[cfg(feature = "manager")]
pub use client::TaskIdentityToken;
#[cfg(feature = "manager")]
pub use envelope::{UploadKey, init as init_envelope};
#[cfg(feature = "manager")]
pub use gcp::{
    GcpCredentials, GcpFederationConfig, GcpWorkloadIdentityFederationError,
    GcpWorkloadIdentityFederationToken, PrepareGcpCredentialsError,
};
#[cfg(feature = "manager")]
pub use manager::ManagedSecretManager;
pub use secret_value::ManagedSecretValue;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SecretOwner {
    CurrentUser,
    Team { team_uid: String },
}

pub trait ActorProvider: Send + Sync + 'static {
    fn actor_uid(&self) -> Option<String>;
}
