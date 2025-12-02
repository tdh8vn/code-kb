use redis::{Client, Commands, Connection, RedisError};

/// FalkorDB client (uses Redis protocol)
pub struct FalkorDBClient {
    client: Client,
}

impl FalkorDBClient {
    /// Create a new FalkorDB client
    pub fn new(redis_url: &str) -> Result<Self, RedisError> {
        let client = Client::open(redis_url)?;
        Ok(FalkorDBClient { client })
    }

    /// Get a connection to FalkorDB
    pub fn get_connection(&self) -> Result<Connection, RedisError> {
        self.client.get_connection()
    }

    /// Execute a Cypher query
    pub fn query(&self, graph_name: &str, cypher: &str) -> Result<Vec<String>, RedisError> {
        let mut conn = self.get_connection()?;
        // FalkorDB uses GRAPH.QUERY command
        let result: Vec<String> = redis::cmd("GRAPH.QUERY")
            .arg(graph_name)
            .arg(cypher)
            .query(&mut conn)?;
        Ok(result)
    }

    /// Create a graph if it doesn't exist
    pub fn create_graph(&self, graph_name: &str) -> Result<(), RedisError> {
        let cypher = "RETURN 1"; // Simple query to initialize the graph
        self.query(graph_name, cypher)?;
        Ok(())
    }

    /// Delete a graph
    pub fn delete_graph(&self, graph_name: &str) -> Result<(), RedisError> {
        let mut conn = self.get_connection()?;
        redis::cmd("GRAPH.DELETE")
            .arg(graph_name)
            .query(&mut conn)?;
        Ok(())
    }

    /// List all graphs
    pub fn list_graphs(&self) -> Result<Vec<String>, RedisError> {
        let mut conn = self.get_connection()?;
        let graphs: Vec<String> = redis::cmd("GRAPH.LIST").query(&mut conn)?;
        Ok(graphs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Run only when FalkorDB is available
    fn test_create_client() {
        let redis_url = "redis://127.0.0.1:6379";
        let result = FalkorDBClient::new(redis_url);
        assert!(result.is_ok());
    }

    #[test]
    #[ignore]
    fn test_create_and_delete_graph() {
        let redis_url = "redis://127.0.0.1:6379";
        let client = FalkorDBClient::new(redis_url).unwrap();

        let graph_name = "test_graph";

        // Create graph
        let create_result = client.create_graph(graph_name);
        assert!(create_result.is_ok());

        // Delete graph
        let delete_result = client.delete_graph(graph_name);
        assert!(delete_result.is_ok());
    }
}
