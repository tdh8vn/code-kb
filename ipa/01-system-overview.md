# System Overview - システム概要設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**System Overview (システム概要)** là tài liệu mô tả tổng quan về kiến trúc hệ thống ở mức chi tiết, bao gồm:
- Cấu trúc tổng thể của hệ thống
- Các thành phần (components) và mối quan hệ giữa chúng
- Technology stack được sử dụng
- Deployment architecture
- Non-functional requirements (performance, security, scalability)

### 1.2 Phân Biệt với Basic Design

| Khía Cạnh | Basic Design | Detail Design - System Overview |
|-----------|--------------|--------------------------------|
| **Mức độ** | High-level architecture | Detailed component design |
| **Đối tượng** | Stakeholders, PM | Developers, DevOps |
| **Nội dung** | "Hệ thống gồm những gì" | "Hệ thống được xây dựng như thế nào" |
| **Technology** | Chưa specific | Cụ thể version, framework |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ Cần Thiết | Ghi Chú |
|---------------|------------------|---------|
| Web Application | ✅ **Bắt buộc** | Full stack architecture |
| Mobile Application | ✅ **Bắt buộc** | Client + Backend architecture |
| Desktop Application | ✅ **Bắt buộc** | Standalone hoặc client-server |
| Batch Processing | ✅ **Bắt buộc** | Processing pipeline architecture |
| API/Microservices | ✅ **Bắt buộc** | Service architecture |
| Embedded System | ✅ **Bắt buộc** | Hardware-software integration |
| Library/SDK | ⚠️ **Tùy chọn** | Chỉ cần nếu complex |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Thu thập thông tin từ Basic Design
    ↓
Step 2: Xác định các major components
    ↓
Step 3: Vẽ Component Diagram chi tiết
    ↓
Step 4: Document technology stack
    ↓
Step 5: Define deployment architecture
    ↓
Step 6: Document non-functional aspects
    ↓
Step 7: Review và finalize
```

### 2.2 Best Practices

1. **Start từ Basic Design**
   - Refine high-level architecture thành detailed components
   - Đảm bảo alignment với basic design decisions

2. **Rõ Ràng về Boundaries**
   - Mỗi component phải có clear responsibility
   - Define interfaces giữa components

3. **Technology Decisions Documented**
   - Ghi lại lý do chọn technology
   - Document alternatives đã consider

4. **Version Control**
   - Diagrams nên dùng text-based tools (PlantUML, Mermaid)
   - Dễ track changes trong Git

### 2.3 Nguyên Tắc Quan Trọng

| Nguyên Tắc | Mô Tả |
|------------|-------|
| **Separation of Concerns** | Mỗi component chỉ làm một việc |
| **Loose Coupling** | Components ít phụ thuộc nhau |
| **High Cohesion** | Related functions grouped together |
| **Single Source of Truth** | Một nơi duy nhất cho mỗi thông tin |

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | System Architecture Overview | システムアーキテクチャ概要 | ✅ | Tổng quan kiến trúc |
| 2 | Component List | コンポーネント一覧 | ✅ | Danh sách các components |
| 3 | Component Diagram | コンポーネント図 | ✅ | UML Component Diagram |
| 4 | Technology Stack | 技術スタック | ✅ | Chi tiết công nghệ sử dụng |
| 5 | Deployment Architecture | デプロイメント構成 | ✅ | Cách triển khai hệ thống |
| 6 | Integration Points | 外部連携 | ✅ | Điểm tích hợp với hệ thống khác |
| 7 | Security Architecture | セキュリティ構成 | ✅ | Kiến trúc bảo mật |
| 8 | Performance Requirements | 性能要件 | ⚠️ | Yêu cầu hiệu năng |
| 9 | Scalability Design | スケーラビリティ設計 | ⚠️ | Thiết kế mở rộng |
| 10 | Monitoring & Logging | 監視・ログ設計 | ⚠️ | Thiết kế giám sát |

### 3.2 Chi Tiết Từng Component

#### 3.2.1 System Architecture Overview
- Mô tả pattern được sử dụng (Layered, Microservices, Event-driven, etc.)
- High-level data flow
- Key architectural decisions

#### 3.2.2 Component List
- Tên component
- Responsibility
- Owner team
- Dependencies

#### 3.2.3 Technology Stack
- Programming languages
- Frameworks
- Databases
- Middleware
- Cloud services

#### 3.2.4 Deployment Architecture
- Infrastructure diagram
- Network topology
- Container/VM configuration
- CI/CD pipeline overview

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Overview | Tổng quan hệ thống | Prose, 1-2 paragraphs |
| Architecture Pattern | Pattern được áp dụng | Prose + bullet points |
| Key Decisions | Các quyết định kiến trúc quan trọng | Numbered list |
| Constraints | Các ràng buộc | Bullet points |
| Assumptions | Các giả định | Bullet points |

### 4.2 Diagram Sections

#### 4.2.1 Component Diagram (UML)

**Mục đích**: Hiển thị các components và dependencies

**PlantUML Example**:
```plantuml
@startuml
package "Presentation Layer" {
    [Web Frontend] as WF
    [Mobile App] as MA
}

package "Application Layer" {
    [API Gateway] as AG
    [Auth Service] as AS
    [Business Service] as BS
}

package "Data Layer" {
    [Database] as DB
    [Cache] as CH
    [Message Queue] as MQ
}

WF --> AG
MA --> AG
AG --> AS
AG --> BS
BS --> DB
BS --> CH
BS --> MQ
@enduml
```

**Các elements cần có**:
- Package (group related components)
- Component (individual service/module)
- Interface (exposed APIs)
- Dependency arrows (với label nếu cần)

#### 4.2.2 Deployment Diagram (UML)

**Mục đích**: Hiển thị physical deployment

**PlantUML Example**:
```plantuml
@startuml
node "AWS Cloud" {
    node "VPC" {
        node "Public Subnet" {
            [Load Balancer] as LB
        }
        node "Private Subnet" {
            [EC2: API Server] as API
            [EC2: Worker] as WRK
        }
        node "Data Subnet" {
            database "RDS: PostgreSQL" as DB
            database "ElastiCache: Redis" as CACHE
        }
    }
}

cloud "Internet" as NET
NET --> LB
LB --> API
API --> DB
API --> CACHE
API --> WRK
@enduml
```

#### 4.2.3 Network Diagram

**Mục đích**: Hiển thị network topology, firewalls, security groups

### 4.3 Table Sections

#### 4.3.1 Component List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Component ID | String | Mã định danh (e.g., COMP-001) |
| Component Name | String | Tên component |
| Type | Enum | Service / Library / Database / Queue |
| Responsibility | Text | Mô tả trách nhiệm |
| Technology | String | Tech stack |
| Owner | String | Team chịu trách nhiệm |
| Dependencies | List | Các components phụ thuộc |

**Example**:

| Component ID | Component Name | Type | Responsibility | Technology | Owner | Dependencies |
|--------------|----------------|------|----------------|------------|-------|--------------|
| COMP-001 | API Gateway | Service | Route requests, authentication | Kong | Platform Team | COMP-002, COMP-003 |
| COMP-002 | Auth Service | Service | User authentication, JWT | Node.js + Express | Auth Team | COMP-005 |
| COMP-003 | Order Service | Service | Order management | Java + Spring | Order Team | COMP-004, COMP-005 |
| COMP-004 | Message Queue | Queue | Async communication | RabbitMQ | Platform Team | - |
| COMP-005 | Primary Database | Database | Data persistence | PostgreSQL | DBA Team | - |

#### 4.3.2 Technology Stack Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Category | String | Phân loại (Frontend, Backend, Database, etc.) |
| Technology | String | Tên công nghệ |
| Version | String | Version cụ thể |
| Purpose | Text | Mục đích sử dụng |
| License | String | Loại license |
| Alternative Considered | Text | Các lựa chọn đã xem xét |

**Example**:

| Category | Technology | Version | Purpose | License | Alternative Considered |
|----------|------------|---------|---------|---------|----------------------|
| Frontend | React | 18.2.0 | UI Framework | MIT | Vue.js, Angular |
| Backend | Spring Boot | 3.1.0 | API Framework | Apache 2.0 | Node.js, Django |
| Database | PostgreSQL | 15.4 | Primary RDBMS | PostgreSQL | MySQL, Oracle |
| Cache | Redis | 7.2 | Caching, Session | BSD | Memcached |
| Message Queue | RabbitMQ | 3.12 | Async messaging | MPL 2.0 | Kafka, SQS |

#### 4.3.3 Integration Points Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Integration ID | String | Mã định danh |
| External System | String | Tên hệ thống ngoài |
| Direction | Enum | Inbound / Outbound / Bidirectional |
| Protocol | String | HTTP, SFTP, MQ, etc. |
| Data Format | String | JSON, XML, CSV |
| Authentication | String | OAuth, API Key, mTLS |
| Owner | String | Team chịu trách nhiệm |

#### 4.3.4 Non-Functional Requirements Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| NFR ID | String | Mã định danh |
| Category | Enum | Performance / Security / Availability / Scalability |
| Requirement | Text | Mô tả yêu cầu |
| Target | String | Mục tiêu cụ thể |
| Measurement | Text | Cách đo lường |

**Example**:

| NFR ID | Category | Requirement | Target | Measurement |
|--------|----------|-------------|--------|-------------|
| NFR-001 | Performance | API Response Time | < 200ms (P95) | APM monitoring |
| NFR-002 | Performance | Throughput | 1000 req/sec | Load testing |
| NFR-003 | Availability | Uptime | 99.9% | Monitoring dashboard |
| NFR-004 | Security | Data Encryption | AES-256 at rest, TLS 1.3 in transit | Security audit |
| NFR-005 | Scalability | Auto-scaling | 2-10 instances | CloudWatch metrics |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# System Overview - [Project Name]

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-SYS-001 |
| Version | 1.0 |
| Author | [Name] |
| Created Date | YYYY-MM-DD |
| Last Updated | YYYY-MM-DD |

## 1. Introduction
### 1.1 Purpose
[Describe the purpose of this document]

### 1.2 Scope
[Define what is included/excluded]

### 1.3 References
[List related documents]

## 2. System Architecture

### 2.1 Architecture Pattern
[Describe the architecture pattern used]

### 2.2 Component Diagram
[Insert PlantUML diagram]

### 2.3 Component List
[Insert component table]

## 3. Technology Stack
[Insert technology stack table]

## 4. Deployment Architecture

### 4.1 Infrastructure Overview
[Describe infrastructure]

### 4.2 Deployment Diagram
[Insert deployment diagram]

### 4.3 Environment Configuration
[Describe environments: Dev, Staging, Production]

## 5. Integration Points
[Insert integration table]

## 6. Security Architecture

### 6.1 Authentication & Authorization
[Describe auth mechanisms]

### 6.2 Data Security
[Describe encryption, data protection]

### 6.3 Network Security
[Describe firewalls, security groups]

## 7. Non-Functional Requirements
[Insert NFR table]

## 8. Monitoring & Logging

### 8.1 Monitoring Strategy
[Describe monitoring approach]

### 8.2 Logging Strategy
[Describe logging approach]

## Appendix A: Glossary
[Define technical terms]

## Appendix B: Change History
| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | YYYY-MM-DD | [Name] | Initial version |
```

### 5.2 Ví Dụ Thực Tế: E-Commerce System

```markdown
# System Overview - E-Commerce Platform

## Document Information
| Item | Value |
|------|-------|
| Document ID | DD-SYS-001 |
| Version | 1.0 |
| Project | E-Commerce Platform |
| Author | Tanaka Taro |
| Created Date | 2025-01-15 |

## 1. Introduction

### 1.1 Purpose
This document describes the detailed system architecture of the
E-Commerce Platform, providing technical specifications for
development teams.

### 1.2 Scope
- Web frontend application
- Backend microservices
- Database design overview
- Cloud infrastructure

## 2. System Architecture

### 2.1 Architecture Pattern
The system follows a **Microservices Architecture** with the
following characteristics:
- Service-based decomposition by business domain
- API Gateway for routing and authentication
- Event-driven communication via message queue
- Database per service pattern

### 2.2 Component Diagram

```plantuml
@startuml
skinparam componentStyle uml2

package "Client Layer" {
    [Web App] as WA
    [Mobile App] as MA
}

package "API Layer" {
    [API Gateway] as GW
}

package "Service Layer" {
    [User Service] as US
    [Product Service] as PS
    [Order Service] as OS
    [Payment Service] as PAY
    [Notification Service] as NS
}

package "Data Layer" {
    database "User DB" as UDB
    database "Product DB" as PDB
    database "Order DB" as ODB
    queue "Message Queue" as MQ
    database "Cache" as CACHE
}

WA --> GW
MA --> GW
GW --> US
GW --> PS
GW --> OS
GW --> PAY
US --> UDB
PS --> PDB
PS --> CACHE
OS --> ODB
OS --> MQ
MQ --> PAY
MQ --> NS
@enduml
```

### 2.3 Component List

| ID | Name | Type | Technology | Responsibility |
|----|------|------|------------|----------------|
| COMP-001 | Web App | Frontend | React 18 | Customer web interface |
| COMP-002 | Mobile App | Frontend | React Native | Customer mobile app |
| COMP-003 | API Gateway | Service | Kong | Routing, auth, rate limiting |
| COMP-004 | User Service | Service | Node.js | User management, auth |
| COMP-005 | Product Service | Service | Java Spring | Product catalog |
| COMP-006 | Order Service | Service | Java Spring | Order processing |
| COMP-007 | Payment Service | Service | Node.js | Payment processing |
| COMP-008 | Notification | Service | Python | Email, SMS, Push |

## 3. Technology Stack

| Category | Technology | Version | Purpose |
|----------|------------|---------|---------|
| Frontend | React | 18.2 | Web UI framework |
| Frontend | React Native | 0.72 | Mobile development |
| Backend | Node.js | 20 LTS | User, Payment services |
| Backend | Java Spring Boot | 3.1 | Product, Order services |
| Database | PostgreSQL | 15 | Primary database |
| Cache | Redis | 7.2 | Session, caching |
| Queue | RabbitMQ | 3.12 | Async messaging |
| Gateway | Kong | 3.4 | API Gateway |

## 4. Deployment Architecture

### 4.1 Infrastructure

```plantuml
@startuml
node "AWS" {
    node "VPC: 10.0.0.0/16" {
        node "Public Subnet" {
            [ALB] as LB
            [CloudFront] as CF
        }
        node "Private Subnet" {
            [EKS Cluster] as K8S
        }
        node "Data Subnet" {
            database "RDS PostgreSQL" as RDS
            database "ElastiCache Redis" as EC
            queue "Amazon MQ" as AMQ
        }
    }
    [S3: Static Assets] as S3
    [CloudWatch] as CW
}

cloud "Internet" as NET
NET --> CF
CF --> S3
CF --> LB
LB --> K8S
K8S --> RDS
K8S --> EC
K8S --> AMQ
@enduml
```

### 4.2 Environment Configuration

| Environment | Purpose | Configuration |
|-------------|---------|---------------|
| Development | Developer testing | Single instance, shared DB |
| Staging | QA testing | Scaled-down production mirror |
| Production | Live system | Full HA configuration |

## 5. Non-Functional Requirements

| ID | Category | Requirement | Target |
|----|----------|-------------|--------|
| NFR-001 | Performance | API Response | < 200ms (P95) |
| NFR-002 | Performance | Page Load | < 3s |
| NFR-003 | Availability | Uptime | 99.9% |
| NFR-004 | Scalability | Concurrent Users | 10,000 |
| NFR-005 | Security | Data Encryption | AES-256, TLS 1.3 |
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | Architecture pattern documented? | ☐ |
| 2 | All components listed? | ☐ |
| 3 | Component diagram included? | ☐ |
| 4 | Technology stack complete? | ☐ |
| 5 | Deployment architecture documented? | ☐ |
| 6 | Integration points identified? | ☐ |
| 7 | Security architecture defined? | ☐ |
| 8 | NFRs specified with targets? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | Consistent naming conventions? | ☐ |
| 2 | Diagrams readable and clear? | ☐ |
| 3 | No conflicting information? | ☐ |
| 4 | Traceable to Basic Design? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
