# Process Flow - 処理フロー設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Process Flow (処理フロー)** là tài liệu mô tả chi tiết luồng xử lý logic của hệ thống, bao gồm:

- Business process flows
- Algorithm specifications
- Decision logic và conditions
- Data transformations
- State transitions
- Integration flows

### 1.2 Phân Biệt với Các Tài Liệu Khác

| Tài Liệu | Focus | Level |
|----------|-------|-------|
| Module Design | Class/Method structure | Code level |
| **Process Flow** | **Logic flow và decisions** | **Algorithm level** |
| Sequence Diagram | Object interactions | Runtime behavior |
| Screen Design | UI navigation | User experience |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | Business logic flows |
| Mobile Application | ✅ **Bắt buộc** | App logic flows |
| Desktop Application | ✅ **Bắt buộc** | Processing logic |
| Batch Processing | ✅ **Bắt buộc** | Data processing flows |
| API/Microservices | ✅ **Bắt buộc** | Service logic |
| Embedded System | ✅ **Bắt buộc** | Control logic |
| All Software Types | ✅ **Bắt buộc** | Core documentation |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Identify key business processes
    ↓
Step 2: Break down into sub-processes
    ↓
Step 3: Define inputs và outputs cho mỗi process
    ↓
Step 4: Define decision points và conditions
    ↓
Step 5: Vẽ Activity Diagrams
    ↓
Step 6: Document algorithms (pseudo-code)
    ↓
Step 7: Define state transitions (nếu có)
    ↓
Step 8: Verify với business requirements
```

### 2.2 Best Practices

#### 2.2.1 Flow Diagram Guidelines

| Guideline | Mô Tả |
|-----------|-------|
| **Top-to-Bottom** | Main flow đi từ trên xuống |
| **Left-to-Right** | Alternative paths đi từ trái sang |
| **Single Entry/Exit** | Mỗi process có 1 entry, 1 exit |
| **Numbered Steps** | Đánh số các steps |
| **Clear Decisions** | Điều kiện rõ ràng tại decision points |

#### 2.2.2 Complexity Management

- Break down complex processes into sub-processes
- Use hierarchical decomposition
- Keep individual diagrams manageable (< 15 steps)

#### 2.2.3 Documentation Level

| Complexity | Documentation |
|------------|---------------|
| Simple (< 5 steps) | Flowchart only |
| Medium (5-10 steps) | Flowchart + brief description |
| Complex (> 10 steps) | Flowchart + detailed pseudo-code |

### 2.3 Nguyên Tắc Quan Trọng

1. **Business-Oriented**
   - Focus on business logic, không phải technical details
   - Dùng business terminology

2. **Completeness**
   - Cover tất cả paths (happy path + error paths)
   - Document edge cases

3. **Traceability**
   - Link to requirements
   - Link to module design

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Process List | 処理一覧 | ✅ | Danh sách tất cả processes |
| 2 | Process Hierarchy | 処理階層 | ✅ | Process decomposition |
| 3 | Activity Diagrams | アクティビティ図 | ✅ | Flow diagrams |
| 4 | Process Specifications | 処理仕様 | ✅ | Chi tiết từng process |
| 5 | Decision Tables | 判定表 | ⚠️ | Complex decision logic |
| 6 | Algorithm Specs | アルゴリズム仕様 | ⚠️ | Pseudo-code |
| 7 | State Diagrams | 状態遷移図 | ⚠️ | State machines |
| 8 | Data Flow | データフロー | ⚠️ | Data transformation |

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Process Overview | Mô tả tổng quan process | Prose |
| Pre-conditions | Điều kiện trước khi chạy | Bullet points |
| Post-conditions | Kết quả sau khi chạy | Bullet points |
| Business Rules | Quy tắc nghiệp vụ | Numbered list |

### 4.2 Diagram Sections

#### 4.2.1 Activity Diagram (UML)

**Mục đích**: Hiển thị processing flow với decisions

**PlantUML Example**:
```plantuml
@startuml
start

:Receive Order Request;

:Validate Order Data;

if (Data Valid?) then (yes)
    :Check Customer Credit;

    if (Credit OK?) then (yes)
        :Check Inventory;

        if (Stock Available?) then (yes)
            :Reserve Inventory;
            :Calculate Total;
            :Create Order;
            :Process Payment;

            if (Payment Success?) then (yes)
                :Confirm Order;
                :Send Confirmation Email;
                #palegreen:Order Created Successfully;
            else (no)
                :Release Reserved Inventory;
                #pink:Return Payment Failed Error;
            endif

        else (no)
            #pink:Return Out of Stock Error;
        endif

    else (no)
        #pink:Return Credit Limit Exceeded Error;
    endif

else (no)
    #pink:Return Validation Error;
endif

stop

@enduml
```

**Elements cần có**:
- Start/End nodes
- Actions (rectangles)
- Decisions (diamonds) với conditions
- Fork/Join (parallel processing)
- Swimlanes (nếu multi-actor)
- Notes cho clarification

#### 4.2.2 Activity Diagram với Swimlanes

**Mục đích**: Hiển thị responsibilities của multiple actors

**PlantUML Example**:
```plantuml
@startuml

|Customer|
start
:Submit Order;

|System|
:Validate Order;

if (Valid?) then (yes)
    |Inventory Service|
    :Check Stock;

    if (Available?) then (yes)
        :Reserve Stock;

        |Payment Service|
        :Process Payment;

        if (Success?) then (yes)
            |Order Service|
            :Create Order Record;

            |Notification Service|
            :Send Confirmation;

            |Customer|
            :Receive Confirmation;
            stop
        else (no)
            |Inventory Service|
            :Release Stock;

            |Customer|
            :Show Payment Error;
            stop
        endif
    else (no)
        |Customer|
        :Show Out of Stock;
        stop
    endif
else (no)
    |Customer|
    :Show Validation Error;
    stop
endif

@enduml
```

#### 4.2.3 State Machine Diagram

**Mục đích**: Hiển thị entity state transitions

**PlantUML Example**:
```plantuml
@startuml
skinparam state {
    BackgroundColor LightBlue
    BorderColor DarkBlue
}

[*] --> Draft : Create

Draft --> Pending : Submit
Draft --> Cancelled : Cancel

Pending --> Approved : Approve
Pending --> Rejected : Reject
Pending --> Draft : Return for Edit

Approved --> Processing : Start Processing
Approved --> Cancelled : Cancel

Processing --> Completed : Complete
Processing --> Failed : Error

Completed --> [*]
Failed --> Processing : Retry
Failed --> Cancelled : Give Up
Cancelled --> [*]
Rejected --> [*]

@enduml
```

#### 4.2.4 Flowchart (Classic)

**Mục đích**: Simple process flow

```
┌─────────────────────┐
│      Start          │
└──────────┬──────────┘
           ▼
┌─────────────────────┐
│  Receive Input      │
└──────────┬──────────┘
           ▼
      ┌────────────┐
     ╱  Valid?      ╲
    ╱                ╲
   ▼ Yes          No ▼
┌──────────┐    ┌──────────┐
│ Process  │    │ Return   │
│ Data     │    │ Error    │
└────┬─────┘    └──────────┘
     ▼
┌─────────────────────┐
│  Save Result        │
└──────────┬──────────┘
           ▼
┌─────────────────────┐
│      End            │
└─────────────────────┘
```

### 4.3 Table Sections

#### 4.3.1 Process List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Process ID | String | Mã định danh (PRC-XXX) |
| Process Name | String | Tên process |
| Description | Text | Mô tả mục đích |
| Type | Enum | Business / System / Integration |
| Trigger | String | Điều kiện kích hoạt |
| Related Requirements | List | Requirements |

**Example**:

| ID | Name | Description | Type | Trigger | Requirements |
|----|------|-------------|------|---------|--------------|
| PRC-001 | Order Creation | Create new order from cart | Business | User action | REQ-010 |
| PRC-002 | Payment Processing | Process payment for order | Business | PRC-001 | REQ-011 |
| PRC-003 | Inventory Update | Update stock after order | System | PRC-001 | REQ-020 |
| PRC-004 | Order Cancellation | Cancel existing order | Business | User action | REQ-015 |
| PRC-005 | Refund Processing | Process refund for cancelled order | Business | PRC-004 | REQ-016 |

#### 4.3.2 Process Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Item | String | Specification item |
| Value | Text | Description |

**Example - PRC-001: Order Creation**:

| Item | Value |
|------|-------|
| **Process ID** | PRC-001 |
| **Process Name** | Order Creation |
| **Description** | Creates a new order from customer's shopping cart |
| **Trigger** | Customer clicks "Place Order" button |
| **Pre-conditions** | - Customer is authenticated<br>- Cart is not empty<br>- All products are available |
| **Post-conditions** | - Order record created<br>- Inventory reserved<br>- Payment processed<br>- Confirmation sent |
| **Input** | Cart data, Customer ID, Payment info |
| **Output** | Order ID, Order confirmation |
| **Business Rules** | - BR-001: Minimum order amount is ¥500<br>- BR-002: Maximum 100 items per order |

#### 4.3.3 Decision Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Condition | String | Decision condition |
| Rule 1..N | String | Rule values |
| Action | String | Resulting action |

**Example - Discount Calculation**:

| Conditions | Rule 1 | Rule 2 | Rule 3 | Rule 4 | Rule 5 |
|------------|--------|--------|--------|--------|--------|
| Customer Type = Premium | Y | Y | N | N | N |
| Order Amount >= ¥10,000 | Y | N | Y | Y | N |
| Is Campaign Period | - | - | Y | N | - |
| **Actions** | | | | | |
| Apply 15% discount | X | | | | |
| Apply 10% discount | | X | X | | |
| Apply 5% discount | | | | X | |
| No discount | | | | | X |

#### 4.3.4 Algorithm Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Step | Number | Step number |
| Action | Text | Processing action |
| Condition | Text | Condition (if any) |
| Next Step | String | Next step(s) |

**Example - Calculate Order Total**:

| Step | Action | Condition | Next |
|------|--------|-----------|------|
| 1 | Initialize total = 0 | - | 2 |
| 2 | Get next item from cart | - | 3 |
| 3 | Check if more items | Has items? | Yes→4, No→7 |
| 4 | Calculate item subtotal = price × quantity | - | 5 |
| 5 | Add subtotal to total | - | 6 |
| 6 | Get next item | - | 3 |
| 7 | Apply discount based on rules | - | 8 |
| 8 | Calculate tax = total × tax_rate | - | 9 |
| 9 | Calculate final = total + tax | - | 10 |
| 10 | Return final total | - | END |

**Pseudo-code**:
```
FUNCTION calculateOrderTotal(cart, customer)
BEGIN
    // Step 1-6: Calculate subtotal
    subtotal = 0
    FOR EACH item IN cart.items DO
        itemTotal = item.price * item.quantity
        subtotal = subtotal + itemTotal
    END FOR

    // Step 7: Apply discount
    discount = calculateDiscount(subtotal, customer)
    discountedTotal = subtotal - discount

    // Step 8-9: Calculate tax
    tax = discountedTotal * TAX_RATE
    finalTotal = discountedTotal + tax

    // Step 10: Return
    RETURN {
        subtotal: subtotal,
        discount: discount,
        tax: tax,
        total: finalTotal
    }
END
```

#### 4.3.5 State Transition Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Current State | String | Trạng thái hiện tại |
| Event/Trigger | String | Sự kiện kích hoạt |
| Condition | String | Điều kiện (guard) |
| Action | String | Action thực hiện |
| Next State | String | Trạng thái tiếp theo |

**Example - Order Status Transitions**:

| Current | Event | Condition | Action | Next |
|---------|-------|-----------|--------|------|
| PENDING | Payment received | - | Reserve inventory | CONFIRMED |
| PENDING | Payment failed | - | Log failure | PAYMENT_FAILED |
| PENDING | 24h timeout | - | Release cart | EXPIRED |
| CONFIRMED | Ship order | All items picked | Generate shipping label | SHIPPED |
| CONFIRMED | Cancel | Before shipping | Release inventory, refund | CANCELLED |
| SHIPPED | Delivered | Delivery confirmed | - | DELIVERED |
| SHIPPED | Delivery failed | 3 attempts | Return to warehouse | RETURN_PENDING |
| DELIVERED | Return request | Within 30 days | Create return | RETURN_PENDING |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Process Flow - [Process Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-PRC-XXX |
| Process ID | PRC-XXX |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Process Description
[What this process does]

### 1.2 Trigger
[What initiates this process]

### 1.3 Actors
[Who/what is involved]

## 2. Pre-conditions
- [Condition 1]
- [Condition 2]

## 3. Post-conditions
- [Result 1]
- [Result 2]

## 4. Business Rules
| Rule ID | Description |
|---------|-------------|
| BR-001 | [Rule] |

## 5. Process Flow

### 5.1 Activity Diagram
[PlantUML Activity Diagram]

### 5.2 Flow Description
| Step | Action | Responsible | Notes |
|------|--------|-------------|-------|
| 1 | ... | ... | ... |

## 6. Detailed Specifications

### 6.1 Decision Points
[Decision tables]

### 6.2 Algorithms
[Pseudo-code]

### 6.3 State Transitions (if applicable)
[State diagram + table]

## 7. Error Handling
[Error scenarios and handling]

## 8. Integration Points
[Systems involved]
```

### 5.2 Ví Dụ Thực Tế: Order Creation Process

```markdown
# Process Flow - Order Creation

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-PRC-001 |
| Process ID | PRC-001 |
| Version | 1.0 |

## 1. Overview

### 1.1 Process Description
This process handles the creation of new orders from customer
shopping carts, including validation, payment processing,
inventory management, and confirmation.

### 1.2 Trigger
Customer clicks "Place Order" button on checkout page.

### 1.3 Actors
- Customer (initiator)
- Order Service
- Inventory Service
- Payment Service
- Notification Service

## 2. Pre-conditions
- Customer is authenticated
- Shopping cart is not empty
- All products in cart are active
- Customer has valid payment method

## 3. Post-conditions
**Success**:
- Order record created with CONFIRMED status
- Inventory reserved for ordered items
- Payment captured
- Confirmation email sent to customer

**Failure**:
- No order created
- No inventory changes
- No payment captured
- Error message shown to customer

## 4. Business Rules
| ID | Rule |
|----|------|
| BR-001 | Minimum order amount: ¥500 |
| BR-002 | Maximum items per order: 100 |
| BR-003 | Orders expire after 30 minutes if payment not completed |

## 5. Process Flow

### 5.1 Activity Diagram

[See PlantUML diagram in section 4.2.1]

### 5.2 Flow Steps

| Step | Action | Service | Failure Handling |
|------|--------|---------|------------------|
| 1 | Validate order data | Order | Return validation error |
| 2 | Check customer credit | Customer | Return credit error |
| 3 | Check inventory | Inventory | Return stock error |
| 4 | Reserve inventory | Inventory | Retry 3x, then fail |
| 5 | Calculate total | Order | - |
| 6 | Process payment | Payment | Release inventory, return error |
| 7 | Create order | Order | Retry, refund if fail |
| 8 | Send confirmation | Notification | Log error, continue |

## 6. Algorithms

### 6.1 Calculate Total

```
FUNCTION calculateTotal(cart)
    subtotal = SUM(item.price * item.quantity)
    discount = getDiscount(cart.customerId, subtotal)
    tax = (subtotal - discount) * 0.10
    total = subtotal - discount + tax
    RETURN total
END
```
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | All key processes identified? | ☐ |
| 2 | Activity diagrams for all processes? | ☐ |
| 3 | All decision points documented? | ☐ |
| 4 | Error paths covered? | ☐ |
| 5 | State transitions documented? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | Diagrams are clear and readable? | ☐ |
| 2 | Business rules documented? | ☐ |
| 3 | Traceable to requirements? | ☐ |
| 4 | Consistent with module design? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
