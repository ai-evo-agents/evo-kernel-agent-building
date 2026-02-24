use evo_agent_sdk::{AgentRunner, kernel_handlers::BuildingHandler};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    AgentRunner::run(BuildingHandler).await
}
