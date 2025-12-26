-- Migration: Rename node_classification to node_classifications and remove has_marker
-- This supports the Two-Step Enrichment with LLM-based classifications (array)

-- Step 1: Add new node_classifications column (JSON array)
ALTER TABLE enrichment_rules ADD COLUMN node_classifications TEXT DEFAULT NULL AFTER node_type;

-- Step 2: Migrate existing node_classification data to node_classifications array
UPDATE enrichment_rules
SET node_classifications = CASE
    WHEN node_classification IS NOT NULL AND node_classification != ''
    THEN JSON_ARRAY(node_classification)
    ELSE NULL
END
WHERE node_classification IS NOT NULL;

-- Step 3: Drop the old columns
ALTER TABLE enrichment_rules DROP COLUMN node_classification;
ALTER TABLE enrichment_rules DROP COLUMN has_marker;

-- Step 4: Update FalkorDB index (run manually via FalkorDB client)
-- For each enrichable node type, create index on node_classifications
-- GRAPH.QUERY project_graph "CREATE INDEX FOR (n:Class) ON (n.node_classifications)"
-- GRAPH.QUERY project_graph "CREATE INDEX FOR (n:Method) ON (n.node_classifications)"
-- GRAPH.QUERY project_graph "CREATE INDEX FOR (n:Function) ON (n.node_classifications)"
