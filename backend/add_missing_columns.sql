USE graphcode;

-- Chỉ thêm những cột chưa tồn tại

-- Thêm output_fields nếu chưa tồn tại
SET @col_exists = 0;
SELECT COUNT(*) INTO @col_exists
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'output_fields';

SET @sqlstmt = IF(@col_exists = 0,
    'ALTER TABLE enrichment_templates ADD COLUMN output_fields JSON DEFAULT NULL COMMENT ''Additional output fields for LLM extraction (JSON array)''',
    'SELECT ''Column output_fields already exists''');

PREPARE stmt FROM @sqlstmt;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Thêm edge_rules nếu chưa tồn tại
SET @col_exists = 0;
SELECT COUNT(*) INTO @col_exists
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'edge_rules';

SET @sqlstmt = IF(@col_exists = 0,
    'ALTER TABLE enrichment_templates ADD COLUMN edge_rules JSON DEFAULT NULL COMMENT ''Edge creation rules (JSON array)''',
    'SELECT ''Column edge_rules already exists''');

PREPARE stmt FROM @sqlstmt;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Thêm priority nếu chưa tồn tại
SET @col_exists = 0;
SELECT COUNT(*) INTO @col_exists
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'priority';

SET @sqlstmt = IF(@col_exists = 0,
    'ALTER TABLE enrichment_templates ADD COLUMN priority INT NOT NULL DEFAULT 50 COMMENT ''Lower number = higher priority''',
    'SELECT ''Column priority already exists''');

PREPARE stmt FROM @sqlstmt;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Thêm match_condition nếu chưa tồn tại
SET @col_exists = 0;
SELECT COUNT(*) INTO @col_exists
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'match_condition';

SET @sqlstmt = IF(@col_exists = 0,
    'ALTER TABLE enrichment_templates ADD COLUMN match_condition JSON DEFAULT NULL COMMENT ''Conditions for matching entities''',
    'SELECT ''Column match_condition already exists''');

PREPARE stmt FROM @sqlstmt;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

-- Thêm description nếu chưa tồn tại
SET @col_exists = 0;
SELECT COUNT(*) INTO @col_exists
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = 'graphcode'
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'description';

SET @sqlstmt = IF(@col_exists = 0,
    'ALTER TABLE enrichment_templates ADD COLUMN description TEXT DEFAULT NULL COMMENT ''Human-readable description of what this template extracts''',
    'SELECT ''Column description already exists''');

PREPARE stmt FROM @sqlstmt;
EXECUTE stmt;
DEALLOCATE PREPARE stmt;

SELECT 'All required columns have been checked and added if missing' AS status;