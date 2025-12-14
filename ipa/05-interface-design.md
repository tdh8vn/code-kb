# Interface Design - インターフェース設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Interface Design (インターフェース設計)** là tài liệu thiết kế chi tiết về các điểm giao tiếp với external systems, bao gồm:

- REST/GraphQL API specifications
- External system integrations
- File import/export formats
- Message queue contracts
- WebSocket protocols
- Authentication/Authorization specs

### 1.2 Các Loại Interface

| Loại | Mô Tả | Ví Dụ |
|------|-------|-------|
| **API Endpoints** | REST/GraphQL APIs | `POST /api/orders` |
| **External Integration** | 3rd party systems | Payment gateway, Email service |
| **File Interface** | Data import/export | CSV import, PDF export |
| **Message Queue** | Async communication | Order created event |
| **WebSocket** | Real-time communication | Notification push |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | Frontend-Backend APIs |
| Mobile Application | ✅ **Bắt buộc** | Mobile-Server APIs |
| Desktop Application | ⚠️ **Tùy chọn** | Nếu có server communication |
| Batch Processing | ✅ **Bắt buộc** | File interfaces, system integration |
| API/Microservices | ✅ **Bắt buộc** | Service-to-service APIs |
| Embedded System | ✅ **Bắt buộc** | Hardware-software protocols |
| Standalone App | ❌ **Không áp dụng** | Không có external interface |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Identify all interfaces từ System Overview
    ↓
Step 2: Categorize interfaces (API, File, MQ, etc.)
    ↓
Step 3: Define API endpoints (URL, method, params)
    ↓
Step 4: Define request/response schemas
    ↓
Step 5: Define error responses
    ↓
Step 6: Define authentication requirements
    ↓
Step 7: Define file formats (if any)
    ↓
Step 8: Document external system contracts
    ↓
Step 9: Create sequence diagrams for complex flows
```

### 2.2 Best Practices

#### 2.2.1 REST API Design

| Principle | Good | Bad |
|-----------|------|-----|
| Resource naming | `/orders/{id}` | `/getOrder?id=1` |
| HTTP methods | `GET /orders` | `POST /getOrders` |
| Versioning | `/api/v1/orders` | `/orders-v1` |
| Status codes | `201 Created` | `200` for everything |
| Pagination | `?page=1&limit=20` | Return all data |

#### 2.2.2 API Security

- Always use HTTPS
- JWT/OAuth2 for authentication
- Rate limiting
- Input validation
- Proper CORS configuration

#### 2.2.3 Documentation Standards

- OpenAPI/Swagger for REST APIs
- AsyncAPI for message queues
- JSON Schema for data validation

### 2.3 Nguyên Tắc Quan Trọng

1. **Contract First**
   - Define API spec before implementation
   - Use OpenAPI/Swagger

2. **Backward Compatibility**
   - Version APIs appropriately
   - Deprecation strategy

3. **Error Handling**
   - Consistent error format
   - Meaningful error codes

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Interface List | インターフェース一覧 | ✅ | Danh sách tất cả interfaces |
| 2 | API Specifications | API仕様 | ✅ | REST/GraphQL specs |
| 3 | Request/Response Schema | リクエスト/レスポンス | ✅ | Data schemas |
| 4 | Error Codes | エラーコード | ✅ | Error code catalog |
| 5 | Authentication | 認証仕様 | ✅ | Auth mechanism |
| 6 | External System Integration | 外部システム連携 | ⚠️ | 3rd party contracts |
| 7 | File Interface | ファイルI/F | ⚠️ | Import/export formats |
| 8 | Message Queue | メッセージキュー | ⚠️ | Event contracts |
| 9 | WebSocket | WebSocket | ⚠️ | Real-time specs |
| 10 | Sequence Diagrams | シーケンス図 | ⚠️ | Complex flows |

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Overview | Interface landscape | Prose |
| Base URL | API base URL | Code block |
| Authentication | Auth mechanism | Prose + code |
| Common Headers | Standard headers | Table |
| Error Format | Error response structure | JSON example |

### 4.2 Diagram Sections

#### 4.2.1 System Context Diagram

**Mục đích**: Hiển thị các external interfaces

**PlantUML Example**:
```plantuml
@startuml
!include https://raw.githubusercontent.com/plantuml-stdlib/C4-PlantUML/master/C4_Context.puml

Person(customer, "Customer", "Web/Mobile user")
System(ecommerce, "E-Commerce System", "Main application")

System_Ext(payment, "Payment Gateway", "Stripe/PayPal")
System_Ext(email, "Email Service", "SendGrid")
System_Ext(sms, "SMS Service", "Twilio")
System_Ext(erp, "ERP System", "SAP")

Rel(customer, ecommerce, "Uses", "HTTPS")
Rel(ecommerce, payment, "Processes payments", "REST API")
Rel(ecommerce, email, "Sends emails", "REST API")
Rel(ecommerce, sms, "Sends SMS", "REST API")
Rel_Back(erp, ecommerce, "Syncs orders", "File/SFTP")

@enduml
```

#### 4.2.2 Sequence Diagram cho Complex Flows

**PlantUML Example**:
```plantuml
@startuml
actor Client
participant "API Gateway" as GW
participant "Auth Service" as Auth
participant "Order Service" as Order
participant "Payment Gateway" as Payment
database "Database" as DB

Client -> GW: POST /api/orders
GW -> Auth: Validate JWT
Auth --> GW: Valid

GW -> Order: createOrder(data)
activate Order

Order -> DB: Begin Transaction
Order -> DB: INSERT order
Order -> DB: INSERT order_items

Order -> Payment: POST /charges
activate Payment
Payment --> Order: PaymentResult
deactivate Payment

alt payment success
    Order -> DB: UPDATE order SET status='CONFIRMED'
    Order -> DB: Commit
    Order --> GW: 201 Created
else payment failed
    Order -> DB: Rollback
    Order --> GW: 402 Payment Required
end

deactivate Order
GW --> Client: Response

@enduml
```

### 4.3 Table Sections

#### 4.3.1 Interface List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Interface ID | String | Mã định danh (IF-XXX) |
| Interface Name | String | Tên interface |
| Type | Enum | API / File / MQ / WebSocket / External |
| Direction | Enum | Inbound / Outbound / Bidirectional |
| Protocol | String | HTTP, SFTP, AMQP, etc. |
| Auth Method | String | JWT, API Key, OAuth, None |
| Owner | String | Team chịu trách nhiệm |

**Example**:

| ID | Name | Type | Direction | Protocol | Auth | Owner |
|----|------|------|-----------|----------|------|-------|
| IF-001 | Customer API | API | Inbound | HTTPS | JWT | Backend Team |
| IF-002 | Admin API | API | Inbound | HTTPS | JWT | Backend Team |
| IF-003 | Payment Integration | External | Outbound | HTTPS | API Key | Integration Team |
| IF-004 | Order Export | File | Outbound | SFTP | SSH Key | Integration Team |
| IF-005 | Notification Events | MQ | Internal | AMQP | None | Platform Team |

#### 4.3.2 API Endpoint Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Endpoint ID | String | Mã endpoint |
| Method | Enum | GET / POST / PUT / PATCH / DELETE |
| Path | String | URL path |
| Description | Text | Mô tả API |
| Auth Required | Boolean | Cần authentication? |
| Request Body | String | Schema reference |
| Response | String | Schema reference |
| Status Codes | List | Possible responses |

**Example - Order APIs**:

| ID | Method | Path | Description | Auth | Request | Response |
|----|--------|------|-------------|------|---------|----------|
| API-010 | GET | /api/v1/orders | List orders | Yes | - | OrderListResponse |
| API-011 | POST | /api/v1/orders | Create order | Yes | CreateOrderRequest | OrderResponse |
| API-012 | GET | /api/v1/orders/{id} | Get order detail | Yes | - | OrderResponse |
| API-013 | PUT | /api/v1/orders/{id} | Update order | Yes | UpdateOrderRequest | OrderResponse |
| API-014 | DELETE | /api/v1/orders/{id} | Cancel order | Yes | - | - |
| API-015 | GET | /api/v1/orders/{id}/items | Get order items | Yes | - | OrderItemListResponse |

#### 4.3.3 Request Schema Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Field Name | String | Tên field |
| Type | String | Data type |
| Required | Boolean | Bắt buộc? |
| Min/Max | String | Constraints |
| Format | String | Định dạng |
| Description | Text | Mô tả |
| Example | String | Giá trị mẫu |

**Example - CreateOrderRequest**:

| Field | Type | Required | Constraints | Format | Description | Example |
|-------|------|----------|-------------|--------|-------------|---------|
| customer_id | string | Yes | - | UUID | Customer ID | "550e8400-e29b-..." |
| items | array | Yes | min: 1 | - | Order items | - |
| items[].product_id | string | Yes | - | UUID | Product ID | "123e4567-e89b-..." |
| items[].quantity | integer | Yes | min: 1, max: 9999 | - | Quantity | 2 |
| shipping_address | object | Yes | - | - | Shipping address | - |
| shipping_address.street | string | Yes | max: 255 | - | Street address | "123 Main St" |
| shipping_address.city | string | Yes | max: 100 | - | City | "Tokyo" |
| shipping_address.postal_code | string | Yes | - | Postal code | "123-4567" |
| notes | string | No | max: 500 | - | Order notes | "Please..." |

**JSON Example**:
```json
{
  "customer_id": "550e8400-e29b-41d4-a716-446655440000",
  "items": [
    {
      "product_id": "123e4567-e89b-12d3-a456-426614174000",
      "quantity": 2
    }
  ],
  "shipping_address": {
    "street": "1-2-3 Shibuya",
    "city": "Tokyo",
    "postal_code": "150-0001"
  },
  "notes": "Please deliver in the morning"
}
```

#### 4.3.4 Response Schema Table

**Example - OrderResponse**:

| Field | Type | Description | Example |
|-------|------|-------------|---------|
| id | string | Order ID | "ord_123..." |
| order_number | string | Order number | "ORD-2025-0001" |
| status | string | Order status | "CONFIRMED" |
| customer | object | Customer info | - |
| customer.id | string | Customer ID | "cus_123..." |
| customer.name | string | Customer name | "Tanaka Taro" |
| items | array | Order items | - |
| items[].product_id | string | Product ID | "prod_123..." |
| items[].product_name | string | Product name | "Widget A" |
| items[].quantity | integer | Quantity | 2 |
| items[].unit_price | number | Unit price | 1000.00 |
| items[].subtotal | number | Subtotal | 2000.00 |
| total_amount | number | Total amount | 2200.00 |
| tax_amount | number | Tax amount | 200.00 |
| currency | string | Currency code | "JPY" |
| created_at | string | Created timestamp | "2025-01-20T10:30:00Z" |

**JSON Example**:
```json
{
  "id": "ord_550e8400e29b41d4",
  "order_number": "ORD-2025-0001",
  "status": "CONFIRMED",
  "customer": {
    "id": "cus_123e4567e89b12d3",
    "name": "Tanaka Taro"
  },
  "items": [
    {
      "product_id": "prod_abc123",
      "product_name": "Widget A",
      "quantity": 2,
      "unit_price": 1000.00,
      "subtotal": 2000.00
    }
  ],
  "total_amount": 2200.00,
  "tax_amount": 200.00,
  "currency": "JPY",
  "created_at": "2025-01-20T10:30:00Z"
}
```

#### 4.3.5 Error Response Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| HTTP Status | Number | HTTP status code |
| Error Code | String | Application error code |
| Message | Text | Error message |
| When | Text | Khi nào xảy ra |

**Example**:

| HTTP | Code | Message | When |
|------|------|---------|------|
| 400 | VALIDATION_ERROR | Validation failed | Invalid input data |
| 400 | INVALID_QUANTITY | Quantity must be positive | quantity <= 0 |
| 401 | UNAUTHORIZED | Authentication required | No/invalid token |
| 403 | FORBIDDEN | Access denied | Insufficient permissions |
| 404 | ORDER_NOT_FOUND | Order not found | Order ID doesn't exist |
| 404 | PRODUCT_NOT_FOUND | Product not found | Product ID doesn't exist |
| 409 | DUPLICATE_ORDER | Order already exists | Duplicate order number |
| 422 | INSUFFICIENT_STOCK | Insufficient stock | Not enough inventory |
| 500 | INTERNAL_ERROR | Internal server error | Unexpected error |

**Error Response Format**:
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Validation failed",
    "details": [
      {
        "field": "items[0].quantity",
        "message": "Quantity must be positive"
      }
    ]
  },
  "request_id": "req_abc123",
  "timestamp": "2025-01-20T10:30:00Z"
}
```

#### 4.3.6 File Interface Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| File ID | String | Mã file interface |
| File Name Pattern | String | Naming pattern |
| Format | Enum | CSV / JSON / XML / Excel |
| Direction | Enum | Import / Export |
| Encoding | String | Character encoding |
| Delimiter | String | Field delimiter |
| Schedule | String | Frequency |
| Transfer Method | String | SFTP, S3, etc. |

**Example**:

| ID | Name Pattern | Format | Direction | Encoding | Schedule | Transfer |
|----|--------------|--------|-----------|----------|----------|----------|
| FILE-001 | orders_YYYYMMDD.csv | CSV | Export | UTF-8 | Daily 6:00 | SFTP |
| FILE-002 | products_import.csv | CSV | Import | Shift_JIS | On-demand | Upload |
| FILE-003 | invoice_ORDER_ID.pdf | PDF | Export | - | On-demand | S3 |

**CSV Column Definition Example - orders_YYYYMMDD.csv**:

| # | Column | Type | Required | Format | Description |
|---|--------|------|----------|--------|-------------|
| 1 | order_number | String | Yes | - | Order number |
| 2 | order_date | Date | Yes | YYYY-MM-DD | Order date |
| 3 | customer_name | String | Yes | - | Customer name |
| 4 | customer_email | String | Yes | - | Customer email |
| 5 | total_amount | Number | Yes | Decimal | Total amount |
| 6 | status | String | Yes | - | Order status |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Interface Design - [System Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-IF-001 |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Interface Landscape
[System context diagram]

### 1.2 Base URL
- Production: `https://api.example.com/v1`
- Staging: `https://api-stg.example.com/v1`

### 1.3 Authentication
[Auth mechanism description]

## 2. Interface List
[Interface list table]

## 3. API Specifications

### 3.1 Common Elements
#### Headers
| Header | Required | Description |
|--------|----------|-------------|
| Authorization | Yes | Bearer {token} |
| Content-Type | Yes | application/json |
| X-Request-ID | No | Request tracking ID |

#### Error Format
[Error response structure]

### 3.2 [Resource 1] APIs

#### [API-001] List Resources
**Endpoint**: `GET /api/v1/resources`

**Parameters**:
| Name | In | Type | Required | Description |
|------|-----|------|----------|-------------|
| page | query | integer | No | Page number |
| limit | query | integer | No | Items per page |

**Response**: `200 OK`
[Response schema]

**Errors**:
[Error codes]

## 4. External Integrations

### 4.1 [External System 1]
[Integration details]

## 5. File Interfaces

### 5.1 [File Interface 1]
[File format specification]

## 6. Message Queue Contracts

### 6.1 [Event 1]
[Event schema]

## Appendix A: OpenAPI Specification
[YAML/JSON spec]
```

### 5.2 OpenAPI Example

```yaml
openapi: 3.0.3
info:
  title: E-Commerce API
  version: 1.0.0
  description: Order management API

servers:
  - url: https://api.example.com/v1
    description: Production

paths:
  /orders:
    get:
      summary: List orders
      operationId: listOrders
      tags: [Orders]
      security:
        - bearerAuth: []
      parameters:
        - name: page
          in: query
          schema:
            type: integer
            default: 1
        - name: limit
          in: query
          schema:
            type: integer
            default: 20
            maximum: 100
      responses:
        '200':
          description: Success
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/OrderListResponse'
        '401':
          $ref: '#/components/responses/Unauthorized'

    post:
      summary: Create order
      operationId: createOrder
      tags: [Orders]
      security:
        - bearerAuth: []
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateOrderRequest'
      responses:
        '201':
          description: Created
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/OrderResponse'
        '400':
          $ref: '#/components/responses/BadRequest'
        '401':
          $ref: '#/components/responses/Unauthorized'

components:
  securitySchemes:
    bearerAuth:
      type: http
      scheme: bearer
      bearerFormat: JWT

  schemas:
    CreateOrderRequest:
      type: object
      required:
        - customer_id
        - items
      properties:
        customer_id:
          type: string
          format: uuid
        items:
          type: array
          minItems: 1
          items:
            $ref: '#/components/schemas/OrderItemInput'

    OrderResponse:
      type: object
      properties:
        id:
          type: string
        order_number:
          type: string
        status:
          type: string
          enum: [PENDING, CONFIRMED, SHIPPED, DELIVERED, CANCELLED]
        total_amount:
          type: number
        created_at:
          type: string
          format: date-time
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | All interfaces listed? | ☐ |
| 2 | All API endpoints documented? | ☐ |
| 3 | All request/response schemas defined? | ☐ |
| 4 | All error codes documented? | ☐ |
| 5 | Authentication specified? | ☐ |
| 6 | External integrations documented? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | REST best practices followed? | ☐ |
| 2 | Consistent naming conventions? | ☐ |
| 3 | Security considerations addressed? | ☐ |
| 4 | OpenAPI spec valid? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
