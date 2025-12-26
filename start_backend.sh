#!/bin/bash
cd backend
export DATABASE_URL="mysql://graphcode_user:graphcode_pass@localhost:3306/graphcode"
export REDIS_URL="redis://localhost:6379"
export FALKORDB_URL="redis://localhost:6380"
export JWT_SECRET="your_super_secret_jwt_key_change_in_production"
export JWT_EXPIRATION_HOURS=24
export SERVER_HOST=0.0.0.0
export SERVER_PORT=8080
export RUST_LOG=info

cargo run --release