# Tổng Quan về Detail Design (詳細設計) theo Chuẩn IPA Japan

## 1. Giới Thiệu

### 1.1 Detail Design (詳細設計) là gì?

**Detail Design** (詳細設計 - Shousai Sekkei) là giai đoạn thiết kế chi tiết trong quy trình phát triển phần mềm theo chuẩn IPA Japan (Information-technology Promotion Agency). Đây là bước chuyển đổi từ Basic Design (基本設計) sang các đặc tả kỹ thuật đủ chi tiết để lập trình viên có thể triển khai code trực tiếp.

### 1.2 Vị Trí trong Quy Trình Phát Triển

```
要件定義 (Requirements Definition)
    ↓
基本設計 (Basic Design / Outline Design)
    ↓
【詳細設計 (Detail Design)】 ← Chúng ta đang ở đây
    ↓
製造 (Coding / Implementation)
    ↓
単体テスト (Unit Testing)
    ↓
結合テスト (Integration Testing)
    ↓
システムテスト (System Testing)
    ↓
運用・保守 (Operation & Maintenance)
```

### 1.3 Tiêu Chuẩn Tham Chiếu

| Tiêu Chuẩn | Mô Tả |
|------------|-------|
| **共通フレーム2013** (SLCP-JCF2013) | Chuẩn quy trình phát triển phần mềm của IPA Japan |
| **ISO/IEC 12207:2017** | Software life cycle processes |
| **JIS X 0160** | Quy trình vòng đời phần mềm (phiên bản Nhật) |

---

## 2. Sự Khác Biệt: Basic Design vs Detail Design

| Khía Cạnh | Basic Design (基本設計) | Detail Design (詳細設計) |
|-----------|------------------------|-------------------------|
| **Đối tượng độc giả** | Khách hàng, PM, Architect | Developers, Testers |
| **Mức độ chi tiết** | Tổng quan, high-level | Chi tiết, implementation-ready |
| **Ngôn ngữ** | Business-oriented | Technical, code-level |
| **Focus** | "What" - Làm gì | "How" - Làm như thế nào |
| **Screen Design** | Layout tổng quan | Từng component, validation rules |
| **Database** | ER Diagram, entities | Table structure, indexes, constraints |
| **Logic** | Business flow | Algorithm, pseudo-code |

---

## 3. Các Thành Phần của Detail Design

### 3.1 Danh Sách Tài Liệu

| # | Tài Liệu | Tên Tiếng Nhật | Mô Tả |
|---|----------|----------------|-------|
| 1 | System Overview | システム概要 | Tổng quan kiến trúc hệ thống |
| 2 | Module Design | モジュール設計 | Thiết kế class, method, logic |
| 3 | Screen Design | 画面設計 | Thiết kế giao diện chi tiết |
| 4 | Database Design | データベース設計 | Thiết kế database chi tiết |
| 5 | Interface Design | インターフェース設計 | Thiết kế API, integration |
| 6 | Batch Design | バッチ設計 | Thiết kế xử lý batch |
| 7 | Process Flow | 処理フロー | Luồng xử lý chi tiết |
| 8 | Error Handling | エラー処理 | Xử lý lỗi và exception |

### 3.2 Ma Trận Áp Dụng theo Loại Phần Mềm

| Tài Liệu | Web App | Mobile | Desktop | Batch | API/Backend | Embedded |
|----------|---------|--------|---------|-------|-------------|----------|
| System Overview | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Module Design | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Screen Design | ✅ | ✅ | ✅ | ❌ | ❌ | ⚠️ |
| Database Design | ✅ | ✅ | ✅ | ✅ | ✅ | ⚠️ |
| Interface Design | ✅ | ✅ | ⚠️ | ✅ | ✅ | ✅ |
| Batch Design | ⚠️ | ❌ | ❌ | ✅ | ⚠️ | ❌ |
| Process Flow | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| Error Handling | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

**Chú thích**: ✅ Bắt buộc | ⚠️ Tùy chọn | ❌ Không áp dụng

---

## 4. Nguyên Tắc Viết Detail Design

### 4.1 Nguyên Tắc Cơ Bản

1. **Đủ Chi Tiết để Code**
   - Developer có thể implement mà không cần hỏi thêm
   - Mọi logic phải rõ ràng, không mơ hồ

2. **Nhất Quán (Consistency)**
   - Cùng một khái niệm dùng cùng một thuật ngữ
   - Format thống nhất across documents

3. **Có Thể Trace (Traceability)**
   - Mỗi design item phải trace được về requirement
   - Mã hóa: REQ-001 → DD-001 → Module-001

4. **Có Thể Review**
   - Cấu trúc rõ ràng, dễ review
   - Có version control

### 4.2 Format Chuẩn cho Mỗi Section

```
┌─────────────────────────────────────────────────────────────┐
│ 1. MỤC ĐÍCH & PHẠM VI ÁP DỤNG (目的・適用範囲)              │
│    - Text mô tả                                             │
│    - Bảng applicability matrix                              │
├─────────────────────────────────────────────────────────────┤
│ 2. HƯỚNG DẪN VIẾT (作成方法)                                │
│    - Numbered list các bước                                 │
│    - Best practices                                         │
├─────────────────────────────────────────────────────────────┤
│ 3. CÁC THÀNH PHẦN BẮT BUỘC (必須項目)                       │
│    - Bảng liệt kê components                                │
│    - Mô tả từng component                                   │
├─────────────────────────────────────────────────────────────┤
│ 4. CẤU TRÚC CHUẨN (標準構成)                                │
│    - Text sections                                          │
│    - UML Diagrams                                           │
│    - Tables với column definitions                          │
├─────────────────────────────────────────────────────────────┤
│ 5. MẪU THAM KHẢO (サンプル)                                 │
│    - Template                                               │
│    - Ví dụ thực tế                                          │
└─────────────────────────────────────────────────────────────┘
```

---

## 5. UML Diagrams trong Detail Design

### 5.1 Mapping UML Diagrams với Tài Liệu

| UML Diagram | System Overview | Module Design | Screen Design | Database | Interface | Batch | Process Flow | Error Handling |
|-------------|-----------------|---------------|---------------|----------|-----------|-------|--------------|----------------|
| Class Diagram | ⚪ | ● | ⚪ | ⚪ | ⚪ | ⚪ | ⚪ | ⚪ |
| Sequence Diagram | ⚪ | ● | ⚪ | ⚪ | ● | ● | ● | ● |
| Activity Diagram | ⚪ | ⚪ | ⚪ | ⚪ | ⚪ | ● | ● | ⚪ |
| State Machine | ⚪ | ⚪ | ● | ⚪ | ⚪ | ● | ⚪ | ● |
| Component Diagram | ● | ⚪ | ⚪ | ⚪ | ● | ⚪ | ⚪ | ⚪ |
| ER Diagram | ⚪ | ⚪ | ⚪ | ● | ⚪ | ⚪ | ⚪ | ⚪ |
| Screen Transition | ⚪ | ⚪ | ● | ⚪ | ⚪ | ⚪ | ⚪ | ⚪ |

**Chú thích**: ● Chính (Primary) | ⚪ Phụ (Optional)

### 5.2 Công Cụ Vẽ Diagram

| Công Cụ | Loại | Đặc Điểm |
|---------|------|----------|
| **PlantUML** | Text-based | Version control friendly, CI/CD integration |
| **Draw.io** | GUI | Free, browser-based |
| **Lucidchart** | GUI | Collaboration, cloud-based |
| **Enterprise Architect** | Professional | Full UML support, expensive |
| **Astah** | Professional | Popular in Japan |
| **Mermaid** | Text-based | Markdown integration |

---

## 6. Quy Trình Tạo Detail Design

### 6.1 Input

- ✅ Basic Design Documents (基本設計書)
- ✅ Requirements Specification (要件定義書)
- ✅ System Architecture (システムアーキテクチャ)
- ✅ Coding Standards (コーディング規約)

### 6.2 Process

```
Step 1: Phân tích Basic Design
    ↓
Step 2: Breakdown thành modules/components
    ↓
Step 3: Design từng module chi tiết
    ↓
Step 4: Define interfaces giữa modules
    ↓
Step 5: Design database chi tiết
    ↓
Step 6: Document process flows
    ↓
Step 7: Define error handling
    ↓
Step 8: Internal Review
    ↓
Step 9: Customer Review (nếu cần)
    ↓
Step 10: Baseline & Handover
```

### 6.3 Output

- ✅ Detail Design Documents (詳細設計書)
- ✅ Screen Specifications (画面仕様書)
- ✅ Database Design (データベース設計書)
- ✅ Interface Specifications (インターフェース仕様書)
- ✅ Test Cases Draft (テストケース案)

---

## 7. Quality Checklist

### 7.1 Completeness Check

| # | Checkpoint | ✓ |
|---|------------|---|
| 1 | Tất cả requirements đã được cover? | ☐ |
| 2 | Tất cả screens đã có design chi tiết? | ☐ |
| 3 | Tất cả tables đã có column definitions? | ☐ |
| 4 | Tất cả APIs đã có request/response specs? | ☐ |
| 5 | Tất cả error cases đã được define? | ☐ |

### 7.2 Consistency Check

| # | Checkpoint | ✓ |
|---|------------|---|
| 1 | Naming convention nhất quán? | ☐ |
| 2 | Data types nhất quán giữa screen và DB? | ☐ |
| 3 | Error codes không trùng lặp? | ☐ |
| 4 | Cross-references chính xác? | ☐ |

### 7.3 Feasibility Check

| # | Checkpoint | ✓ |
|---|------------|---|
| 1 | Logic có thể implement được? | ☐ |
| 2 | Performance requirements khả thi? | ☐ |
| 3 | Security requirements đầy đủ? | ☐ |
| 4 | Integration với external systems rõ ràng? | ☐ |

---

## 8. Tài Liệu Tham Khảo

1. **IPA 共通フレーム2013** - https://www.ipa.go.jp/sec/softwareengineering/std/sec_std_frame2013.html
2. **ISO/IEC 12207:2017** - Software life cycle processes
3. **JIS X 0160** - ソフトウェアライフサイクルプロセス
4. **IPA 設計書サンプル** - https://www.ipa.go.jp/sec/reports/20180327.html

---

## 9. Danh Sách Tài Liệu Chi Tiết

Các tài liệu tiếp theo trong series này:

| File | Nội Dung |
|------|----------|
| [01-system-overview.md](01-system-overview.md) | システム概要 - System Overview |
| [02-module-design.md](02-module-design.md) | モジュール設計 - Module Design |
| [03-screen-design.md](03-screen-design.md) | 画面設計 - Screen Design |
| [04-database-design.md](04-database-design.md) | データベース設計 - Database Design |
| [05-interface-design.md](05-interface-design.md) | インターフェース設計 - Interface Design |
| [06-batch-design.md](06-batch-design.md) | バッチ設計 - Batch Design |
| [07-process-flow.md](07-process-flow.md) | 処理フロー - Process Flow |
| [08-error-handling.md](08-error-handling.md) | エラー処理 - Error Handling |

---

*Document Version: 1.0*
*Created: 2025-01-XX*
*Reference: IPA Japan 共通フレーム2013 (SLCP-JCF2013)*
