# Batch Design - バッチ設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Batch Design (バッチ設計)** là tài liệu thiết kế chi tiết cho các xử lý batch (xử lý hàng loạt không tương tác), bao gồm:

- Batch job specifications
- Scheduling và dependencies
- Input/Output data handling
- Error handling và recovery
- Performance considerations
- Monitoring và alerting

### 1.2 Batch Processing Là Gì?

| Đặc Điểm | Online Processing | Batch Processing |
|----------|-------------------|------------------|
| Trigger | User action | Schedule/Event |
| Interaction | Realtime | Non-interactive |
| Data Volume | Single records | Large datasets |
| Response | Immediate | Delayed |
| Example | Order creation | Daily report generation |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ⚠️ **Tùy chọn** | Background jobs, scheduled tasks |
| Mobile Application | ❌ **Không áp dụng** | Xử lý chủ yếu realtime |
| Desktop Application | ❌ **Không áp dụng** | Trừ khi có scheduled tasks |
| Batch Processing System | ✅ **Bắt buộc** | Core documentation |
| Data Warehouse/ETL | ✅ **Bắt buộc** | ETL pipelines |
| API/Microservices | ⚠️ **Tùy chọn** | Background workers |
| Embedded System | ❌ **Không áp dụng** | Realtime processing |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Identify all batch jobs từ requirements
    ↓
Step 2: Define job schedule và triggers
    ↓
Step 3: Define input sources và output targets
    ↓
Step 4: Design processing logic
    ↓
Step 5: Define error handling strategy
    ↓
Step 6: Design recovery/restart mechanism
    ↓
Step 7: Define monitoring và alerts
    ↓
Step 8: Performance estimation
```

### 2.2 Best Practices

#### 2.2.1 Job Design Principles

| Principle | Mô Tả | Benefit |
|-----------|-------|---------|
| **Idempotent** | Chạy lại cho kết quả giống nhau | Safe restart |
| **Restartable** | Có thể resume từ failure point | Efficiency |
| **Chunk-based** | Xử lý theo chunks | Memory management |
| **Logged** | Log đầy đủ progress | Debugging |

#### 2.2.2 Error Handling Strategies

| Strategy | Khi Nào | Ví Dụ |
|----------|---------|-------|
| Skip | Non-critical records | Bad format row |
| Retry | Transient failures | Network timeout |
| Stop | Critical errors | DB connection lost |
| Alert | All failures | Send notification |

#### 2.2.3 Performance Considerations

- Process in parallel where possible
- Use bulk operations (bulk insert/update)
- Optimize memory usage
- Consider database load impact

### 2.3 Nguyên Tắc Quan Trọng

1. **Checkpoint Regularly**
   - Save progress periodically
   - Enable restart from checkpoint

2. **Resource Management**
   - Release resources promptly
   - Monitor memory usage
   - Consider database connections

3. **Dependency Management**
   - Clear job dependencies
   - Proper sequencing
   - Handle failures gracefully

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Batch Job List | バッチ一覧 | ✅ | Danh sách tất cả jobs |
| 2 | Job Flow Diagram | ジョブフロー図 | ✅ | Job dependencies |
| 3 | Schedule Definition | スケジュール定義 | ✅ | Job schedules |
| 4 | Job Specifications | ジョブ仕様 | ✅ | Chi tiết từng job |
| 5 | Input/Output Definition | 入出力定義 | ✅ | Data sources/targets |
| 6 | Processing Logic | 処理ロジック | ✅ | Step-by-step logic |
| 7 | Error Handling | エラー処理 | ✅ | Error strategies |
| 8 | Restart/Recovery | リスタート設計 | ✅ | Recovery mechanism |
| 9 | Monitoring/Alerts | 監視・アラート | ⚠️ | Monitoring specs |
| 10 | Performance Estimate | 性能見積 | ⚠️ | Time/resource estimates |

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Overview | Batch system overview | Prose |
| Execution Environment | Runtime environment | Table |
| Constraints | Processing windows, limits | Bullet points |

### 4.2 Diagram Sections

#### 4.2.1 Job Flow Diagram

**Mục đích**: Hiển thị job dependencies và execution order

**PlantUML Example**:
```plantuml
@startuml
skinparam activity {
    BackgroundColor LightBlue
    BorderColor DarkBlue
}

start

partition "Daily Batch (02:00)" {
    :JOB-001: Extract Orders;

    fork
        :JOB-002: Calculate Sales Report;
    fork again
        :JOB-003: Update Inventory;
    end fork

    :JOB-004: Generate Daily Summary;
}

partition "Monthly Batch (1st 03:00)" {
    :JOB-010: Monthly Aggregation;
    :JOB-011: Generate Monthly Report;
    :JOB-012: Archive Old Data;
}

stop

@enduml
```

#### 4.2.2 Job Detail Activity Diagram

**Mục đích**: Hiển thị processing flow của một job

**PlantUML Example**:
```plantuml
@startuml
start

:Initialize Job;
:Load Configuration;

:Read Input Data;
note right: Source: orders table\nFilter: status = 'COMPLETED'\nDate: yesterday

while (More records?) is (yes)
    :Read Chunk (1000 records);

    :Process Records;

    if (Error?) then (yes)
        :Log Error;
        :Skip Record;
    else (no)
        :Write to Output;
    endif

    :Update Checkpoint;
endwhile (no)

:Generate Summary;
:Send Completion Notification;

stop

@enduml
```

#### 4.2.3 State Machine Diagram (Job Status)

**PlantUML Example**:
```plantuml
@startuml
[*] --> PENDING : Job scheduled

PENDING --> RUNNING : Start execution
RUNNING --> COMPLETED : Success
RUNNING --> FAILED : Error
RUNNING --> STOPPED : Manual stop

FAILED --> PENDING : Retry
STOPPED --> PENDING : Resume

COMPLETED --> [*]
FAILED --> [*] : Max retries exceeded

@enduml
```

### 4.3 Table Sections

#### 4.3.1 Batch Job List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Job ID | String | Mã định danh (JOB-XXX) |
| Job Name | String | Tên job |
| Description | Text | Mô tả mục đích |
| Type | Enum | Extract / Transform / Load / Report / Maintenance |
| Schedule | String | Cron expression hoặc trigger |
| Priority | Enum | Critical / High / Normal / Low |
| Dependencies | List | Jobs phải chạy trước |
| Owner | String | Team chịu trách nhiệm |

**Example**:

| ID | Name | Type | Schedule | Priority | Dependencies | Owner |
|----|------|------|----------|----------|--------------|-------|
| JOB-001 | Extract Daily Orders | Extract | 0 2 * * * | Critical | - | Data Team |
| JOB-002 | Calculate Sales Report | Transform | 0 3 * * * | High | JOB-001 | Analytics |
| JOB-003 | Update Inventory | Transform | 0 2 * * * | High | JOB-001 | Inventory |
| JOB-004 | Generate Daily Summary | Report | 0 4 * * * | Normal | JOB-002, JOB-003 | Analytics |
| JOB-010 | Monthly Aggregation | Transform | 0 3 1 * * | High | - | Analytics |
| JOB-020 | Archive Old Orders | Maintenance | 0 5 * * 0 | Low | - | DBA |

#### 4.3.2 Job Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Item | String | Specification item |
| Value | String | Value/Description |

**Example - JOB-001: Extract Daily Orders**:

| Item | Value |
|------|-------|
| **Job ID** | JOB-001 |
| **Job Name** | Extract Daily Orders |
| **Description** | Extract completed orders from yesterday for reporting |
| **Schedule** | Daily at 02:00 JST (0 2 * * *) |
| **Execution Time** | ~15 minutes (estimated) |
| **Memory** | 2GB max |
| **Dependencies** | None (first job of daily batch) |
| **Trigger** | Scheduled + Manual trigger via Admin UI |

#### 4.3.3 Input Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Input ID | String | Mã input |
| Source Type | Enum | Database / File / API / Queue |
| Source | String | Table name, file path, etc. |
| Filter | Text | Selection criteria |
| Expected Volume | String | Estimated record count |

**Example**:

| Input ID | Source Type | Source | Filter | Volume |
|----------|-------------|--------|--------|--------|
| IN-001 | Database | orders table | status='COMPLETED' AND date=yesterday | ~10,000 |
| IN-002 | Database | order_items table | order_id IN (selected orders) | ~50,000 |
| IN-003 | File | /data/products.csv | - | ~5,000 |

#### 4.3.4 Output Definition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Output ID | String | Mã output |
| Target Type | Enum | Database / File / API / Queue |
| Target | String | Table name, file path, etc. |
| Format | String | Data format |
| Retention | String | How long to keep |

**Example**:

| Output ID | Target Type | Target | Format | Retention |
|-----------|-------------|--------|--------|-----------|
| OUT-001 | Database | daily_sales_summary | INSERT | Permanent |
| OUT-002 | File | /reports/daily_sales_YYYYMMDD.csv | CSV (UTF-8) | 90 days |
| OUT-003 | File | /archive/orders_YYYYMMDD.json.gz | JSON (gzipped) | 1 year |

#### 4.3.5 Processing Logic Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Step | Number | Step number |
| Process | Text | Processing description |
| Input | String | Input used |
| Output | String | Output produced |
| Error Handling | Text | How to handle errors |

**Example - JOB-002: Calculate Sales Report**:

| Step | Process | Input | Output | Error Handling |
|------|---------|-------|--------|----------------|
| 1 | Initialize - Load config, validate parameters | Config file | - | Stop on error |
| 2 | Read orders from staging table | IN-001 | - | Stop on error |
| 3 | For each order: Calculate totals by category | Order data | - | Skip bad records, log error |
| 4 | Aggregate by product category | Step 3 result | - | - |
| 5 | Aggregate by region | Step 3 result | - | - |
| 6 | Write summary to database | Step 4, 5 | OUT-001 | Retry 3 times, then stop |
| 7 | Generate CSV report | OUT-001 | OUT-002 | Continue on error, alert |
| 8 | Send completion notification | - | Email | Log and continue |

#### 4.3.6 Error Handling Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Error Type | String | Loại lỗi |
| Error Code | String | Mã lỗi |
| Handling | Enum | Skip / Retry / Stop / Alert |
| Retry Count | Number | Số lần retry |
| Recovery | Text | Recovery action |

**Example**:

| Error Type | Code | Handling | Retry | Recovery |
|------------|------|----------|-------|----------|
| Database connection lost | ERR-DB-001 | Retry then Stop | 3 | Auto-retry with exponential backoff |
| Invalid data format | ERR-DATA-001 | Skip + Alert | - | Skip record, log to error table |
| File not found | ERR-FILE-001 | Stop + Alert | - | Check source system, re-run |
| Timeout | ERR-TIMEOUT | Retry | 3 | Increase timeout, retry |
| Out of memory | ERR-MEM-001 | Stop + Alert | - | Reduce chunk size, re-run |
| Duplicate key | ERR-DUP-001 | Skip | - | Log and continue |

#### 4.3.7 Restart/Recovery Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Scenario | Text | Failure scenario |
| Checkpoint | Text | Where progress is saved |
| Recovery Action | Text | How to recover |
| Data Cleanup | Text | Cleanup needed before restart |

**Example**:

| Scenario | Checkpoint | Recovery Action | Cleanup |
|----------|------------|-----------------|---------|
| Job failed mid-processing | Last processed order_id saved in job_status table | Resume from last checkpoint | None |
| Database connection lost | Transaction rolled back | Re-run from last commit point | None |
| Output file corrupted | Processing complete, file write failed | Re-generate output file | Delete partial file |
| Server crash | Unknown state | Check job_status, resume or restart | Verify data consistency |

#### 4.3.8 Monitoring & Alerts Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Metric | String | What to monitor |
| Threshold | String | Alert threshold |
| Alert Type | Enum | Email / Slack / PagerDuty |
| Recipients | List | Who to notify |
| Severity | Enum | Critical / Warning / Info |

**Example**:

| Metric | Threshold | Alert Type | Recipients | Severity |
|--------|-----------|------------|------------|----------|
| Job failed | Any failure | Email + Slack | ops-team@, #batch-alerts | Critical |
| Job running > 2x expected | > 30 minutes | Email | data-team@ | Warning |
| Records skipped | > 1% of total | Email | data-team@ | Warning |
| Job not started | > 10 min past schedule | Slack | #batch-alerts | Warning |
| Database CPU > 80% | > 80% for 5 min | PagerDuty | on-call | Critical |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Batch Design - [System Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-BAT-001 |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Batch Processing Overview
[Description of batch processing needs]

### 1.2 Execution Environment
| Item | Value |
|------|-------|
| Server | batch-server-01 |
| OS | Linux (RHEL 8) |
| Scheduler | Apache Airflow |
| Database | PostgreSQL 15 |

### 1.3 Processing Windows
[When batch can run, restrictions]

## 2. Job List
[Batch job list table]

## 3. Job Flow
[Job flow diagram]

## 4. Job Specifications

### 4.1 JOB-001: [Job Name]
#### Overview
[Job description]

#### Schedule
[Cron expression + explanation]

#### Input
[Input definition table]

#### Output
[Output definition table]

#### Processing Logic
[Processing steps table]

#### Error Handling
[Error handling table]

#### Restart/Recovery
[Recovery procedures]

### 4.2 JOB-002: [Job Name]
[Repeat for each job]

## 5. Monitoring & Alerts
[Monitoring table]

## 6. Performance Estimates
[Performance table]

## Appendix A: Cron Schedule Reference
[Cron expressions explained]
```

### 5.2 Ví Dụ Thực Tế: Daily Sales Batch

```markdown
# Batch Design - Daily Sales Processing

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-BAT-001 |
| System | E-Commerce Platform |
| Version | 1.0 |
| Last Updated | 2025-01-20 |

## 1. Overview

### 1.1 Batch Processing Overview
Daily batch processing for sales reporting and inventory updates.
Runs every night from 02:00-05:00 JST during low-traffic period.

### 1.2 Execution Environment
| Item | Value |
|------|-------|
| Server | batch-prod-01 (8 CPU, 32GB RAM) |
| Scheduler | Apache Airflow 2.5 |
| Database | PostgreSQL 15 |
| Storage | AWS S3 |

## 2. Job Flow

```
02:00 → JOB-001: Extract Orders
        ↓
02:30 → [Parallel]
        ├─ JOB-002: Sales Report
        └─ JOB-003: Inventory Update
        ↓
03:30 → JOB-004: Daily Summary
        ↓
04:00 → JOB-005: Send Reports
```

## 3. Job Specifications

### 3.1 JOB-001: Extract Daily Orders

**Schedule**: 0 2 * * * (Daily at 02:00)

**Processing Logic**:

| Step | Process | Error Handling |
|------|---------|----------------|
| 1 | Get yesterday's date range | Stop on error |
| 2 | Query completed orders | Stop on error |
| 3 | Write to staging table | Retry 3 times |
| 4 | Log completion | Continue |

**Pseudo-code**:
```
BEGIN
    yesterday = TODAY() - 1 day

    SELECT * FROM orders
    WHERE status = 'COMPLETED'
    AND ordered_at BETWEEN yesterday 00:00 AND yesterday 23:59

    FOR EACH batch of 1000 orders DO
        INSERT INTO staging_orders
        UPDATE checkpoint
    END FOR

    LOG completion stats
END
```

## 4. Monitoring

| Metric | Threshold | Alert |
|--------|-----------|-------|
| Job failure | Any | Critical - PagerDuty |
| Duration > 2x | > 30 min | Warning - Slack |
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | All batch jobs listed? | ☐ |
| 2 | Job dependencies defined? | ☐ |
| 3 | Schedules documented? | ☐ |
| 4 | Input/output specified? | ☐ |
| 5 | Error handling defined? | ☐ |
| 6 | Recovery procedures documented? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | Jobs are idempotent? | ☐ |
| 2 | Jobs are restartable? | ☐ |
| 3 | Monitoring in place? | ☐ |
| 4 | Performance estimated? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
