# VoyageClient - voyage-3.5 Embedding API Client

## Overview

VoyageClient is a Rust client for the Voyage AI embeddings API, specifically designed for the `voyage-3.5` model. It provides batch embedding support with automatic chunking, retry logic with exponential backoff, and support for both document and query input types.

## Features

- **Batch Embedding**: Process up to 128 texts per API request
- **Auto-Chunking**: Automatically splits large batches (>128 texts) into multiple requests
- **Retry Logic**: Exponential backoff with up to 3 retries for rate-limited requests
- **Configurable Dimensions**: Supports 256, 512, 1024 (default), and 2048 dimensions
- **Input Types**: Separate handling for document indexing and search queries
- **Type Safety**: Strong error types with thiserror
- **Async**: Built on tokio for async/await support

## Voyage AI voyage-3.5 Specifications

- **Model**: `voyage-3.5`
- **Default Dimension**: 1024 (configurable: 256, 512, 2048)
- **Context Length**: 32,000 tokens
- **Max Batch Size**: 128 texts per request
- **Pricing**: $0.06 per 1M tokens
- **Endpoint**: `https://api.voyageai.com/v1/embeddings`

## Installation

Add to `Cargo.toml`:

```toml
[dependencies]
reqwest = { version = "0.11", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
thiserror = "1.0"
```

## Usage

### Basic Usage

```rust
use code_graph_rag::ai::{VoyageClient, EmbeddingInputType};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create client with API key
    let api_key = std::env::var("VOYAGE_API_KEY")?;
    let client = VoyageClient::new(api_key);

    // Embed a single text (document type)
    let text = "This is a sample function that processes user authentication";
    let embedding = client.embed_text(text, EmbeddingInputType::Document).await?;

    println!("Embedding dimension: {}", embedding.len()); // 1024
    Ok(())
}
```

### Batch Embedding

```rust
let texts = vec![
    "Function to authenticate user credentials".to_string(),
    "Class representing a database connection".to_string(),
    "Method to validate email addresses".to_string(),
];

let embeddings = client.embed_batch(&texts, EmbeddingInputType::Document).await?;

// embeddings is Vec<Vec<f32>> with length 3, each inner Vec has length 1024
for (i, embedding) in embeddings.iter().enumerate() {
    println!("Text {}: dimension {}", i + 1, embedding.len());
}
```

### Large Batch with Auto-Chunking

```rust
// Client automatically chunks into batches of 128
let large_batch: Vec<String> = (0..500)
    .map(|i| format!("Sample text number {}", i))
    .collect();

let embeddings = client.embed_batch(&large_batch, EmbeddingInputType::Document).await?;

// Makes 4 API requests internally: 128 + 128 + 128 + 116
assert_eq!(embeddings.len(), 500);
```

### Custom Configuration

```rust
// Builder pattern for configuration
let mut client = VoyageClient::new(api_key);
client
    .with_model("voyage-3")        // Use different model
    .with_dimension(512)            // 512-dim embeddings
    .with_timeout(60000);           // 60-second timeout

let embedding = client
    .embed_text("Test text", EmbeddingInputType::Document)
    .await?;

assert_eq!(embedding.len(), 512);
```

### Query vs Document Embeddings

```rust
// Document embeddings (for indexing)
let doc_embedding = client
    .embed_text("This is a document to be indexed", EmbeddingInputType::Document)
    .await?;

// Query embeddings (for searching)
let query_embedding = client
    .embed_text("find similar documents", EmbeddingInputType::Query)
    .await?;

// Both have same dimension, but optimized differently by the model
```

## API Reference

### `VoyageClient`

#### Constructor

```rust
pub fn new(api_key: String) -> Self
```

Creates a new VoyageClient with default settings:
- Model: `voyage-3.5`
- Dimension: `1024`
- Timeout: `30000ms` (30 seconds)

#### Builder Methods

```rust
pub fn with_model(&mut self, model: &str) -> &mut Self
```

Set the model name (default: "voyage-3.5").

```rust
pub fn with_dimension(&mut self, dim: u32) -> &mut Self
```

Set the embedding dimension (256, 512, 1024, 2048).

```rust
pub fn with_timeout(&mut self, timeout_ms: u64) -> &mut Self
```

Set the HTTP request timeout in milliseconds.

#### Embedding Methods

```rust
pub async fn embed_text(
    &self,
    text: &str,
    input_type: EmbeddingInputType,
) -> Result<Vec<f32>, VoyageError>
```

Embed a single text. Returns a vector of f32 values with length equal to configured dimension.

```rust
pub async fn embed_batch(
    &self,
    texts: &[String],
    input_type: EmbeddingInputType,
) -> Result<Vec<Vec<f32>>, VoyageError>
```

Embed multiple texts in a batch. Automatically chunks if > 128 texts.

### `EmbeddingInputType`

```rust
pub enum EmbeddingInputType {
    Document,  // For indexing/storing
    Query,     // For search queries
}
```

### `VoyageError`

```rust
pub enum VoyageError {
    Http(reqwest::Error),
    Api { status_code: u16, message: String },
    RateLimited { retry_after_ms: u64 },
    InvalidInput(String),
    Serialization(serde_json::Error),
}
```

## Error Handling

```rust
use code_graph_rag::ai::VoyageError;

match client.embed_text("test", EmbeddingInputType::Document).await {
    Ok(embedding) => println!("Success: {} dimensions", embedding.len()),
    Err(VoyageError::RateLimited { retry_after_ms }) => {
        println!("Rate limited, retry after {}ms", retry_after_ms);
    },
    Err(VoyageError::Api { status_code, message }) => {
        println!("API error {}: {}", status_code, message);
    },
    Err(VoyageError::InvalidInput(msg)) => {
        println!("Invalid input: {}", msg);
    },
    Err(e) => println!("Other error: {}", e),
}
```

## Retry Logic

The client automatically retries failed requests with exponential backoff:

1. **First attempt**: Immediate
2. **First retry**: Wait 1 second
3. **Second retry**: Wait 2 seconds
4. **Third retry**: Wait 4 seconds
5. **Failure**: Return `VoyageError::RateLimited`

Only 429 (Rate Limited) responses trigger retries. Other errors fail immediately.

## Performance Considerations

### Batch Size

- Optimal batch size: 100-128 texts per request
- Larger batches reduce API overhead
- Auto-chunking handles any size transparently

### Dimension Selection

- **1024** (default): Best quality, balanced performance
- **512**: Faster, smaller storage, slight quality loss
- **2048**: Highest quality, slower, more storage
- **256**: Fastest, minimal storage, quality trade-off

### Timeout Configuration

- Default: 30 seconds
- Increase for large batches or slow networks
- Decrease for fast-fail behavior

## Example: Integration with Code Analysis

```rust
use code_graph_rag::ai::{VoyageClient, EmbeddingInputType};

async fn embed_code_entities(
    api_key: String,
    functions: Vec<String>,
) -> Result<Vec<(String, Vec<f32>)>, Box<dyn std::error::Error>> {
    let client = VoyageClient::new(api_key);

    // Process in batches of 100 for optimal performance
    let mut results = Vec::new();

    for chunk in functions.chunks(100) {
        let embeddings = client
            .embed_batch(
                &chunk.to_vec(),
                EmbeddingInputType::Document,
            )
            .await?;

        for (func, embedding) in chunk.iter().zip(embeddings.iter()) {
            results.push((func.clone(), embedding.clone()));
        }
    }

    Ok(results)
}
```

## Testing

Run unit tests:

```bash
cargo test --lib ai::voyage_client::tests
```

Run example:

```bash
export VOYAGE_API_KEY=your_api_key_here
cargo run --example voyage_embedding_example
```

## Environment Variables

- `VOYAGE_API_KEY`: Your Voyage AI API key (required)

## Constants

```rust
const MAX_BATCH_SIZE: usize = 128;      // Voyage AI limit
const MAX_RETRIES: u32 = 3;              // Retry attempts
const DEFAULT_DIMENSION: u32 = 1024;     // Default embedding dimension
const DEFAULT_TIMEOUT_MS: u64 = 30000;   // 30-second timeout
```

## Related Documentation

- [Voyage AI API Documentation](https://docs.voyageai.com/)
- [voyage-3.5 Model Card](https://docs.voyageai.com/models/voyage-3.5)
- [Embedding Best Practices](https://docs.voyageai.com/guides/embeddings)

## License

Part of the code-graph-rag project.
