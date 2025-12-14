# Module Design - モジュール設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Module Design (モジュール設計)** là tài liệu thiết kế chi tiết về cấu trúc code ở mức class và method. Đây là tài liệu quan trọng nhất trong Detail Design vì nó:

- Định nghĩa cấu trúc class, interfaces, và relationships
- Mô tả chi tiết từng method: input, output, logic
- Đủ chi tiết để developer có thể code trực tiếp
- Làm cơ sở cho Unit Test design

### 1.2 Module Design vs Other Designs

| Khía Cạnh | Module Design | Screen Design | Interface Design |
|-----------|---------------|---------------|------------------|
| Focus | Internal logic | UI/UX | External communication |
| Level | Class/Method | Screen/Component | API/Protocol |
| Output | Class diagrams, Pseudo-code | Screen layouts, Transitions | API specs, Data formats |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | Backend services, Frontend components |
| Mobile Application | ✅ **Bắt buộc** | App logic, View models |
| Desktop Application | ✅ **Bắt buộc** | Business logic, UI logic |
| Batch Processing | ✅ **Bắt buộc** | Processing modules, Data handlers |
| API/Microservices | ✅ **Bắt buộc** | Service classes, Controllers |
| Embedded System | ✅ **Bắt buộc** | Device drivers, Control logic |
| Library/SDK | ✅ **Bắt buộc** | Public APIs, Internal utilities |

**Kết luận**: Module Design là bắt buộc cho TẤT CẢ loại phần mềm.

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Xác định modules từ Basic Design
    ↓
Step 2: Break down thành classes/components
    ↓
Step 3: Design class structure (attributes, methods)
    ↓
Step 4: Define relationships (inheritance, composition, dependency)
    ↓
Step 5: Detail method specifications
    ↓
Step 6: Vẽ Class Diagram
    ↓
Step 7: Vẽ Sequence Diagrams cho key flows
    ↓
Step 8: Document exception handling
    ↓
Step 9: Review và verify traceability
```

### 2.2 Best Practices

#### 2.2.1 Class Design Principles

| Nguyên Tắc | Mô Tả | Ví Dụ |
|------------|-------|-------|
| **SRP** | Single Responsibility | Một class chỉ làm một việc |
| **OCP** | Open/Closed | Mở để extend, đóng để modify |
| **LSP** | Liskov Substitution | Subclass có thể thay thế parent |
| **ISP** | Interface Segregation | Interface nhỏ, specific |
| **DIP** | Dependency Inversion | Depend on abstractions |

#### 2.2.2 Method Design Principles

1. **Single Purpose**: Mỗi method làm một việc
2. **Clear Naming**: Tên method phản ánh action
3. **Limited Parameters**: Tối đa 3-4 parameters
4. **Clear Return**: Rõ ràng về return type và conditions

#### 2.2.3 Documentation Level

| Level | Khi Nào | Chi Tiết |
|-------|---------|----------|
| **High** | Complex business logic | Pseudo-code chi tiết |
| **Medium** | Standard CRUD | Method specs + input/output |
| **Low** | Simple utilities | Method signature + brief description |

### 2.3 Nguyên Tắc Quan Trọng

1. **Từ Abstract đến Concrete**
   - Bắt đầu từ interfaces
   - Rồi đến abstract classes
   - Cuối cùng là concrete implementations

2. **Traceable**
   - Mỗi class phải trace về requirement
   - REQ-001 → Module-001 → Class-001

3. **Testable**
   - Design cho dễ unit test
   - Dependency injection ready

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Module Overview | モジュール概要 | ✅ | Tổng quan module |
| 2 | Class List | クラス一覧 | ✅ | Danh sách tất cả classes |
| 3 | Class Diagram | クラス図 | ✅ | UML Class Diagram |
| 4 | Class Specifications | クラス仕様 | ✅ | Chi tiết từng class |
| 5 | Method Specifications | メソッド仕様 | ✅ | Chi tiết từng method |
| 6 | Sequence Diagrams | シーケンス図 | ✅ | Key interaction flows |
| 7 | Constants & Enums | 定数・列挙型 | ✅ | Định nghĩa constants |
| 8 | Exception Handling | 例外処理 | ✅ | Error handling specs |
| 9 | Dependencies | 依存関係 | ⚠️ | External dependencies |
| 10 | Design Patterns Used | デザインパターン | ⚠️ | Patterns applied |

### 3.2 Chi Tiết Từng Component

#### 3.2.1 Module Overview
- Mô tả chức năng tổng quan của module
- Vị trí trong hệ thống
- Dependencies với modules khác

#### 3.2.2 Class List
- Tên class
- Package/namespace
- Responsibility
- Stereotype (Entity, Service, Controller, etc.)

#### 3.2.3 Class Specifications
- Class attributes
- Class methods
- Access modifiers
- Inheritance/Implementation

#### 3.2.4 Method Specifications
- Input parameters
- Return value
- Processing logic (pseudo-code)
- Exceptions thrown

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Module Description | Mô tả chức năng module | Prose, 2-3 paragraphs |
| Design Decisions | Lý do design choices | Bullet points |
| Assumptions | Các giả định | Numbered list |
| Constraints | Các ràng buộc | Numbered list |

### 4.2 Diagram Sections

#### 4.2.1 Class Diagram (UML)

**Mục đích**: Hiển thị cấu trúc class và relationships

**PlantUML Example**:
```plantuml
@startuml
skinparam classAttributeIconSize 0

package "Domain" {
    interface IOrderService {
        +createOrder(cart: Cart): Order
        +getOrder(orderId: String): Order
        +cancelOrder(orderId: String): void
    }

    class OrderService implements IOrderService {
        -orderRepository: IOrderRepository
        -paymentService: IPaymentService
        -notificationService: INotificationService
        --
        +createOrder(cart: Cart): Order
        +getOrder(orderId: String): Order
        +cancelOrder(orderId: String): void
        -validateCart(cart: Cart): void
        -calculateTotal(cart: Cart): Money
    }

    class Order {
        -orderId: String
        -customerId: String
        -items: List<OrderItem>
        -status: OrderStatus
        -totalAmount: Money
        -createdAt: DateTime
        --
        +addItem(item: OrderItem): void
        +removeItem(itemId: String): void
        +calculateTotal(): Money
    }

    class OrderItem {
        -itemId: String
        -productId: String
        -quantity: Integer
        -unitPrice: Money
        --
        +getSubtotal(): Money
    }

    enum OrderStatus {
        PENDING
        CONFIRMED
        SHIPPED
        DELIVERED
        CANCELLED
    }
}

OrderService --> Order : creates
Order --> "*" OrderItem : contains
Order --> OrderStatus : has

@enduml
```

**Elements cần có**:
- Interface (<<interface>>)
- Class với attributes và methods
- Visibility modifiers (+, -, #, ~)
- Relationships (association, composition, inheritance)
- Multiplicity (1, *, 0..1)

#### 4.2.2 Sequence Diagram (UML)

**Mục đích**: Hiển thị interaction flow giữa objects

**PlantUML Example**:
```plantuml
@startuml
actor Customer
participant "OrderController" as OC
participant "OrderService" as OS
participant "PaymentService" as PS
participant "OrderRepository" as OR
database "Database" as DB

Customer -> OC: createOrder(cartId)
activate OC

OC -> OS: createOrder(cart)
activate OS

OS -> OS: validateCart(cart)
OS -> OS: calculateTotal(cart)

OS -> PS: processPayment(amount)
activate PS
PS --> OS: PaymentResult
deactivate PS

alt payment successful
    OS -> OR: save(order)
    activate OR
    OR -> DB: INSERT
    OR --> OS: Order
    deactivate OR
    OS --> OC: Order
else payment failed
    OS --> OC: PaymentException
end

OC --> Customer: OrderResponse

deactivate OS
deactivate OC
@enduml
```

**Elements cần có**:
- Actors
- Participants (objects)
- Messages (sync, async)
- Activation bars
- Alt/Opt/Loop fragments
- Return messages

#### 4.2.3 State Machine Diagram (khi cần)

**Mục đích**: Hiển thị lifecycle của entity

**PlantUML Example**:
```plantuml
@startuml
[*] --> Pending : createOrder()

Pending --> Confirmed : confirmPayment()
Pending --> Cancelled : cancel()

Confirmed --> Shipped : ship()
Confirmed --> Cancelled : cancel()

Shipped --> Delivered : deliver()

Delivered --> [*]
Cancelled --> [*]
@enduml
```

### 4.3 Table Sections

#### 4.3.1 Class List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Class ID | String | Mã định danh (e.g., CLS-001) |
| Class Name | String | Tên class |
| Package | String | Package/namespace |
| Stereotype | Enum | Entity / Service / Controller / Repository / DTO / Utility |
| Responsibility | Text | Mô tả trách nhiệm |
| Related Requirements | List | Requirements được implement |

**Example**:

| Class ID | Class Name | Package | Stereotype | Responsibility | Requirements |
|----------|------------|---------|------------|----------------|--------------|
| CLS-001 | OrderService | com.app.order.service | Service | Xử lý logic order | REQ-010, REQ-011 |
| CLS-002 | Order | com.app.order.domain | Entity | Order domain entity | REQ-010 |
| CLS-003 | OrderController | com.app.order.api | Controller | REST API endpoints | REQ-010 |
| CLS-004 | OrderRepository | com.app.order.repository | Repository | Data access | REQ-010 |

#### 4.3.2 Class Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Attribute/Method | String | Tên |
| Type | String | Data type / Return type |
| Visibility | Enum | public / private / protected / package |
| Description | Text | Mô tả |
| Constraints | Text | Validation, not null, etc. |

**Example - Order Class**:

**Attributes:**

| Name | Type | Visibility | Description | Constraints |
|------|------|------------|-------------|-------------|
| orderId | String | private | Unique identifier | Not null, UUID format |
| customerId | String | private | Customer reference | Not null |
| items | List\<OrderItem\> | private | Order line items | Not empty |
| status | OrderStatus | private | Current status | Not null, default=PENDING |
| totalAmount | Money | private | Total order amount | >= 0 |
| createdAt | DateTime | private | Creation timestamp | Auto-generated |

**Methods:**

| Name | Parameters | Return | Visibility | Description |
|------|------------|--------|------------|-------------|
| addItem | item: OrderItem | void | public | Add item to order |
| removeItem | itemId: String | void | public | Remove item by ID |
| calculateTotal | - | Money | public | Calculate total amount |
| validate | - | void | private | Validate order data |

#### 4.3.3 Method Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Method ID | String | Mã định danh |
| Method Name | String | Tên method |
| Class | String | Class chứa method |
| Parameters | Table | Input parameters |
| Return Type | String | Kiểu trả về |
| Processing Logic | Text | Logic xử lý (pseudo-code) |
| Exceptions | List | Exceptions có thể throw |
| Pre-conditions | Text | Điều kiện trước khi gọi |
| Post-conditions | Text | Kết quả sau khi gọi |

**Example - createOrder Method**:

| Item | Value |
|------|-------|
| **Method ID** | MTD-001 |
| **Method Name** | createOrder |
| **Class** | OrderService |
| **Visibility** | public |

**Parameters:**

| # | Name | Type | Required | Description | Validation |
|---|------|------|----------|-------------|------------|
| 1 | cart | Cart | Yes | Shopping cart | Not null, not empty |

**Return:**
| Type | Description |
|------|-------------|
| Order | Created order entity |

**Processing Logic (Pseudo-code):**
```
FUNCTION createOrder(cart: Cart) -> Order
BEGIN
    // 1. Validate input
    IF cart IS NULL OR cart.items IS EMPTY THEN
        THROW InvalidCartException
    END IF

    // 2. Validate cart items
    FOR EACH item IN cart.items DO
        IF item.quantity <= 0 THEN
            THROW InvalidQuantityException
        END IF
        IF NOT productService.exists(item.productId) THEN
            THROW ProductNotFoundException
        END IF
    END FOR

    // 3. Calculate total
    totalAmount = calculateTotal(cart)

    // 4. Create order entity
    order = NEW Order()
    order.orderId = generateUUID()
    order.customerId = cart.customerId
    order.items = convertToOrderItems(cart.items)
    order.totalAmount = totalAmount
    order.status = OrderStatus.PENDING
    order.createdAt = NOW()

    // 5. Process payment
    paymentResult = paymentService.processPayment(
        customerId = cart.customerId,
        amount = totalAmount
    )

    IF paymentResult.success THEN
        order.status = OrderStatus.CONFIRMED
    ELSE
        THROW PaymentFailedException(paymentResult.errorMessage)
    END IF

    // 6. Save order
    savedOrder = orderRepository.save(order)

    // 7. Send notification
    notificationService.sendOrderConfirmation(savedOrder)

    // 8. Return
    RETURN savedOrder
END
```

**Exceptions:**

| Exception | Condition | Handling |
|-----------|-----------|----------|
| InvalidCartException | Cart is null or empty | Return 400 Bad Request |
| InvalidQuantityException | Quantity <= 0 | Return 400 Bad Request |
| ProductNotFoundException | Product doesn't exist | Return 404 Not Found |
| PaymentFailedException | Payment declined | Return 402 Payment Required |
| DatabaseException | DB error | Return 500, log error |

**Pre-conditions:**
- User is authenticated
- Cart exists and belongs to user

**Post-conditions:**
- Order is created with CONFIRMED status
- Payment is processed
- Confirmation email is sent

#### 4.3.4 Constants & Enums Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Name | String | Tên constant/enum |
| Type | Enum | CONSTANT / ENUM |
| Value | String | Giá trị |
| Description | Text | Mô tả |
| Used By | List | Classes sử dụng |

**Example**:

| Name | Type | Values/Value | Description |
|------|------|--------------|-------------|
| OrderStatus | ENUM | PENDING, CONFIRMED, SHIPPED, DELIVERED, CANCELLED | Order lifecycle states |
| MAX_ITEMS_PER_ORDER | CONSTANT | 100 | Maximum items in one order |
| DEFAULT_CURRENCY | CONSTANT | "JPY" | Default currency code |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Module Design - [Module Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-MOD-XXX |
| Module Name | [Name] |
| Version | 1.0 |
| Author | [Name] |
| Last Updated | YYYY-MM-DD |

## 1. Module Overview

### 1.1 Purpose
[Describe module purpose]

### 1.2 Scope
[Define module boundaries]

### 1.3 Dependencies
[List dependent modules]

## 2. Class Structure

### 2.1 Class Diagram
[PlantUML Class Diagram]

### 2.2 Class List
[Class list table]

## 3. Class Specifications

### 3.1 [ClassName1]
#### Description
[Brief description]

#### Attributes
[Attributes table]

#### Methods
[Methods table]

### 3.2 [ClassName2]
[Repeat for each class]

## 4. Method Specifications

### 4.1 [MethodName1]
[Detailed method spec with pseudo-code]

### 4.2 [MethodName2]
[Repeat for key methods]

## 5. Sequence Diagrams

### 5.1 [Flow Name 1]
[PlantUML Sequence Diagram]

### 5.2 [Flow Name 2]
[Repeat for key flows]

## 6. Constants & Enums
[Constants table]

## 7. Exception Handling
[Exception handling specs]

## Appendix A: Design Patterns Used
[List patterns and rationale]

## Appendix B: Traceability Matrix
[REQ to Class mapping]
```

### 5.2 Ví Dụ Thực Tế: Order Module

```markdown
# Module Design - Order Module

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-MOD-003 |
| Module Name | Order Module |
| Version | 1.0 |
| Author | Yamada Hanako |
| Last Updated | 2025-01-20 |

## 1. Module Overview

### 1.1 Purpose
The Order Module handles all order-related operations including:
- Order creation from shopping cart
- Order status management
- Order history retrieval
- Order cancellation

### 1.2 Scope
- Order entity and lifecycle management
- Integration with Payment Module
- Integration with Notification Module
- Order data persistence

### 1.3 Dependencies
| Module | Dependency Type | Description |
|--------|-----------------|-------------|
| Payment Module | Runtime | Payment processing |
| Notification Module | Runtime | Email notifications |
| Product Module | Runtime | Product validation |
| User Module | Runtime | User authentication |

## 2. Class Structure

### 2.1 Class Diagram

```plantuml
@startuml
package "Order Module" {
    interface IOrderService {
        +createOrder(cart: Cart): Order
        +getOrder(orderId: String): Order
        +getOrdersByCustomer(customerId: String): List<Order>
        +cancelOrder(orderId: String): void
    }

    class OrderService implements IOrderService {
        -orderRepository: IOrderRepository
        -paymentService: IPaymentService
        -notificationService: INotificationService
        -productService: IProductService
    }

    class OrderController {
        -orderService: IOrderService
        +createOrder(request: CreateOrderRequest): ResponseEntity
        +getOrder(orderId: String): ResponseEntity
        +cancelOrder(orderId: String): ResponseEntity
    }

    class Order <<Entity>> {
        -orderId: String
        -customerId: String
        -items: List<OrderItem>
        -status: OrderStatus
        -totalAmount: Money
    }

    class OrderItem <<ValueObject>> {
        -productId: String
        -productName: String
        -quantity: int
        -unitPrice: Money
    }

    interface IOrderRepository {
        +save(order: Order): Order
        +findById(orderId: String): Optional<Order>
        +findByCustomerId(customerId: String): List<Order>
    }

    class OrderRepository implements IOrderRepository
}

OrderController --> IOrderService
OrderService --> IOrderRepository
OrderService --> Order
Order *-- OrderItem
@enduml
```

### 2.2 Class List

| ID | Class | Stereotype | Responsibility |
|----|-------|------------|----------------|
| CLS-301 | OrderController | Controller | REST API endpoints |
| CLS-302 | OrderService | Service | Business logic |
| CLS-303 | Order | Entity | Domain entity |
| CLS-304 | OrderItem | ValueObject | Line item |
| CLS-305 | OrderRepository | Repository | Data access |

## 3. Class Specifications

### 3.1 OrderService

**Description**: Core service handling order business logic.

**Attributes:**

| Name | Type | Visibility | Description |
|------|------|------------|-------------|
| orderRepository | IOrderRepository | private | Data access |
| paymentService | IPaymentService | private | Payment processing |
| notificationService | INotificationService | private | Notifications |

**Methods:**

| Method | Parameters | Return | Description |
|--------|------------|--------|-------------|
| createOrder | cart: Cart | Order | Create new order |
| getOrder | orderId: String | Order | Get order by ID |
| getOrdersByCustomer | customerId: String | List\<Order\> | Get customer orders |
| cancelOrder | orderId: String | void | Cancel order |

## 4. Method Specifications

### 4.1 createOrder

[See detailed specification in section 4.3.3 above]

## 5. Sequence Diagrams

### 5.1 Create Order Flow

[See sequence diagram in section 4.2.2 above]

## 6. Constants & Enums

| Name | Type | Values | Description |
|------|------|--------|-------------|
| OrderStatus | ENUM | PENDING, CONFIRMED, SHIPPED, DELIVERED, CANCELLED | Order states |
| MAX_ITEMS | CONST | 100 | Max items per order |

## 7. Exception Handling

| Exception | HTTP Status | Message |
|-----------|-------------|---------|
| InvalidCartException | 400 | "Cart is invalid" |
| PaymentFailedException | 402 | "Payment failed" |
| OrderNotFoundException | 404 | "Order not found" |
```

---

## 6. Checklist Review

### 6.1 Class Design

| # | Item | ✓ |
|---|------|---|
| 1 | Tất cả classes đã được define? | ☐ |
| 2 | Class diagram hoàn chỉnh? | ☐ |
| 3 | Relationships rõ ràng? | ☐ |
| 4 | SOLID principles applied? | ☐ |

### 6.2 Method Design

| # | Item | ✓ |
|---|------|---|
| 1 | Key methods có pseudo-code? | ☐ |
| 2 | Parameters đầy đủ validation? | ☐ |
| 3 | Exceptions documented? | ☐ |
| 4 | Pre/Post conditions clear? | ☐ |

### 6.3 Traceability

| # | Item | ✓ |
|---|------|---|
| 1 | Traceable to requirements? | ☐ |
| 2 | Consistent with Basic Design? | ☐ |
| 3 | Ready for Unit Test design? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
