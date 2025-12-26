USE graphcode;

-- Check which columns exist in enrichment_templates
SELECT
    COLUMN_NAME,
    DATA_TYPE,
    IS_NULLABLE,
    COLUMN_DEFAULT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
    AND TABLE_NAME = 'enrichment_templates'
    AND COLUMN_NAME IN (
        'output_fields',
        'edge_rules',
        'priority',
        'match_condition',
        'description',
        'node_classifications'
    )
ORDER BY COLUMN_NAME;