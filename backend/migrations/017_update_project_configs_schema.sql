-- Update project_configs table to match frontend schema
-- Add business_domains (if using domains differently) and critical_components columns

-- Add critical_components column (MySQL 8.0 doesn't support IF NOT EXISTS for columns)
-- Use a procedure to safely add the column
DROP PROCEDURE IF EXISTS add_critical_components_column;
DELIMITER //
CREATE PROCEDURE add_critical_components_column()
BEGIN
    DECLARE CONTINUE HANDLER FOR 1060 BEGIN END; -- Handle duplicate column error
    ALTER TABLE project_configs ADD COLUMN critical_components JSON DEFAULT NULL;
END //
DELIMITER ;
CALL add_critical_components_column();
DROP PROCEDURE IF EXISTS add_critical_components_column;

-- Note: 'domains' column will be mapped to 'business_domains' in API layer
-- This avoids data migration while keeping backward compatibility
