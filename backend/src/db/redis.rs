use redis::{Client, Connection, RedisError};

/// Create a Redis client
pub fn create_client(redis_url: &str) -> Result<Client, RedisError> {
    Client::open(redis_url)
}

/// Get a Redis connection from the client
pub fn get_connection(client: &Client) -> Result<Connection, RedisError> {
    client.get_connection()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Run only when Redis is available
    fn test_create_client() {
        let redis_url = "redis://127.0.0.1:6379";
        let result = create_client(redis_url);
        assert!(result.is_ok());
    }
}
