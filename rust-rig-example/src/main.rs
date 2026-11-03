use rig::AgentBuilder;
use rig::providers::ollama;
use rig::providers::ollama::Ollama;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let ollama_client = Ollama::new().completion(ollama::GEMMA4.to_owned()+":31b-cloud");

    let agent = AgentBuilder::new(ollama_client)
        .preamble("você é um especialista em Rust")
        .build();

    println!(
        "{}",
        agent
            .prompt("Explique as principais vantagens em usar Rust com IA.")
            .await?
            .output()
    );

    Ok(())
}
