-- Connect to the database and remove migration 7
DELETE FROM graphcode._sqlx_migrations WHERE version = 7;