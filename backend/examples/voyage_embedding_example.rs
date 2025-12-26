//! Example demonstrating VoyageClient usage for embeddings
//!
//! Run with: cargo run --example voyage_embedding_example
//!
//! Set the VOYAGE_API_KEY environment variable before running:
//! export VOYAGE_API_KEY=your_api_key_here

use code_graph_rag::ai::{VoyageClient, EmbeddingInputType};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get API key from environment
    let api_key = std::env::var("VOYAGE_API_KEY")
        .expect("VOYAGE_API_KEY environment variable not set");

    // Create client with default settings (voyage-3.5, 1024 dimensions)
    let client = VoyageClient::new(api_key);

    println!("=== VoyageClient Example ===\n");

    // Example 1: Single text embedding (document type)
    println!("1. Single text embedding:");
    let text = "This is a sample function that processes user authentication";
    let embedding = client.embed_text(text, EmbeddingInputType::Document).await?;
    println!("   Text: {}", text);
    println!("   Embedding dimension: {}", embedding.len());
    println!("   First 5 values: {:?}", &embedding[..5]);
    println!();

    // Example 2: Batch embedding (document type)
    println!("2. Batch embedding (5 texts):");
    let texts = vec![
        "Function to authenticate user credentials".to_string(),
        "Class representing a database connection".to_string(),
        "Method to validate email addresses".to_string(),
        "Service for sending notifications".to_string(),
        "Utility function for string parsing".to_string(),
    ];
    let embeddings = client.embed_batch(&texts, EmbeddingInputType::Document).await?;
    println!("   Processed {} texts", embeddings.len());
    for (i, text) in texts.iter().enumerate() {
        println!("   Text {}: {}", i + 1, text);
        println!("      Embedding dim: {}, First 3 values: {:?}",
                 embeddings[i].len(), &embeddings[i][..3]);
    }
    println!();

    // Example 3: Query embedding (different input type)
    println!("3. Query embedding:");
    let query = "find authentication functions";
    let query_embedding = client.embed_text(query, EmbeddingInputType::Query).await?;
    println!("   Query: {}", query);
    println!("   Embedding dimension: {}", query_embedding.len());
    println!();

    // Example 4: Custom configuration
    println!("4. Custom configuration (512 dimensions):");
    let mut custom_client = VoyageClient::new(std::env::var("VOYAGE_API_KEY")?);
    custom_client
        .with_dimension(512)
        .with_timeout(60000);

    let custom_embedding = custom_client
        .embed_text("Test text with custom config", EmbeddingInputType::Document)
        .await?;
    println!("   Embedding dimension: {}", custom_embedding.len());
    println!();

    // Example 5: Large batch (auto-chunking demonstration)
    println!("5. Large batch with auto-chunking:");
    let large_batch: Vec<String> = (0..200)
        .map(|i| format!("Sample text number {}", i))
        .collect();

    let large_embeddings = client
        .embed_batch(&large_batch, EmbeddingInputType::Document)
        .await?;

    println!("   Processed {} texts (auto-chunked into batches of 128)", large_embeddings.len());
    println!("   All embeddings have dimension: {}", large_embeddings[0].len());
    println!();

    println!("=== Example Complete ===");
    Ok(())
}
