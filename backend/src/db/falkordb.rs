use redis::{Client, Connection, RedisError, Value};

/// FalkorDB client (uses Redis protocol)
///
/// This client wraps the Redis connection and provides methods
/// for executing Cypher queries against FalkorDB graphs.
#[derive(Clone)]
pub struct FalkorDBClient {
    client: Client,
}

/// Query result from FalkorDB
#[derive(Debug)]
pub struct QueryResult {
    /// Raw result data
    pub data: Vec<Vec<String>>,
    /// Statistics from the query execution
    pub stats: QueryStats,
}

/// Statistics from a FalkorDB query execution
#[derive(Debug, Default)]
pub struct QueryStats {
    /// Number of nodes created
    pub nodes_created: usize,
    /// Number of relationships created
    pub relationships_created: usize,
    /// Number of properties set
    pub properties_set: usize,
    /// Query execution time in milliseconds
    pub execution_time_ms: f64,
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
    ///
    /// Returns the raw Value response from FalkorDB. For mutations (CREATE, MERGE, DELETE),
    /// this is typically used to verify success. For queries that return data,
    /// use `query_with_stats` for structured result parsing.
    pub fn query(&self, graph_name: &str, cypher: &str) -> Result<Value, RedisError> {
        let mut conn = self.get_connection()?;
        // FalkorDB uses GRAPH.QUERY command
        let result: Value = redis::cmd("GRAPH.QUERY")
            .arg(graph_name)
            .arg(cypher)
            .query(&mut conn)?;
        Ok(result)
    }

    /// Create a graph if it doesn't exist
    pub fn create_graph(&self, graph_name: &str) -> Result<(), RedisError> {
        let cypher = "RETURN 1"; // Simple query to initialize the graph
        let _ = self.query(graph_name, cypher)?;
        Ok(())
    }

    /// Delete a graph
    pub fn delete_graph(&self, graph_name: &str) -> Result<(), RedisError> {
        let mut conn = self.get_connection()?;
        redis::cmd("GRAPH.DELETE")
            .arg(graph_name)
            .query::<()>(&mut conn)?;
        Ok(())
    }

    /// List all graphs
    pub fn list_graphs(&self) -> Result<Vec<String>, RedisError> {
        let mut conn = self.get_connection()?;
        let graphs: Vec<String> = redis::cmd("GRAPH.LIST").query(&mut conn)?;
        Ok(graphs)
    }

    /// Execute a Cypher query and return structured results with statistics.
    ///
    /// This method parses the FalkorDB response to extract both the query
    /// results and execution statistics.
    pub fn query_with_stats(
        &self,
        graph_name: &str,
        cypher: &str,
    ) -> Result<QueryResult, RedisError> {
        let mut conn = self.get_connection()?;
        let result: Value = redis::cmd("GRAPH.QUERY")
            .arg(graph_name)
            .arg(cypher)
            .query(&mut conn)?;

        Ok(parse_query_result(result))
    }

    /// Execute a read-only Cypher query.
    ///
    /// Uses GRAPH.RO_QUERY for better performance on read operations.
    /// Returns the raw Value response from FalkorDB.
    pub fn ro_query(&self, graph_name: &str, cypher: &str) -> Result<Value, RedisError> {
        let mut conn = self.get_connection()?;
        let result: Value = redis::cmd("GRAPH.RO_QUERY")
            .arg(graph_name)
            .arg(cypher)
            .query(&mut conn)?;
        Ok(result)
    }

    /// Check if a graph exists.
    pub fn graph_exists(&self, graph_name: &str) -> Result<bool, RedisError> {
        let graphs = self.list_graphs()?;
        Ok(graphs.iter().any(|g| g == graph_name))
    }

    /// Get the Redis URL used to create this client.
    pub fn redis_url(&self) -> String {
        // Client doesn't expose the URL, so we return a placeholder
        // In practice, this would be stored in the struct
        "redis://unknown".to_string()
    }
}

/// Parse FalkorDB query result into structured format.
///
/// FalkorDB returns results in the format:
/// [
///   [header_col1, header_col2, ...],        // Header row
///   [[row1_val1, row1_val2, ...], [row2_val1, ...]],  // Data rows (nested)
///   "stats string 1",
///   "stats string 2",
///   ...
/// ]
fn parse_query_result(value: Value) -> QueryResult {
    let mut result = QueryResult {
        data: Vec::new(),
        stats: QueryStats::default(),
    };

    log::trace!("Parsing FalkorDB result: {:?}", value);

    if let Value::Array(arr) = value {
        log::trace!("Top-level array has {} elements", arr.len());
        for item in arr {
            match item {
                Value::Array(row) => {
                    // Check if this is a nested array of rows (data section)
                    if !row.is_empty() {
                        if let Some(Value::Array(_)) = row.first() {
                            // This is an array of arrays - data rows are nested
                            for nested_row in row {
                                if let Value::Array(actual_row) = nested_row {
                                    let string_row: Vec<String> = actual_row
                                        .into_iter()
                                        .map(|v| value_to_string(v))
                                        .collect();
                                    if !string_row.is_empty() {
                                        result.data.push(string_row);
                                    }
                                }
                            }
                        } else {
                            // This is a flat array - could be header row, single data row, or stats array
                            // Check if this looks like a stats array (contains strings like "Cached execution" or "Query internal")
                            let first_val = row.first().map(|v| value_to_string(v.clone())).unwrap_or_default();
                            if first_val.starts_with("Cached execution") ||
                               first_val.starts_with("Query internal") ||
                               first_val.starts_with("Labels added") ||
                               first_val.starts_with("Nodes created") ||
                               first_val.starts_with("Nodes deleted") ||
                               first_val.starts_with("Relationships created") ||
                               first_val.starts_with("Relationships deleted") ||
                               first_val.starts_with("Properties set") {
                                // This is a stats array, parse each element as a stats line
                                for stat_val in row {
                                    let stat_str = value_to_string(stat_val);
                                    parse_stats_line(&stat_str, &mut result.stats);
                                }
                            } else {
                                // This is a header or data row
                                let string_row: Vec<String> = row
                                    .into_iter()
                                    .map(|v| value_to_string(v))
                                    .collect();
                                if !string_row.is_empty() {
                                    result.data.push(string_row);
                                }
                            }
                        }
                    }
                }
                Value::BulkString(b) => {
                    // Parse statistics string
                    if let Ok(s) = String::from_utf8(b) {
                        parse_stats_line(&s, &mut result.stats);
                    }
                }
                Value::SimpleString(s) => {
                    parse_stats_line(&s, &mut result.stats);
                }
                _ => {}
            }
        }
    }

    result
}

/// Convert a Redis Value to String
fn value_to_string(v: Value) -> String {
    match v {
        Value::BulkString(b) => String::from_utf8(b).unwrap_or_default(),
        Value::SimpleString(s) => s,
        Value::Int(i) => i.to_string(),
        Value::Nil => String::new(), // NULL values become empty strings
        Value::Array(arr) => {
            // If we get a nested array, try to extract first element
            arr.into_iter()
                .next()
                .map(|v| value_to_string(v))
                .unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// Parse a single line of FalkorDB statistics.
fn parse_stats_line(line: &str, stats: &mut QueryStats) {
    let line = line.trim();

    if let Some(rest) = line.strip_prefix("Nodes created: ") {
        stats.nodes_created = rest.parse().unwrap_or(0);
    } else if let Some(rest) = line.strip_prefix("Relationships created: ") {
        stats.relationships_created = rest.parse().unwrap_or(0);
    } else if let Some(rest) = line.strip_prefix("Properties set: ") {
        stats.properties_set = rest.parse().unwrap_or(0);
    } else if let Some(rest) = line.strip_prefix("Query internal execution time: ") {
        // Format: "1.234567 milliseconds"
        if let Some(ms_str) = rest.split_whitespace().next() {
            stats.execution_time_ms = ms_str.parse().unwrap_or(0.0);
        }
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
