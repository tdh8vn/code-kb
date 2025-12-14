# Database Design - データベース設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Database Design (データベース設計)** là tài liệu thiết kế chi tiết về cấu trúc database, bao gồm:

- Physical table design (column definitions, data types)
- Primary keys, foreign keys, constraints
- Indexes cho performance
- ER Diagram chi tiết
- Data dictionary
- Migration scripts guidelines

### 1.2 Phân Biệt với Basic Design

| Khía Cạnh | Basic Design | Detail Design |
|-----------|--------------|---------------|
| **ER Diagram** | Conceptual/Logical | Physical |
| **Data Types** | Abstract (string, number) | Exact (VARCHAR(100), INT) |
| **Constraints** | Business rules | Technical constraints |
| **Indexes** | Không có | Đầy đủ index design |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | Full RDBMS/NoSQL design |
| Mobile Application | ✅ **Bắt buộc** | Backend DB + local storage |
| Desktop Application | ✅ **Bắt buộc** | Local/remote database |
| Batch Processing | ✅ **Bắt buộc** | Data warehouse design |
| API/Microservices | ✅ **Bắt buộc** | Service-specific databases |
| Embedded System | ⚠️ **Tùy chọn** | Chỉ khi có persistent storage |
| In-Memory Only | ❌ **Không áp dụng** | Không có persistent data |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Review Logical ER từ Basic Design
    ↓
Step 2: Convert to Physical ER Diagram
    ↓
Step 3: Define exact data types per column
    ↓
Step 4: Define constraints (PK, FK, UNIQUE, CHECK)
    ↓
Step 5: Design indexes for query patterns
    ↓
Step 6: Create data dictionary
    ↓
Step 7: Plan partitioning/sharding (if needed)
    ↓
Step 8: Review với DBA team
```

### 2.2 Best Practices

#### 2.2.1 Naming Conventions

| Element | Convention | Example |
|---------|------------|---------|
| Table | snake_case, plural | `orders`, `order_items` |
| Column | snake_case | `customer_name`, `created_at` |
| Primary Key | `id` hoặc `{table}_id` | `id`, `order_id` |
| Foreign Key | `{referenced_table}_id` | `customer_id` |
| Index | `idx_{table}_{columns}` | `idx_orders_customer_id` |
| Unique | `uq_{table}_{columns}` | `uq_users_email` |

#### 2.2.2 Data Type Guidelines

| Category | Recommended | Avoid | Reason |
|----------|-------------|-------|--------|
| ID | BIGINT / UUID | INT | Scalability |
| Money | DECIMAL(19,4) | FLOAT | Precision |
| Timestamp | TIMESTAMP WITH TZ | DATE | Timezone issues |
| Status | ENUM / VARCHAR | INT code | Readability |
| Text < 255 | VARCHAR(n) | TEXT | Performance |
| Text > 255 | TEXT | VARCHAR(MAX) | Flexibility |

#### 2.2.3 Index Design Principles

1. **Index theo Query Patterns**
   - Analyze expected queries
   - Index columns in WHERE, JOIN, ORDER BY

2. **Composite Index Order**
   - High selectivity columns first
   - Most frequently filtered first

3. **Avoid Over-Indexing**
   - Each index slows down INSERT/UPDATE
   - Balance read vs write performance

### 2.3 Nguyên Tắc Quan Trọng

1. **Normalization**
   - 3NF cho OLTP systems
   - Denormalize có chọn lọc cho performance

2. **Data Integrity**
   - FK constraints cho referential integrity
   - CHECK constraints cho business rules

3. **Audit Trail**
   - `created_at`, `updated_at` cho mọi table
   - `created_by`, `updated_by` khi cần

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Database Overview | データベース概要 | ✅ | Tổng quan database |
| 2 | ER Diagram | ER図 | ✅ | Physical ER Diagram |
| 3 | Table List | テーブル一覧 | ✅ | Danh sách tất cả tables |
| 4 | Table Definitions | テーブル定義 | ✅ | Chi tiết từng table |
| 5 | Data Dictionary | データディクショナリ | ✅ | Column definitions |
| 6 | Index Definitions | インデックス定義 | ✅ | All indexes |
| 7 | Relationship Definitions | リレーション定義 | ✅ | Foreign keys |
| 8 | Enum/Code Tables | コード定義 | ✅ | Master data |
| 9 | Partitioning Strategy | パーティショニング | ⚠️ | For large tables |
| 10 | Migration Strategy | マイグレーション | ⚠️ | Version control |

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Overview | Database technology, version | Prose |
| Design Decisions | Normalization level, strategies | Bullet points |
| Performance Considerations | Query patterns, expected load | Numbered list |

### 4.2 Diagram Sections

#### 4.2.1 ER Diagram (Physical)

**Mục đích**: Hiển thị tables và relationships

**PlantUML Example**:
```plantuml
@startuml
!define Table(name,desc) class name as "desc" << (T,#FFAAAA) >>
!define PK(x) <b>x</b>
!define FK(x) <i>x</i>

hide methods
hide stereotypes

Table(customers, "customers") {
    PK(id): BIGINT
    --
    email: VARCHAR(255) <<UNIQUE>>
    password_hash: VARCHAR(255)
    first_name: VARCHAR(100)
    last_name: VARCHAR(100)
    phone: VARCHAR(20)
    status: ENUM
    created_at: TIMESTAMP
    updated_at: TIMESTAMP
}

Table(orders, "orders") {
    PK(id): BIGINT
    --
    FK(customer_id): BIGINT
    order_number: VARCHAR(20) <<UNIQUE>>
    status: ENUM
    total_amount: DECIMAL(19,4)
    tax_amount: DECIMAL(19,4)
    currency: VARCHAR(3)
    notes: TEXT
    ordered_at: TIMESTAMP
    created_at: TIMESTAMP
    updated_at: TIMESTAMP
}

Table(order_items, "order_items") {
    PK(id): BIGINT
    --
    FK(order_id): BIGINT
    FK(product_id): BIGINT
    quantity: INT
    unit_price: DECIMAL(19,4)
    subtotal: DECIMAL(19,4)
    created_at: TIMESTAMP
}

Table(products, "products") {
    PK(id): BIGINT
    --
    sku: VARCHAR(50) <<UNIQUE>>
    name: VARCHAR(255)
    description: TEXT
    price: DECIMAL(19,4)
    stock_quantity: INT
    status: ENUM
    created_at: TIMESTAMP
    updated_at: TIMESTAMP
}

customers "1" --> "0..*" orders : places
orders "1" --> "1..*" order_items : contains
products "1" --> "0..*" order_items : included_in

@enduml
```

**Elements cần có**:
- Table với tất cả columns
- Data types
- Primary key (PK)
- Foreign keys (FK)
- Unique constraints
- Relationships với cardinality

### 4.3 Table Sections

#### 4.3.1 Table List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Table ID | String | Mã định danh (TBL-XXX) |
| Table Name | String | Tên table |
| Description | Text | Mô tả mục đích |
| Type | Enum | Master / Transaction / Log / Archive |
| Estimated Rows | Number | Ước tính số rows |
| Related Requirements | List | Requirements |

**Example**:

| Table ID | Name | Description | Type | Est. Rows | Req |
|----------|------|-------------|------|-----------|-----|
| TBL-001 | customers | Customer information | Master | 100K | REQ-001 |
| TBL-002 | orders | Order headers | Transaction | 1M | REQ-010 |
| TBL-003 | order_items | Order line items | Transaction | 5M | REQ-010 |
| TBL-004 | products | Product catalog | Master | 10K | REQ-020 |
| TBL-005 | order_status_history | Order status changes | Log | 3M | REQ-015 |

#### 4.3.2 Table Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Column Name | String | Tên column |
| Data Type | String | Type với precision |
| Nullable | Boolean | Allow NULL? |
| Default | String | Default value |
| PK | Boolean | Primary key? |
| FK | String | Reference table.column |
| Unique | Boolean | Unique constraint? |
| Check | String | Check constraint |
| Description | Text | Mô tả |

**Example - orders table**:

| Column | Data Type | Null | Default | PK | FK | Unique | Check | Description |
|--------|-----------|------|---------|----|----|--------|-------|-------------|
| id | BIGINT | NO | AUTO_INCREMENT | ✓ | - | - | - | Primary key |
| customer_id | BIGINT | NO | - | - | customers.id | - | - | Customer reference |
| order_number | VARCHAR(20) | NO | - | - | - | ✓ | - | Unique order number |
| status | ENUM | NO | 'PENDING' | - | - | - | - | Order status |
| total_amount | DECIMAL(19,4) | NO | 0 | - | - | - | >= 0 | Total amount |
| tax_amount | DECIMAL(19,4) | NO | 0 | - | - | - | >= 0 | Tax amount |
| currency | VARCHAR(3) | NO | 'JPY' | - | - | - | - | Currency code |
| notes | TEXT | YES | NULL | - | - | - | - | Order notes |
| ordered_at | TIMESTAMP | NO | CURRENT_TIMESTAMP | - | - | - | - | Order timestamp |
| created_at | TIMESTAMP | NO | CURRENT_TIMESTAMP | - | - | - | - | Created timestamp |
| updated_at | TIMESTAMP | NO | CURRENT_TIMESTAMP | - | - | - | - | Updated timestamp |

#### 4.3.3 Index Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Index Name | String | Tên index |
| Table | String | Table name |
| Columns | List | Indexed columns |
| Type | Enum | BTREE / HASH / FULLTEXT / GIN |
| Unique | Boolean | Unique index? |
| Purpose | Text | Mục đích sử dụng |

**Example**:

| Index Name | Table | Columns | Type | Unique | Purpose |
|------------|-------|---------|------|--------|---------|
| pk_orders | orders | id | BTREE | ✓ | Primary key |
| uq_orders_number | orders | order_number | BTREE | ✓ | Unique constraint |
| idx_orders_customer | orders | customer_id | BTREE | - | Customer lookup |
| idx_orders_status | orders | status | BTREE | - | Status filtering |
| idx_orders_date | orders | ordered_at | BTREE | - | Date range queries |
| idx_orders_customer_date | orders | customer_id, ordered_at | BTREE | - | Customer order history |

#### 4.3.4 Foreign Key Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| FK Name | String | Constraint name |
| Child Table | String | Table chứa FK |
| Child Column | String | FK column |
| Parent Table | String | Referenced table |
| Parent Column | String | Referenced column |
| On Update | Enum | CASCADE / RESTRICT / SET NULL |
| On Delete | Enum | CASCADE / RESTRICT / SET NULL |

**Example**:

| FK Name | Child Table | Child Column | Parent Table | Parent Column | On Update | On Delete |
|---------|-------------|--------------|--------------|---------------|-----------|-----------|
| fk_orders_customer | orders | customer_id | customers | id | CASCADE | RESTRICT |
| fk_order_items_order | order_items | order_id | orders | id | CASCADE | CASCADE |
| fk_order_items_product | order_items | product_id | products | id | CASCADE | RESTRICT |

#### 4.3.5 Enum/Code Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Code Name | String | Tên enum/code |
| Value | String | Giá trị |
| Display (JP) | String | Label tiếng Nhật |
| Display (EN) | String | Label tiếng Anh |
| Sort Order | Number | Thứ tự hiển thị |
| Active | Boolean | Còn sử dụng? |

**Example - Order Status**:

| Code Name | Value | Display (JP) | Display (EN) | Sort | Active |
|-----------|-------|--------------|--------------|------|--------|
| OrderStatus | PENDING | 保留中 | Pending | 1 | ✓ |
| OrderStatus | CONFIRMED | 確認済み | Confirmed | 2 | ✓ |
| OrderStatus | PROCESSING | 処理中 | Processing | 3 | ✓ |
| OrderStatus | SHIPPED | 発送済み | Shipped | 4 | ✓ |
| OrderStatus | DELIVERED | 配達済み | Delivered | 5 | ✓ |
| OrderStatus | CANCELLED | キャンセル | Cancelled | 6 | ✓ |
| OrderStatus | REFUNDED | 返金済み | Refunded | 7 | ✓ |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Database Design - [Database Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-DB-001 |
| Database Name | [Name] |
| DBMS | [PostgreSQL 15 / MySQL 8 / etc.] |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Database Technology
[DBMS selection rationale]

### 1.2 Schema Overview
[High-level schema description]

### 1.3 Design Decisions
[Key decisions made]

## 2. ER Diagram
[PlantUML Physical ER Diagram]

## 3. Table List
[Table list table]

## 4. Table Definitions

### 4.1 [table_name_1]
#### Description
[Table purpose]

#### Columns
[Column definition table]

#### Indexes
[Indexes for this table]

### 4.2 [table_name_2]
[Repeat for each table]

## 5. Relationships
[FK definition table]

## 6. Enum/Code Definitions
[Code tables]

## 7. Performance Considerations

### 7.1 Expected Query Patterns
[List of common queries]

### 7.2 Index Strategy
[Explanation of index choices]

### 7.3 Partitioning (if applicable)
[Partitioning strategy]

## 8. Migration Strategy
[How to manage schema changes]

## Appendix A: DDL Scripts
[SQL CREATE TABLE statements]
```

### 5.2 Ví Dụ Thực Tế: E-Commerce Database

```markdown
# Database Design - E-Commerce Database

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-DB-001 |
| Database Name | ecommerce |
| DBMS | PostgreSQL 15 |
| Character Set | UTF-8 |
| Collation | en_US.UTF-8 |
| Version | 1.0 |

## 1. Overview

### 1.1 Database Technology
PostgreSQL 15 was selected for:
- ACID compliance
- JSON support for flexible data
- Full-text search capability
- Strong performance at scale

### 1.2 Design Decisions
- 3NF normalization for core tables
- Soft delete using `deleted_at` column
- UUID for public-facing IDs
- BIGINT SERIAL for internal IDs

## 2. ER Diagram

[See PlantUML diagram in section 4.2.1]

## 3. Table List

| ID | Name | Type | Est. Rows |
|----|------|------|-----------|
| TBL-001 | customers | Master | 100,000 |
| TBL-002 | orders | Transaction | 1,000,000 |
| TBL-003 | order_items | Transaction | 5,000,000 |
| TBL-004 | products | Master | 10,000 |

## 4. Table Definitions

### 4.1 customers

**Description**: Customer account information

**Columns**:

| Column | Type | Null | Default | Description |
|--------|------|------|---------|-------------|
| id | BIGSERIAL | NO | - | PK |
| uuid | UUID | NO | gen_random_uuid() | Public ID |
| email | VARCHAR(255) | NO | - | Login email (UNIQUE) |
| password_hash | VARCHAR(255) | NO | - | Bcrypt hash |
| first_name | VARCHAR(100) | NO | - | First name |
| last_name | VARCHAR(100) | NO | - | Last name |
| phone | VARCHAR(20) | YES | NULL | Phone number |
| status | VARCHAR(20) | NO | 'ACTIVE' | Account status |
| created_at | TIMESTAMPTZ | NO | NOW() | Created |
| updated_at | TIMESTAMPTZ | NO | NOW() | Updated |
| deleted_at | TIMESTAMPTZ | YES | NULL | Soft delete |

**Indexes**:

| Name | Columns | Type | Unique |
|------|---------|------|--------|
| pk_customers | id | BTREE | ✓ |
| uq_customers_uuid | uuid | BTREE | ✓ |
| uq_customers_email | email | BTREE | ✓ |
| idx_customers_status | status | BTREE | - |

## 5. Relationships

| FK | Child | Parent | On Delete |
|----|-------|--------|-----------|
| fk_orders_customer | orders.customer_id | customers.id | RESTRICT |
| fk_order_items_order | order_items.order_id | orders.id | CASCADE |

## 6. Enum Definitions

### Order Status
| Value | JP | EN |
|-------|----|----|
| PENDING | 保留中 | Pending |
| CONFIRMED | 確認済み | Confirmed |
| SHIPPED | 発送済み | Shipped |
| DELIVERED | 配達済み | Delivered |
| CANCELLED | キャンセル | Cancelled |

## Appendix A: DDL Scripts

```sql
CREATE TABLE customers (
    id BIGSERIAL PRIMARY KEY,
    uuid UUID NOT NULL DEFAULT gen_random_uuid(),
    email VARCHAR(255) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    first_name VARCHAR(100) NOT NULL,
    last_name VARCHAR(100) NOT NULL,
    phone VARCHAR(20),
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    CONSTRAINT uq_customers_uuid UNIQUE (uuid),
    CONSTRAINT uq_customers_email UNIQUE (email),
    CONSTRAINT chk_customers_status CHECK (status IN ('ACTIVE', 'INACTIVE', 'SUSPENDED'))
);

CREATE INDEX idx_customers_status ON customers(status);

CREATE TABLE orders (
    id BIGSERIAL PRIMARY KEY,
    customer_id BIGINT NOT NULL REFERENCES customers(id) ON DELETE RESTRICT,
    order_number VARCHAR(20) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',
    total_amount DECIMAL(19,4) NOT NULL DEFAULT 0,
    tax_amount DECIMAL(19,4) NOT NULL DEFAULT 0,
    currency VARCHAR(3) NOT NULL DEFAULT 'JPY',
    notes TEXT,
    ordered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_orders_number UNIQUE (order_number),
    CONSTRAINT chk_orders_amount CHECK (total_amount >= 0)
);

CREATE INDEX idx_orders_customer ON orders(customer_id);
CREATE INDEX idx_orders_status ON orders(status);
CREATE INDEX idx_orders_date ON orders(ordered_at);
```
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | All tables defined? | ☐ |
| 2 | All columns have data types? | ☐ |
| 3 | All PKs defined? | ☐ |
| 4 | All FKs defined? | ☐ |
| 5 | All indexes designed? | ☐ |
| 6 | All enums documented? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | Naming conventions consistent? | ☐ |
| 2 | Appropriate data types? | ☐ |
| 3 | Referential integrity complete? | ☐ |
| 4 | Performance considered? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
