# V2 Schema Migration - Test Plan

## Overview

This document outlines the test plan for verifying the V2 Schema migration of the AST parsing engine. The migration changes:
- `node_type` labels (`:Class`, `:Method`, `:Function`) → `:DefinitionNode` with `definition_type` property
- `qualified_name` → `fqn` as primary key
- `:File` → `:FileNode`
- `:Package`/`:Folder` → `:DirectoryNode`

---

## Automated Test Execution Workflow

### Workflow Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                    AUTOMATED TEST LOOP                          │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐      │
│  │ Phase 1:     │───▶│ Phase 2:     │───▶│ Phase 3:     │      │
│  │ Environment  │    │ Build &      │    │ Execute      │      │
│  │ Check        │    │ Start Backend│    │ Tests        │      │
│  └──────────────┘    └──────────────┘    └──────────────┘      │
│         │                   │                   │               │
│         ▼                   ▼                   ▼               │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐      │
│  │ Fix Docker/  │    │ Fix Build    │    │ Analyze      │      │
│  │ DB Issues    │    │ Errors       │    │ Test Results │      │
│  └──────────────┘    └──────────────┘    └──────────────┘      │
│                                                 │               │
│                                                 ▼               │
│                                          ┌──────────────┐      │
│                                          │ All Pass?    │      │
│                                          └──────────────┘      │
│                                            │         │          │
│                                         YES│         │NO        │
│                                            ▼         ▼          │
│                                     ┌────────┐  ┌──────────┐   │
│                                     │ DONE   │  │ Fix Code │   │
│                                     │ ✅     │  │ & Retry  │   │
│                                     └────────┘  └──────────┘   │
│                                                      │          │
│                                                      └──────────┼──▶ Loop
└─────────────────────────────────────────────────────────────────┘
```

### Phase 1: Environment Check & Setup

#### Step 1.1: Check Docker Services
```bash
# Check if containers are running
docker ps | grep -E "mysql|falkordb|redis"

# If not running, start them
docker-compose up -d

# Wait for healthy status
docker-compose ps
```

**Error Handling:**
- If Docker daemon not running → Start Docker Desktop
- If containers fail to start → Check docker-compose.yml, fix port conflicts
- If database not healthy → Check logs: `docker logs graphcode_mysql`

#### Step 1.2: Verify Database Connectivity
```bash
# Test MySQL
docker exec graphcode_mysql mysql -u graphcode_user -p'graphcode_pass' -e "SELECT 1" 2>/dev/null

# Test FalkorDB (port 6380)
docker exec graphcode_falkordb redis-cli -p 6379 PING
```

**Error Handling:**
- Connection refused → Restart container
- Auth failed → Check credentials in docker-compose.yml

### Phase 2: Build & Start Backend

#### Step 2.1: Build Backend
```bash
cd backend
cargo check 2>&1
```

**Error Handling:**
- Compilation errors → Analyze error, fix source code, rebuild
- Missing dependencies → Run `cargo update`

#### Step 2.2: Start Backend (if not running)
```bash
# Check if backend is running
curl -s http://localhost:8080/health

# If not running, start it
cd backend && cargo run --release &

# Wait for startup (max 60 seconds)
for i in {1..12}; do
  curl -s http://localhost:8080/health && break
  sleep 5
done
```

**Error Handling:**
- Port already in use → Kill existing process: `pkill -f "cargo run"`
- Startup crash → Check logs, fix configuration

### Phase 3: Execute Tests

#### Step 3.1: Login & Get Token
```bash
TOKEN=$(curl -s -X POST "http://localhost:8080/api/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"email": "admin@example.com", "password": "123456aA@"}' | jq -r '.access_token')
```

#### Step 3.2: Create Test Project
```bash
PROJECT_RESPONSE=$(curl -s -X POST "http://localhost:8080/api/projects" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name": "JtProject-V2-Test-'$(date +%s)'", "description": "V2 Schema Test"}')
PROJECT_ID=$(echo $PROJECT_RESPONSE | jq -r '.project.id')
```

#### Step 3.3: Upload & Index
```bash
# Upload
curl -s -X POST "http://localhost:8080/api/projects/$PROJECT_ID/upload" \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@./sample-source.zip"

# Start indexing
curl -s -X POST "http://localhost:8080/api/projects/$PROJECT_ID/indexing/start" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"options": {"parse_only": true}}'

# Wait for completion
while true; do
  STATUS=$(curl -s "http://localhost:8080/api/projects/$PROJECT_ID/indexing/status" \
    -H "Authorization: Bearer $TOKEN" | jq -r '.status')
  if [ "$STATUS" == "completed" ] || [ "$STATUS" == "failed" ]; then
    break
  fi
  sleep 3
done
```

#### Step 3.4: Verify Graph Data
```bash
GRAPH_NAME="graph_$PROJECT_ID"

# Run verification queries in FalkorDB
docker exec graphcode_falkordb redis-cli -p 6379 GRAPH.QUERY $GRAPH_NAME \
  "MATCH (n:DefinitionNode) RETURN n.definition_type, count(n) ORDER BY count(n) DESC"
```

### Phase 4: Error Analysis & Auto-Fix

#### Error Categories & Fix Strategies

| Error Type | Detection | Auto-Fix Strategy |
|------------|-----------|-------------------|
| **Build Error** | `cargo check` fails | Analyze error message, edit source file |
| **API Error** | HTTP 4xx/5xx response | Check logs, fix endpoint/service code |
| **No Nodes Created** | `count(n:DefinitionNode) = 0` | Check ingestor.rs, parser logic |
| **V1 Nodes Exist** | `count(n:Class) > 0` | Update queries to use V2 schema |
| **Missing fqn** | `n.fqn IS NULL` count > 0 | Fix fqn mapping in ingestor.rs |
| **Missing Relationships** | Low relationship count | Check relationship builder logic |

#### Auto-Fix Workflow

```
1. Detect Error Type
   └─▶ Parse error message or query result

2. Locate Source File
   └─▶ Use grep/search to find relevant code

3. Analyze Root Cause
   └─▶ Read code, understand the issue

4. Apply Fix
   └─▶ Edit file with correction

5. Rebuild & Retest
   └─▶ cargo check && restart backend && re-run tests

6. Verify Fix
   └─▶ Check if error is resolved

7. If not resolved → Loop back to step 3
```

---

## Test Environment

| Component | Connection |
|-----------|------------|
| MySQL | `localhost:3306`, user: `graphcode_user`, password: `graphcode_pass` |
| FalkorDB | `localhost:6380` |
| Backend API | `http://localhost:8080` |

## Sample Source Analysis

### Source: JtProject (Java Spring Boot E-commerce)

**Location:** `./sample-source/JtProject`
**ZIP File:** `./sample-source.zip`
**Total Files:** 25 Java files

### Expected Classes (22 classes)

| Category | Classes | Count |
|----------|---------|-------|
| **Models** | User, Product, Category, Cart, CartProduct, CartProductId | 6 |
| **Controllers** | AdminController, UserController, ErrorController | 3 |
| **Services** | userService, categoryService, productService, cartService | 4 |
| **DAOs** | userDao, categoryDao, productDao, cartDao, cartProductDao | 5 |
| **Configuration** | SecurityConfiguration (+ 2 inner classes), HibernateConfiguration | 2 |
| **Repository** | CartProductRepository | 1 |
| **Application** | JtSpringProjectApplication | 1 |
| **Test Classes** | JtSpringProjectApplicationTests, CartProductIdTest, CartProductTest | 3 |

### Expected Methods (Sample - Key Methods)

#### AdminController (21 methods)
- `AdminController(userService, categoryService, productService)` - Constructor
- `index(Model)` - GET /admin/index
- `adminlogin(String)` - GET /admin/login
- `adminHome(Model)` - GET /admin/Dashboard
- `getcategory()` - GET /admin/categories
- `addCategory(String)` - POST /admin/categories
- `removeCategoryDb(int)` - GET /admin/categories/delete
- `updateCategory(int, String)` - GET /admin/categories/update
- `getproduct()` - GET /admin/products
- `addProduct()` - GET /admin/products/add
- `addProduct(...)` - POST /admin/products/add
- `updateproduct(int)` - GET /admin/products/update/{id}
- `updateProduct(...)` - POST /admin/products/update/{id}
- `removeProduct(int)` - GET /admin/products/delete
- `postproduct()` - POST /admin/products
- `getCustomerDetail()` - GET /admin/customers
- `profileDisplay(Model)` - GET /admin/profileDisplay
- `updateUserProfile(...)` - POST /admin/updateuser

#### UserController (10 methods)
- `UserController(userService, productService)` - Constructor
- `registerUser()` - GET /register
- `buy()` - GET /buy
- `userlogin(String)` - GET /login
- `indexPage()` - GET /
- `getproduct()` - GET /user/products
- `newUseRegister(User)` - POST /newuserregister
- `profileDisplay(Model, HttpServletRequest)` - GET /profileDisplay
- `Test(Model)` - GET /test
- `Test2()` - GET /test2

#### userService (5 methods)
- `getUsers()` - returns List<User>
- `addUser(User)` - returns User
- `checkLogin(String, String)` - returns User
- `checkUserExists(String)` - returns boolean
- `getUserByUsername(String)` - returns User

#### userDao (5 methods)
- `setSessionFactory(SessionFactory)`
- `getAllUser()` - returns List<User>
- `saveUser(User)` - returns User
- `getUser(String, String)` - returns User
- `userExists(String)` - returns boolean
- `getUserByUsername(String)` - returns User

### Expected Relationships

#### CALLS Relationships (Sample)
| Caller | Callee |
|--------|--------|
| AdminController.index | SecurityContextHolder.getContext |
| AdminController.getcategory | categoryService.getCategories |
| AdminController.addCategory | categoryService.addCategory |
| AdminController.removeCategoryDb | categoryService.deleteCategory |
| AdminController.getproduct | productService.getProducts |
| AdminController.getCustomerDetail | userService.getUsers |
| UserController.indexPage | productService.getProducts |
| UserController.newUseRegister | userService.checkUserExists |
| UserController.newUseRegister | userService.addUser |
| userService.getUsers | userDao.getAllUser |
| userService.addUser | userDao.saveUser |
| userService.checkLogin | userDao.getUser |

#### IMPORTS Relationships
| Source File | Imports |
|-------------|---------|
| AdminController | User, Product, Category, userService, categoryService, productService |
| UserController | User, Product, Cart, userService, productService, cartService |
| userService | User, userDao |
| categoryService | Category, categoryDao |

#### DEFINES/DEFINES_METHOD Relationships
- Each class DEFINES its methods
- FileNode DEFINES classes in that file

---

## Test Execution Plan

### Phase 1: Environment Verification

#### 1.1 Check Services Running
```bash
# Check MySQL
docker exec -it graphcode_mysql mysql -u graphcode_user -p'graphcode_pass' -e "SELECT 1"

# Check FalkorDB
docker exec -it code-kb-falkordb-1 redis-cli -p 6380 PING
```

#### 1.2 Check Backend API
```bash
curl http://localhost:8080/health
```

### Phase 2: Authentication & Project Setup

#### 2.1 Login
```bash
# Login with admin credentials
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "admin@example.com", "password": "123456aA@"}'
```

Expected Response:
```json
{
  "access_token": "<JWT_TOKEN>",
  "refresh_token": "<REFRESH_TOKEN>",
  "user": {
    "id": "<USER_ID>",
    "email": "admin@example.com"
  }
}
```

#### 2.2 Create New Project
```bash
curl -X POST http://localhost:8080/api/projects \
  -H "Authorization: Bearer <TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"name": "JtProject-Test", "description": "V2 Schema Test Project"}'
```

### Phase 3: Source Upload & Indexing

#### 3.1 Upload Source ZIP
```bash
curl -X POST http://localhost:8080/api/projects/<PROJECT_ID>/upload \
  -H "Authorization: Bearer <TOKEN>" \
  -F "file=@./sample-source.zip"
```

#### 3.2 Trigger Indexing
```bash
curl -X POST http://localhost:8080/api/projects/<PROJECT_ID>/indexing/start \
  -H "Authorization: Bearer <TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"options": {"parse_only": true}}'
```

#### 3.3 Wait for Indexing Complete
```bash
# Poll indexing status
curl http://localhost:8080/api/projects/<PROJECT_ID>/indexing/status \
  -H "Authorization: Bearer <TOKEN>"
```

### Phase 4: V2 Schema Verification

#### 4.1 Verify DefinitionNode Creation

**Query: Count all DefinitionNodes**
```cypher
MATCH (n:DefinitionNode) RETURN n.definition_type, count(n) as count ORDER BY count DESC
```

Expected Results:
| definition_type | count (approx) |
|----------------|-------|
| Method | ~80+ |
| Class | ~22 |
| Constructor | ~10+ |

**Query: Verify Class nodes**
```cypher
MATCH (n:DefinitionNode {definition_type: 'Class'})
RETURN n.fqn, n.name, n.file_path
ORDER BY n.fqn
```

Expected Classes:
- `com.jtspringproject.JtSpringProject.controller.AdminController`
- `com.jtspringproject.JtSpringProject.controller.UserController`
- `com.jtspringproject.JtSpringProject.controller.ErrorController`
- `com.jtspringproject.JtSpringProject.models.User`
- `com.jtspringproject.JtSpringProject.models.Product`
- `com.jtspringproject.JtSpringProject.models.Category`
- `com.jtspringproject.JtSpringProject.models.Cart`
- `com.jtspringproject.JtSpringProject.models.CartProduct`
- `com.jtspringproject.JtSpringProject.models.CartProductId`
- `com.jtspringproject.JtSpringProject.services.userService`
- `com.jtspringproject.JtSpringProject.services.categoryService`
- `com.jtspringproject.JtSpringProject.services.productService`
- `com.jtspringproject.JtSpringProject.services.cartService`
- `com.jtspringproject.JtSpringProject.dao.userDao`
- `com.jtspringproject.JtSpringProject.dao.categoryDao`
- `com.jtspringproject.JtSpringProject.dao.productDao`
- `com.jtspringproject.JtSpringProject.dao.cartDao`
- `com.jtspringproject.JtSpringProject.dao.cartProductDao`
- `com.jtspringproject.JtSpringProject.configuration.SecurityConfiguration`
- `com.jtspringproject.JtSpringProject.HibernateConfiguration`
- `com.jtspringproject.JtSpringProject.JtSpringProjectApplication`
- `com.jtspringproject.JtSpringProject.repository.CartProductRepository`

#### 4.2 Verify FileNode Creation

**Query: Count FileNodes**
```cypher
MATCH (f:FileNode) RETURN count(f)
```

Expected: 25 FileNodes

**Query: List all FileNodes**
```cypher
MATCH (f:FileNode)
RETURN f.path, f.name, f.language
ORDER BY f.path
```

#### 4.3 Verify Method Definitions

**Query: Methods in AdminController**
```cypher
MATCH (c:DefinitionNode {definition_type: 'Class', name: 'AdminController'})
      -[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})
RETURN m.name, m.fqn
ORDER BY m.name
```

Expected methods: `index`, `adminlogin`, `adminHome`, `getcategory`, `addCategory`, etc.

**Query: Methods in userService**
```cypher
MATCH (c:DefinitionNode {definition_type: 'Class', name: 'userService'})
      -[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})
RETURN m.name, m.fqn
ORDER BY m.name
```

Expected: `getUsers`, `addUser`, `checkLogin`, `checkUserExists`, `getUserByUsername`

#### 4.4 Verify CALLS Relationships

**Query: Calls from AdminController**
```cypher
MATCH (caller:DefinitionNode)-[:CALLS]->(callee:DefinitionNode)
WHERE caller.fqn CONTAINS 'AdminController'
RETURN caller.name as caller_method, callee.name as callee_method, callee.fqn
LIMIT 50
```

**Query: Calls to userService**
```cypher
MATCH (caller:DefinitionNode)-[:CALLS]->(callee:DefinitionNode)
WHERE callee.fqn CONTAINS 'userService'
RETURN caller.fqn as caller, callee.name as callee_method
```

#### 4.5 Verify No V1 Nodes Exist

**Query: Check for old V1 nodes**
```cypher
MATCH (n:Class) RETURN count(n) as old_class_count
```
Expected: 0

```cypher
MATCH (n:Method) RETURN count(n) as old_method_count
```
Expected: 0

```cypher
MATCH (n:Function) RETURN count(n) as old_function_count
```
Expected: 0

```cypher
MATCH (n:File) RETURN count(n) as old_file_count
```
Expected: 0

#### 4.6 Verify fqn Property

**Query: Check all DefinitionNodes have fqn**
```cypher
MATCH (n:DefinitionNode)
WHERE n.fqn IS NULL
RETURN count(n) as nodes_without_fqn
```
Expected: 0

**Query: Check fqn format**
```cypher
MATCH (n:DefinitionNode {definition_type: 'Class'})
RETURN n.fqn, n.name
LIMIT 10
```
Expected: fqn should be like `com.jtspringproject.JtSpringProject.models.User`

---

## Verification Checklist

### Node Verification

| Check | Query | Expected | Actual | Pass? |
|-------|-------|----------|--------|-------|
| DefinitionNode count | `MATCH (n:DefinitionNode) RETURN count(n)` | 100+ | | |
| Class nodes | `MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN count(n)` | 22+ | | |
| Method nodes | `MATCH (n:DefinitionNode {definition_type: 'Method'}) RETURN count(n)` | 80+ | | |
| FileNode count | `MATCH (f:FileNode) RETURN count(f)` | 25 | | |
| DirectoryNode count | `MATCH (d:DirectoryNode) RETURN count(d)` | 10+ | | |
| No V1 Class nodes | `MATCH (n:Class) RETURN count(n)` | 0 | | |
| No V1 Method nodes | `MATCH (n:Method) RETURN count(n)` | 0 | | |
| No V1 File nodes | `MATCH (n:File) RETURN count(n)` | 0 | | |
| All have fqn | `MATCH (n:DefinitionNode) WHERE n.fqn IS NULL RETURN count(n)` | 0 | | |

### Relationship Verification

| Check | Query | Expected | Actual | Pass? |
|-------|-------|----------|--------|-------|
| DEFINES_METHOD exists | `MATCH ()-[r:DEFINES_METHOD]->() RETURN count(r)` | 80+ | | |
| CALLS exists | `MATCH ()-[r:CALLS]->() RETURN count(r)` | 50+ | | |
| FILE_DEFINES exists | `MATCH ()-[r:FILE_DEFINES]->() RETURN count(r)` | 20+ | | |
| IMPORTS exists | `MATCH ()-[r:IMPORTS]->() RETURN count(r)` | 50+ | | |

### Specific Class Verification

| Class FQN | Exists? | Methods Count |
|-----------|---------|---------------|
| `...controller.AdminController` | | ~20 |
| `...controller.UserController` | | ~10 |
| `...services.userService` | | 5 |
| `...services.categoryService` | | 5 |
| `...models.User` | | ~12 (getters/setters) |
| `...models.Product` | | ~16 (getters/setters) |
| `...dao.userDao` | | 6 |

---

## Execution Scripts

### Full Test Script

```bash
#!/bin/bash
# V2 Schema Test Script

API_URL="http://localhost:8080"
EMAIL="admin@example.com"
PASSWORD="123456aA@"

# Step 1: Login
echo "Step 1: Login..."
LOGIN_RESPONSE=$(curl -s -X POST "$API_URL/api/auth/login" \
  -H "Content-Type: application/json" \
  -d "{\"email\": \"$EMAIL\", \"password\": \"$PASSWORD\"}")

TOKEN=$(echo $LOGIN_RESPONSE | jq -r '.access_token')
echo "Token: ${TOKEN:0:20}..."

# Step 2: Create Project
echo "Step 2: Creating project..."
PROJECT_RESPONSE=$(curl -s -X POST "$API_URL/api/projects" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name": "JtProject-V2-Test", "description": "V2 Schema Verification"}')

PROJECT_ID=$(echo $PROJECT_RESPONSE | jq -r '.id')
echo "Project ID: $PROJECT_ID"

# Step 3: Upload Source
echo "Step 3: Uploading source..."
curl -s -X POST "$API_URL/api/projects/$PROJECT_ID/upload" \
  -H "Authorization: Bearer $TOKEN" \
  -F "file=@./sample-source.zip"

# Step 4: Start Indexing
echo "Step 4: Starting indexing..."
curl -s -X POST "$API_URL/api/projects/$PROJECT_ID/indexing/start" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"options": {"parse_only": true}}'

# Step 5: Wait for completion
echo "Step 5: Waiting for indexing..."
while true; do
  STATUS=$(curl -s "$API_URL/api/projects/$PROJECT_ID/indexing/status" \
    -H "Authorization: Bearer $TOKEN" | jq -r '.status')
  echo "Status: $STATUS"
  if [ "$STATUS" == "completed" ] || [ "$STATUS" == "failed" ]; then
    break
  fi
  sleep 5
done

echo "Indexing completed. Run FalkorDB verification queries."
```

### FalkorDB Verification Script

```bash
#!/bin/bash
# FalkorDB Verification Script
# Run inside FalkorDB container: docker exec -it code-kb-falkordb-1 redis-cli -p 6380

GRAPH_NAME="graph_<PROJECT_ID>"

# Count DefinitionNodes
echo "GRAPH.QUERY $GRAPH_NAME \"MATCH (n:DefinitionNode) RETURN n.definition_type, count(n) ORDER BY count(n) DESC\""

# Count FileNodes
echo "GRAPH.QUERY $GRAPH_NAME \"MATCH (f:FileNode) RETURN count(f)\""

# List Classes
echo "GRAPH.QUERY $GRAPH_NAME \"MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN n.fqn, n.name ORDER BY n.fqn\""

# Check V1 nodes don't exist
echo "GRAPH.QUERY $GRAPH_NAME \"MATCH (n:Class) RETURN count(n)\""
echo "GRAPH.QUERY $GRAPH_NAME \"MATCH (n:Method) RETURN count(n)\""
```

---

## Error Handling & Debugging

### Common Issues

1. **No nodes created**: Check indexing logs, verify zip file structure
2. **Missing relationships**: Check CALLS processor, verify method resolution
3. **V1 nodes still exist**: Database not cleaned before test, run delete queries
4. **fqn is null**: Check ingestor.rs qualified_name → fqn mapping

### Debug Queries

```cypher
// Check node properties
MATCH (n:DefinitionNode) RETURN keys(n) LIMIT 1

// Check specific node
MATCH (n:DefinitionNode {name: 'AdminController'}) RETURN n

// Check relationship properties
MATCH ()-[r:CALLS]->() RETURN keys(r) LIMIT 1
```

---

## Test Results

| Date | Tester | Result | Notes |
|------|--------|--------|-------|
| | | | |

---

## Execution Log

### Run #1: [Date/Time]

#### Phase 1: Environment Check
- [ ] Docker containers running
- [ ] MySQL connectivity OK
- [ ] FalkorDB connectivity OK

#### Phase 2: Build & Start
- [ ] `cargo check` passed
- [ ] Backend started successfully
- [ ] Health check OK

#### Phase 3: Test Execution
- [ ] Login successful, token received
- [ ] Project created: `PROJECT_ID`
- [ ] Source uploaded
- [ ] Indexing completed

#### Phase 4: Verification Results

| Check | Expected | Actual | Status |
|-------|----------|--------|--------|
| DefinitionNode count | 100+ | | |
| Class nodes | 22+ | | |
| Method nodes | 80+ | | |
| FileNode count | 25 | | |
| No V1 Class nodes | 0 | | |
| No V1 Method nodes | 0 | | |
| All have fqn | 0 nulls | | |
| DEFINES_METHOD | 80+ | | |
| CALLS | 50+ | | |

#### Errors Found & Fixes Applied

| # | Error Description | Root Cause | Fix Applied | File Changed | Verified |
|---|-------------------|------------|-------------|--------------|----------|
| 1 | | | | | |
| 2 | | | | | |

#### Final Status: [ ] PASS / [ ] FAIL (needs retry)

---

## Appendix: Complete File List

```
./sample-source/JtProject/src/main/java/com/jtspringproject/JtSpringProject/
├── configuration/
│   └── SecurityConfiguration.java
├── controller/
│   ├── AdminController.java
│   ├── ErrorController.java
│   └── UserController.java
├── dao/
│   ├── cartDao.java
│   ├── cartProductDao.java
│   ├── categoryDao.java
│   ├── productDao.java
│   └── userDao.java
├── models/
│   ├── Cart.java
│   ├── CartProduct.java
│   ├── CartProductId.java
│   ├── Category.java
│   ├── Product.java
│   └── User.java
├── repository/
│   └── CartProductRepository.java
├── services/
│   ├── cartService.java
│   ├── categoryService.java
│   ├── productService.java
│   └── userService.java
├── HibernateConfiguration.java
└── JtSpringProjectApplication.java

./sample-source/JtProject/src/test/java/com/jtspringproject/JtSpringProject/
├── JtSpringProjectApplicationTests.java
└── models/
    ├── CartProductIdTest.java
    └── CartProductTest.java
```
