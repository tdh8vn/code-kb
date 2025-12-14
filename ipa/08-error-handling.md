# Error Handling - エラー処理設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Error Handling (エラー処理)** là tài liệu thiết kế chi tiết về cách hệ thống xử lý lỗi và exceptions, bao gồm:

- Error classification và error codes
- Exception handling strategies
- Error messages và user feedback
- Logging và monitoring
- Recovery procedures
- Alerting và escalation

### 1.2 Tầm Quan Trọng

| Khía Cạnh | Không có Error Handling | Có Error Handling |
|-----------|-------------------------|-------------------|
| User Experience | Confusing errors | Clear guidance |
| Debugging | Difficult | Easy with logs |
| System Stability | Crashes | Graceful degradation |
| Security | Info leakage | Controlled responses |
| Maintenance | Reactive | Proactive |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | User-facing errors, API errors |
| Mobile Application | ✅ **Bắt buộc** | App errors, network errors |
| Desktop Application | ✅ **Bắt buộc** | Application errors |
| Batch Processing | ✅ **Bắt buộc** | Job failures, data errors |
| API/Microservices | ✅ **Bắt buộc** | Service errors |
| Embedded System | ✅ **Bắt buộc** | Hardware/software errors |
| All Software Types | ✅ **Bắt buộc** | Universal requirement |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Identify error categories
    ↓
Step 2: Define error code structure
    ↓
Step 3: Create error code catalog
    ↓
Step 4: Define error messages (user-facing vs technical)
    ↓
Step 5: Define exception handling strategy per layer
    ↓
Step 6: Define logging standards
    ↓
Step 7: Define recovery procedures
    ↓
Step 8: Define alerting rules
    ↓
Step 9: Review security implications
```

### 2.2 Best Practices

#### 2.2.1 Error Code Design

| Principle | Mô Tả | Example |
|-----------|-------|---------|
| **Unique** | Mỗi error có code riêng | ERR-AUTH-001 |
| **Hierarchical** | Group by category | ERR-{CATEGORY}-{NUMBER} |
| **Stable** | Không thay đổi codes | Codes are permanent |
| **Documented** | Mọi code có description | In error catalog |

#### 2.2.2 Error Message Guidelines

| Guideline | Bad Example | Good Example |
|-----------|-------------|--------------|
| Clear | "Error occurred" | "Your session has expired" |
| Actionable | "Invalid input" | "Email format is invalid. Example: user@example.com" |
| Non-technical | "NullPointerException" | "Unable to process your request" |
| No sensitive info | "User admin not in DB" | "Login failed" |

#### 2.2.3 Logging Standards

- **Always log**: Error code, timestamp, user ID, request ID
- **Never log**: Passwords, tokens, PII, credit card numbers
- **Log levels**: ERROR for failures, WARN for recoverable, INFO for audit

### 2.3 Nguyên Tắc Quan Trọng

1. **Fail Gracefully**
   - Never crash without cleanup
   - Always show user-friendly message

2. **Defense in Depth**
   - Validate at multiple layers
   - Don't trust input from any source

3. **Security First**
   - Never expose system internals
   - Log security events separately

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Error Code Structure | エラーコード体系 | ✅ | Code format definition |
| 2 | Error Code Catalog | エラーコード一覧 | ✅ | Complete error list |
| 3 | Error Messages | エラーメッセージ | ✅ | User/technical messages |
| 4 | Exception Handling | 例外処理方針 | ✅ | Handling strategies |
| 5 | Logging Standards | ログ標準 | ✅ | What/how to log |
| 6 | Recovery Procedures | リカバリ手順 | ✅ | How to recover |
| 7 | Alerting Rules | アラート定義 | ⚠️ | When to alert |
| 8 | Error Response Format | エラーレスポンス | ✅ | API error format |
| 9 | Retry Policies | リトライポリシー | ⚠️ | Retry strategies |
| 10 | Fallback Strategies | フォールバック | ⚠️ | Degradation plans |

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Overview | Error handling philosophy | Prose |
| Principles | Guiding principles | Numbered list |
| Security Considerations | Security aspects | Bullet points |

### 4.2 Diagram Sections

#### 4.2.1 Error Handling Flow Diagram

**PlantUML Example**:
```plantuml
@startuml
start

:Operation Executed;

if (Error Occurred?) then (yes)
    :Identify Error Type;

    switch (Error Category)
    case (Validation)
        :Log at WARN level;
        :Return user-friendly message;
        :HTTP 400;

    case (Authentication)
        :Log at WARN level;
        :Log security event;
        :Return generic auth error;
        :HTTP 401;

    case (Authorization)
        :Log at WARN level;
        :Log security event;
        :Return forbidden message;
        :HTTP 403;

    case (Business Logic)
        :Log at INFO level;
        :Return business error message;
        :HTTP 422;

    case (System Error)
        :Log at ERROR level;
        :Alert operations;
        :Return generic error;
        :HTTP 500;

    case (External Service)
        :Log at ERROR level;
        :Attempt retry;
        if (Retry successful?) then (yes)
            :Continue;
        else (no)
            :Log failure;
            :Return service unavailable;
            :HTTP 503;
        endif
    endswitch

else (no)
    :Return success response;
endif

stop

@enduml
```

#### 4.2.2 Exception Hierarchy Diagram

**PlantUML Example**:
```plantuml
@startuml
class Exception {
}

class ApplicationException {
    +errorCode: String
    +message: String
    +details: Map
}

class ValidationException {
    +fieldErrors: List
}

class AuthenticationException {
}

class AuthorizationException {
}

class BusinessException {
    +businessRule: String
}

class ResourceNotFoundException {
    +resourceType: String
    +resourceId: String
}

class ExternalServiceException {
    +serviceName: String
    +originalError: String
}

class SystemException {
    +cause: Throwable
}

Exception <|-- ApplicationException
ApplicationException <|-- ValidationException
ApplicationException <|-- AuthenticationException
ApplicationException <|-- AuthorizationException
ApplicationException <|-- BusinessException
ApplicationException <|-- ResourceNotFoundException
ApplicationException <|-- ExternalServiceException
ApplicationException <|-- SystemException

@enduml
```

#### 4.2.3 State Diagram for Circuit Breaker

**PlantUML Example**:
```plantuml
@startuml
[*] --> Closed

Closed --> Open : Failure threshold exceeded
Closed --> Closed : Success / Failure below threshold

Open --> HalfOpen : Timeout expired
Open --> Open : Reject requests

HalfOpen --> Closed : Probe request succeeds
HalfOpen --> Open : Probe request fails

@enduml
```

### 4.3 Table Sections

#### 4.3.1 Error Code Structure Table

| Component | Format | Example | Description |
|-----------|--------|---------|-------------|
| Prefix | ERR | ERR | Fixed prefix |
| Category | 3 letters | VAL, AUTH, BIZ | Error category |
| Number | 3 digits | 001, 002 | Sequential number |
| **Full Format** | ERR-{CAT}-{NUM} | ERR-VAL-001 | Complete code |

**Categories**:

| Code | Category | Description |
|------|----------|-------------|
| VAL | Validation | Input validation errors |
| AUTH | Authentication | Login/session errors |
| AUTHZ | Authorization | Permission errors |
| BIZ | Business | Business rule violations |
| RES | Resource | Resource not found |
| EXT | External | External service errors |
| SYS | System | System/infrastructure errors |
| DATA | Data | Data integrity errors |

#### 4.3.2 Error Code Catalog Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Error Code | String | Unique error code |
| Category | String | Error category |
| HTTP Status | Number | HTTP status code |
| Message (JP) | String | User message (Japanese) |
| Message (EN) | String | User message (English) |
| Technical Message | String | Developer message |
| Cause | Text | What causes this error |
| Resolution | Text | How to fix |
| Log Level | Enum | ERROR / WARN / INFO |
| Alert | Boolean | Trigger alert? |

**Example**:

| Code | Category | HTTP | Message (EN) | Technical | Log | Alert |
|------|----------|------|--------------|-----------|-----|-------|
| ERR-VAL-001 | Validation | 400 | This field is required | Field {field} is required but was null | WARN | No |
| ERR-VAL-002 | Validation | 400 | Invalid email format | Email validation failed for: {email} | WARN | No |
| ERR-VAL-003 | Validation | 400 | Value out of range | Value {value} not in range [{min}, {max}] | WARN | No |
| ERR-AUTH-001 | Authentication | 401 | Please log in to continue | JWT token missing or expired | WARN | No |
| ERR-AUTH-002 | Authentication | 401 | Invalid credentials | Login failed for user: {username} | WARN | Yes* |
| ERR-AUTHZ-001 | Authorization | 403 | You don't have permission | User {userId} lacks permission {perm} | WARN | No |
| ERR-BIZ-001 | Business | 422 | Insufficient stock | Product {id} has {available} but requested {qty} | INFO | No |
| ERR-BIZ-002 | Business | 422 | Order minimum not met | Order total {total} below minimum {min} | INFO | No |
| ERR-RES-001 | Resource | 404 | Order not found | Order not found: {orderId} | INFO | No |
| ERR-EXT-001 | External | 503 | Payment service unavailable | Payment gateway timeout after {ms}ms | ERROR | Yes |
| ERR-SYS-001 | System | 500 | An error occurred | Unexpected exception: {message} | ERROR | Yes |
| ERR-SYS-002 | System | 500 | Database error | Database connection failed: {error} | ERROR | Yes |

*Alert if > 10 failures in 5 minutes (brute force detection)

#### 4.3.3 Error Message Template Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Template ID | String | Message template ID |
| Message (JP) | String | Japanese message with placeholders |
| Message (EN) | String | English message with placeholders |
| Placeholders | List | Available placeholders |
| Context | Text | When to use |

**Example**:

| Template ID | Message (EN) | Placeholders | Context |
|-------------|--------------|--------------|---------|
| MSG-REQUIRED | {field} is required | field | Required field validation |
| MSG-MAX-LENGTH | {field} must be {max} characters or less | field, max | Max length validation |
| MSG-MIN-VALUE | {field} must be at least {min} | field, min | Minimum value validation |
| MSG-INVALID-FORMAT | {field} format is invalid | field | Format validation |
| MSG-NOT-FOUND | {resource} not found | resource | Resource not found |
| MSG-CONFLICT | {resource} already exists | resource | Duplicate resource |
| MSG-EXPIRED | Your {item} has expired | item | Expiration error |

#### 4.3.4 Exception Handling Strategy Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Layer | String | Application layer |
| Exception Type | String | Exception class |
| Handling Strategy | Text | How to handle |
| Propagate | Boolean | Pass to upper layer? |
| Response | String | What to return |

**Example**:

| Layer | Exception Type | Handling | Propagate | Response |
|-------|----------------|----------|-----------|----------|
| Controller | ValidationException | Catch, format response | No | 400 + error details |
| Controller | AuthenticationException | Catch, log security | No | 401 + generic message |
| Controller | BusinessException | Catch, format response | No | 422 + business error |
| Controller | Exception (catch-all) | Catch, log, alert | No | 500 + generic message |
| Service | ResourceNotFoundException | Throw | Yes | - |
| Service | BusinessException | Throw | Yes | - |
| Service | DataAccessException | Wrap in SystemException | Yes | - |
| Repository | SQLException | Wrap in DataAccessException | Yes | - |
| External Client | TimeoutException | Retry, then throw | Yes | - |
| External Client | ConnectionException | Use circuit breaker | Yes | - |

#### 4.3.5 Logging Standards Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Log Level | Enum | ERROR / WARN / INFO / DEBUG |
| When to Use | Text | Conditions |
| Required Fields | List | Mandatory log fields |
| Example | Text | Log example |

**Example**:

| Level | When to Use | Required Fields | Example |
|-------|-------------|-----------------|---------|
| ERROR | System failures, unrecoverable errors | timestamp, errorCode, message, stackTrace, requestId, userId | `2025-01-20 10:30:00 ERROR [req-123] ERR-SYS-001 Database connection failed userId=456 stack=...` |
| WARN | Recoverable errors, validation failures | timestamp, errorCode, message, requestId, userId | `2025-01-20 10:30:00 WARN [req-123] ERR-VAL-001 Validation failed: email format invalid userId=456` |
| INFO | Business events, successful operations | timestamp, event, requestId, userId | `2025-01-20 10:30:00 INFO [req-123] Order created orderId=789 userId=456` |
| DEBUG | Development troubleshooting | timestamp, message, data | `2025-01-20 10:30:00 DEBUG Processing item: {id: 123, qty: 5}` |

**Fields NEVER to log**:
- Passwords
- Access tokens
- Credit card numbers
- Social security numbers
- Personal health information

#### 4.3.6 Retry Policy Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Error Type | String | Type of error |
| Retryable | Boolean | Should retry? |
| Max Retries | Number | Maximum attempts |
| Backoff | String | Backoff strategy |
| Timeout | Number | Timeout per attempt |

**Example**:

| Error Type | Retryable | Max Retries | Backoff | Timeout |
|------------|-----------|-------------|---------|---------|
| Network Timeout | Yes | 3 | Exponential (1s, 2s, 4s) | 30s |
| Connection Refused | Yes | 3 | Exponential (2s, 4s, 8s) | 60s |
| Rate Limited (429) | Yes | 3 | Use Retry-After header | - |
| Bad Request (400) | No | 0 | - | - |
| Not Found (404) | No | 0 | - | - |
| Internal Error (500) | Yes | 2 | Fixed (5s) | 30s |
| Database Deadlock | Yes | 3 | Random (100-500ms) | - |

#### 4.3.7 Alert Rules Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Alert ID | String | Alert identifier |
| Condition | Text | Trigger condition |
| Severity | Enum | Critical / Warning / Info |
| Channel | String | Notification channel |
| Recipients | List | Who to notify |
| Runbook | String | Link to remediation steps |

**Example**:

| Alert ID | Condition | Severity | Channel | Recipients |
|----------|-----------|----------|---------|------------|
| ALT-001 | ERR-SYS-* count > 10/min | Critical | PagerDuty | on-call |
| ALT-002 | ERR-EXT-001 count > 5/min | Critical | PagerDuty | on-call |
| ALT-003 | ERR-AUTH-002 count > 10/5min | Warning | Slack | security-team |
| ALT-004 | Error rate > 5% | Warning | Slack | dev-team |
| ALT-005 | API latency P99 > 2s | Warning | Slack | dev-team |
| ALT-006 | Database connection pool exhausted | Critical | PagerDuty | on-call, dba |

#### 4.3.8 Error Response Format

**Standard Error Response Schema**:

```json
{
  "error": {
    "code": "ERR-VAL-001",
    "message": "Validation failed",
    "details": [
      {
        "field": "email",
        "message": "Invalid email format",
        "rejectedValue": "invalid-email"
      }
    ]
  },
  "meta": {
    "requestId": "req-abc123",
    "timestamp": "2025-01-20T10:30:00Z"
  }
}
```

**Schema Definition**:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| error | object | Yes | Error information |
| error.code | string | Yes | Error code |
| error.message | string | Yes | User-friendly message |
| error.details | array | No | Additional details |
| error.details[].field | string | No | Field name (for validation) |
| error.details[].message | string | No | Field-specific message |
| error.details[].rejectedValue | any | No | The invalid value |
| meta | object | Yes | Metadata |
| meta.requestId | string | Yes | Request tracking ID |
| meta.timestamp | string | Yes | ISO 8601 timestamp |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Error Handling - [System Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-ERR-001 |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Error Handling Philosophy
[Guiding principles]

### 1.2 Security Considerations
[Security aspects]

## 2. Error Code System

### 2.1 Code Structure
[Code format definition]

### 2.2 Categories
[Error categories]

## 3. Error Code Catalog
[Complete error catalog table]

## 4. Error Messages
[Message templates]

## 5. Exception Handling

### 5.1 Exception Hierarchy
[Exception class diagram]

### 5.2 Handling Strategy per Layer
[Strategy table]

## 6. Logging

### 6.1 Logging Standards
[Log level definitions]

### 6.2 Log Format
[Log format specification]

## 7. Recovery & Retry

### 7.1 Retry Policies
[Retry policy table]

### 7.2 Circuit Breaker Configuration
[Circuit breaker settings]

### 7.3 Fallback Strategies
[Degradation plans]

## 8. Alerting

### 8.1 Alert Rules
[Alert configuration]

### 8.2 Escalation Matrix
[Who to contact when]

## 9. API Error Response

### 9.1 Response Format
[JSON schema]

### 9.2 HTTP Status Code Mapping
[Status code usage]

## Appendix A: Error Code Quick Reference
[Quick lookup table]
```

### 5.2 Ví Dụ Thực Tế

```markdown
# Error Handling - E-Commerce Platform

## 1. Overview

### 1.1 Philosophy
- Fail gracefully - never expose stack traces
- Be helpful - guide users to resolution
- Be secure - never leak sensitive information
- Be observable - log everything for debugging

### 1.2 Security
- Generic messages for auth errors
- Rate limit error responses
- Sanitize all error outputs

## 2. Error Categories

| Code | Category | HTTP Range |
|------|----------|------------|
| VAL | Validation | 400 |
| AUTH | Authentication | 401 |
| AUTHZ | Authorization | 403 |
| BIZ | Business | 422 |
| RES | Resource | 404 |
| SYS | System | 500 |
| EXT | External | 502, 503 |

## 3. Key Error Codes

| Code | Message | HTTP |
|------|---------|------|
| ERR-VAL-001 | Required field missing | 400 |
| ERR-AUTH-001 | Session expired | 401 |
| ERR-BIZ-001 | Insufficient stock | 422 |
| ERR-RES-001 | Order not found | 404 |
| ERR-SYS-001 | Internal error | 500 |

## 4. Exception Handling

```java
@ControllerAdvice
public class GlobalExceptionHandler {

    @ExceptionHandler(ValidationException.class)
    public ResponseEntity<ErrorResponse> handleValidation(
            ValidationException ex) {
        log.warn("Validation error: {}", ex.getMessage());
        return ResponseEntity
            .badRequest()
            .body(ErrorResponse.validation(ex));
    }

    @ExceptionHandler(Exception.class)
    public ResponseEntity<ErrorResponse> handleGeneric(
            Exception ex) {
        log.error("Unexpected error", ex);
        alertService.sendAlert(AlertLevel.CRITICAL, ex);
        return ResponseEntity
            .internalServerError()
            .body(ErrorResponse.generic());
    }
}
```

## 5. Alerting

| Condition | Action |
|-----------|--------|
| Error rate > 5% | Slack #alerts |
| ERR-SYS-* > 10/min | PagerDuty |
| ERR-AUTH-002 > 10/5min | Security team |
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | Error code structure defined? | ☐ |
| 2 | All error codes cataloged? | ☐ |
| 3 | User-friendly messages for all errors? | ☐ |
| 4 | Exception handling strategy defined? | ☐ |
| 5 | Logging standards documented? | ☐ |
| 6 | Alert rules configured? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | No sensitive info in messages? | ☐ |
| 2 | Messages are actionable? | ☐ |
| 3 | Consistent error response format? | ☐ |
| 4 | Recovery procedures documented? | ☐ |

### 6.3 Security

| # | Item | ✓ |
|---|------|---|
| 1 | Generic auth error messages? | ☐ |
| 2 | No stack traces to users? | ☐ |
| 3 | Security events logged separately? | ☐ |
| 4 | Rate limiting on error responses? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
