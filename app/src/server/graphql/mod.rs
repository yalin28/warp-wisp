#[cfg(any(test, feature = "cloud_sync"))]
pub mod schema;

use warp_errors::report_error;
#[cfg(any(test, feature = "cloud_sync"))]
pub use warp_graphql::client::GraphQLError;
#[cfg(any(test, feature = "server_transport"))]
pub use warp_graphql::client::{get_request_context, get_user_facing_error_message};
use warp_graphql::workspace::LlmProvider as GqlProvider;

use crate::ai::llms::LLMProvider;

pub(crate) fn llm_provider_from_gql(provider: GqlProvider) -> LLMProvider {
    match provider {
        GqlProvider::Openai => LLMProvider::OpenAI,
        GqlProvider::Anthropic => LLMProvider::Anthropic,
        GqlProvider::Google => LLMProvider::Google,
        GqlProvider::Xai => LLMProvider::Xai,
        GqlProvider::Unknown => LLMProvider::Unknown,
        GqlProvider::Other(value) => {
            report_error!(
                "Invalid LlmProvider; update client GraphQL types",
                extra: { "provider" => %value },
                warp_errors::ReportErrorLogMode::OncePerRun
            );
            LLMProvider::Unknown
        }
    }
}
