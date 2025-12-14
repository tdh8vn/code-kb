# Screen Design - 画面設計書

## 1. Mục Đích & Phạm Vi Áp Dụng (目的・適用範囲)

### 1.1 Mục Đích

**Screen Design (画面設計)** là tài liệu thiết kế chi tiết về giao diện người dùng, bao gồm:

- Layout chi tiết của từng screen
- Thông số kỹ thuật của từng UI component
- Validation rules cho input fields
- Screen transitions và navigation
- Responsive behavior (nếu web/mobile)
- Error messages và user feedback

### 1.2 Phân Biệt với Basic Design

| Khía Cạnh | Basic Design (画面設計) | Detail Design (画面設計) |
|-----------|------------------------|-------------------------|
| **Mức độ** | Wireframe, mockup | Pixel-perfect specs |
| **Nội dung** | Layout tổng quan | Từng field, button |
| **Validation** | Business rules | Technical validation |
| **Messages** | Ý tưởng | Exact text + format |

### 1.3 Phạm Vi Áp Dụng

| Loại Phần Mềm | Mức Độ | Ghi Chú |
|---------------|--------|---------|
| Web Application | ✅ **Bắt buộc** | Full screen specs |
| Mobile Application | ✅ **Bắt buộc** | Platform-specific UI |
| Desktop Application | ✅ **Bắt buộc** | Window/dialog specs |
| Batch Processing | ❌ **Không áp dụng** | Không có UI |
| API/Backend Only | ❌ **Không áp dụng** | Không có UI |
| Embedded (có UI) | ⚠️ **Tùy chọn** | Simple UI specs |
| CLI Application | ⚠️ **Tùy chọn** | Command specs thay thế |

---

## 2. Hướng Dẫn Viết (作成方法)

### 2.1 Các Bước Thực Hiện

```
Step 1: Thu thập wireframes từ Basic Design
    ↓
Step 2: Liệt kê tất cả screens
    ↓
Step 3: Define screen transitions
    ↓
Step 4: Detail từng screen (layout, components)
    ↓
Step 5: Define input validations
    ↓
Step 6: Define error messages
    ↓
Step 7: Define responsive breakpoints (if web)
    ↓
Step 8: Review với UI/UX team
```

### 2.2 Best Practices

#### 2.2.1 Naming Convention

| Type | Convention | Example |
|------|------------|---------|
| Screen ID | SCR-XXX | SCR-001 |
| Component ID | [ScreenID]-[Type]-[Number] | SCR-001-BTN-001 |
| Field ID | [ScreenID]-FLD-[Number] | SCR-001-FLD-001 |

#### 2.2.2 Design System Alignment

- Tham chiếu Design System tokens
- Dùng consistent spacing, colors, typography
- Document deviations từ design system

#### 2.2.3 Accessibility (a11y)

- Tab order specification
- ARIA labels
- Color contrast ratios
- Screen reader considerations

### 2.3 Nguyên Tắc Quan Trọng

1. **Pixel-Perfect Specs**
   - Exact dimensions, margins, paddings
   - Font sizes, weights, colors

2. **State Coverage**
   - Default state
   - Hover/Focus state
   - Error state
   - Disabled state
   - Loading state

3. **Edge Cases**
   - Empty states
   - Error states
   - Long text handling
   - Maximum data scenarios

---

## 3. Các Thành Phần Bắt Buộc (必須項目)

### 3.1 Danh Sách Components

| # | Component | Tên Tiếng Nhật | Bắt Buộc | Mô Tả |
|---|-----------|----------------|----------|-------|
| 1 | Screen List | 画面一覧 | ✅ | Danh sách tất cả screens |
| 2 | Screen Transition | 画面遷移図 | ✅ | Navigation flow |
| 3 | Screen Layout | 画面レイアウト | ✅ | Visual layout specs |
| 4 | Component List | 部品一覧 | ✅ | UI components per screen |
| 5 | Input Field Specs | 入力項目定義 | ✅ | Field specifications |
| 6 | Validation Rules | バリデーション | ✅ | Input validation |
| 7 | Error Messages | エラーメッセージ | ✅ | Error message catalog |
| 8 | Button Actions | ボタンアクション | ✅ | Button behavior |
| 9 | Responsive Design | レスポンシブ | ⚠️ | Breakpoints (web only) |
| 10 | Accessibility | アクセシビリティ | ⚠️ | a11y specifications |

### 3.2 Chi Tiết Từng Component

#### 3.2.1 Screen List
- Mã screen
- Tên screen (JP/EN)
- URL/Route
- Parent screen
- Access level

#### 3.2.2 Screen Transition
- Trigger events
- Source → Target screen
- Passed parameters
- Conditions

#### 3.2.3 Screen Layout
- Wire-frame với annotations
- Grid system used
- Spacing specifications
- Responsive variations

#### 3.2.4 Input Field Specs
- Field type
- Max/min length
- Required/Optional
- Default value
- Placeholder text

---

## 4. Cấu Trúc Chuẩn (標準構成)

### 4.1 Text Sections

| Section | Nội Dung | Format |
|---------|----------|--------|
| Screen Description | Mô tả mục đích screen | Prose, 1-2 sentences |
| User Story | User story liên quan | "As a [user], I want to..." |
| Prerequisites | Điều kiện truy cập | Bullet points |
| Notes | Ghi chú đặc biệt | Bullet points |

### 4.2 Diagram Sections

#### 4.2.1 Screen Transition Diagram (UML State Machine)

**Mục đích**: Hiển thị navigation flow

**PlantUML Example**:
```plantuml
@startuml
skinparam state {
    BackgroundColor LightBlue
    BorderColor DarkBlue
}

[*] --> LoginScreen

LoginScreen --> DashboardScreen : Login Success
LoginScreen --> LoginScreen : Login Failed

DashboardScreen --> OrderListScreen : Click "Orders"
DashboardScreen --> ProductListScreen : Click "Products"
DashboardScreen --> ProfileScreen : Click "Profile"
DashboardScreen --> LoginScreen : Logout

OrderListScreen --> OrderDetailScreen : Select Order
OrderListScreen --> CreateOrderScreen : Click "New Order"

OrderDetailScreen --> OrderListScreen : Back
OrderDetailScreen --> EditOrderScreen : Click "Edit"

CreateOrderScreen --> OrderDetailScreen : Save Success
CreateOrderScreen --> OrderListScreen : Cancel

@enduml
```

**Elements cần có**:
- State (Screen)
- Transition (Navigation)
- Guard conditions
- Entry/Exit actions

#### 4.2.2 Screen Layout Diagram

**Mục đích**: Hiển thị visual layout với annotations

**Format**: Wireframe + numbered annotations

```
┌─────────────────────────────────────────────────────────┐
│ [1] Header                                              │
│ ┌─────────────────────────────────────────────────────┐│
│ │ Logo    [2]Navigation         [3]User Menu          ││
│ └─────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────┤
│                                                         │
│ [4] Page Title                                          │
│                                                         │
│ ┌─────────────────────┐ ┌─────────────────────────────┐│
│ │ [5] Search Box      │ │ [6] Filter Dropdown         ││
│ └─────────────────────┘ └─────────────────────────────┘│
│                                                         │
│ ┌─────────────────────────────────────────────────────┐│
│ │ [7] Data Table                                      ││
│ │ ┌───────┬───────┬───────┬───────┬───────┐          ││
│ │ │ Col1  │ Col2  │ Col3  │ Col4  │ Action│          ││
│ │ ├───────┼───────┼───────┼───────┼───────┤          ││
│ │ │       │       │       │       │ [8]   │          ││
│ │ │       │       │       │       │ Edit  │          ││
│ │ │       │       │       │       │ Delete│          ││
│ │ └───────┴───────┴───────┴───────┴───────┘          ││
│ └─────────────────────────────────────────────────────┘│
│                                                         │
│ [9] Pagination: << < 1 2 3 4 5 > >>                    │
│                                                         │
│ ┌─────────────────────────────────────────────────────┐│
│ │ [10] Footer                                         ││
│ └─────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

### 4.3 Table Sections

#### 4.3.1 Screen List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Screen ID | String | Mã định danh (SCR-XXX) |
| Screen Name (JP) | String | Tên tiếng Nhật |
| Screen Name (EN) | String | Tên tiếng Anh |
| URL/Route | String | URL path |
| Parent Screen | String | Screen cha |
| Access Level | Enum | Public / Authenticated / Admin |
| Related Requirements | List | Requirements |

**Example**:

| Screen ID | Name (JP) | Name (EN) | URL | Parent | Access | Req |
|-----------|-----------|-----------|-----|--------|--------|-----|
| SCR-001 | ログイン | Login | /login | - | Public | REQ-001 |
| SCR-002 | ダッシュボード | Dashboard | /dashboard | - | Auth | REQ-002 |
| SCR-003 | 注文一覧 | Order List | /orders | SCR-002 | Auth | REQ-010 |
| SCR-004 | 注文詳細 | Order Detail | /orders/:id | SCR-003 | Auth | REQ-010 |
| SCR-005 | 注文作成 | Create Order | /orders/new | SCR-003 | Auth | REQ-011 |

#### 4.3.2 Component List Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Component ID | String | Mã component |
| Component Type | Enum | Button / Input / Table / etc. |
| Label (JP) | String | Label tiếng Nhật |
| Label (EN) | String | Label tiếng Anh |
| Position | String | Vị trí trong layout |
| Required | Boolean | Bắt buộc hay không |
| Default Value | String | Giá trị mặc định |

**Example - Order List Screen (SCR-003)**:

| ID | Type | Label (JP) | Label (EN) | Position | Required | Default |
|----|------|------------|------------|----------|----------|---------|
| SCR-003-FLD-001 | TextInput | 検索 | Search | [5] | No | - |
| SCR-003-SEL-001 | Dropdown | ステータス | Status | [6] | No | "All" |
| SCR-003-TBL-001 | DataTable | 注文一覧 | Order List | [7] | - | - |
| SCR-003-BTN-001 | Button | 新規作成 | Create New | Above [7] | - | - |
| SCR-003-BTN-002 | IconButton | 編集 | Edit | [8] | - | - |
| SCR-003-BTN-003 | IconButton | 削除 | Delete | [8] | - | - |
| SCR-003-PAG-001 | Pagination | - | - | [9] | - | Page 1 |

#### 4.3.3 Input Field Specification Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Field ID | String | Mã field |
| Field Name | String | Tên field |
| Data Type | Enum | String / Number / Date / Email / etc. |
| Max Length | Number | Độ dài tối đa |
| Min Length | Number | Độ dài tối thiểu |
| Required | Boolean | Bắt buộc |
| Format | String | Định dạng (regex) |
| Input Mask | String | Mask hiển thị |
| Placeholder | String | Placeholder text |
| Help Text | String | Tooltip/help |

**Example - Create Order Screen (SCR-005)**:

| Field ID | Name | Type | Max | Min | Required | Format | Placeholder |
|----------|------|------|-----|-----|----------|--------|-------------|
| SCR-005-FLD-001 | Customer Name | String | 100 | 1 | Yes | - | "Enter customer name" |
| SCR-005-FLD-002 | Email | Email | 255 | 5 | Yes | RFC 5322 | "email@example.com" |
| SCR-005-FLD-003 | Phone | Phone | 15 | 10 | No | ^\d{2,4}-\d{2,4}-\d{4}$ | "03-1234-5678" |
| SCR-005-FLD-004 | Quantity | Integer | 9999 | 1 | Yes | ^\d+$ | "1" |
| SCR-005-FLD-005 | Order Date | Date | - | - | Yes | YYYY-MM-DD | Today |
| SCR-005-FLD-006 | Notes | TextArea | 500 | 0 | No | - | "Additional notes..." |

#### 4.3.4 Validation Rules Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Rule ID | String | Mã rule |
| Field ID | String | Field áp dụng |
| Rule Type | Enum | Required / Format / Range / Custom |
| Condition | Text | Điều kiện |
| Error Message ID | String | Reference to error message |
| Priority | Number | Thứ tự check |

**Example**:

| Rule ID | Field ID | Type | Condition | Error Msg ID | Priority |
|---------|----------|------|-----------|--------------|----------|
| VAL-001 | SCR-005-FLD-001 | Required | NOT NULL | ERR-001 | 1 |
| VAL-002 | SCR-005-FLD-001 | MaxLength | length <= 100 | ERR-002 | 2 |
| VAL-003 | SCR-005-FLD-002 | Required | NOT NULL | ERR-001 | 1 |
| VAL-004 | SCR-005-FLD-002 | Format | Valid email | ERR-003 | 2 |
| VAL-005 | SCR-005-FLD-004 | Required | NOT NULL | ERR-001 | 1 |
| VAL-006 | SCR-005-FLD-004 | Range | 1 <= value <= 9999 | ERR-004 | 2 |

#### 4.3.5 Error Messages Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Error ID | String | Mã error |
| Category | Enum | Validation / System / Business |
| Message (JP) | String | Message tiếng Nhật |
| Message (EN) | String | Message tiếng Anh |
| Display Type | Enum | Inline / Toast / Modal / Page |
| Style | Enum | Error / Warning / Info |

**Example**:

| Error ID | Category | Message (JP) | Message (EN) | Display | Style |
|----------|----------|--------------|--------------|---------|-------|
| ERR-001 | Validation | この項目は必須です | This field is required | Inline | Error |
| ERR-002 | Validation | {max}文字以内で入力してください | Maximum {max} characters allowed | Inline | Error |
| ERR-003 | Validation | 有効なメールアドレスを入力してください | Please enter a valid email address | Inline | Error |
| ERR-004 | Validation | {min}から{max}の範囲で入力してください | Value must be between {min} and {max} | Inline | Error |
| ERR-005 | System | システムエラーが発生しました | A system error occurred | Modal | Error |
| ERR-006 | Business | 在庫が不足しています | Insufficient stock | Toast | Warning |

#### 4.3.6 Button Actions Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Button ID | String | Mã button |
| Label | String | Text hiển thị |
| Action Type | Enum | Submit / Navigate / API Call / Modal |
| Target | String | Target screen/API |
| Confirmation | Boolean | Cần confirm? |
| Confirmation Message | String | Message confirm |

**Example**:

| Button ID | Label | Action | Target | Confirm? | Confirm Message |
|-----------|-------|--------|--------|----------|-----------------|
| SCR-005-BTN-001 | 保存 (Save) | Submit | POST /api/orders | No | - |
| SCR-005-BTN-002 | キャンセル (Cancel) | Navigate | SCR-003 | Yes | "変更を破棄しますか？" |
| SCR-003-BTN-003 | 削除 (Delete) | API Call | DELETE /api/orders/:id | Yes | "本当に削除しますか？" |

#### 4.3.7 Responsive Breakpoints Table

| Column | Data Type | Mô Tả |
|--------|-----------|-------|
| Breakpoint | String | Tên breakpoint |
| Min Width | Number | Minimum width (px) |
| Max Width | Number | Maximum width (px) |
| Layout Changes | Text | Thay đổi layout |
| Hidden Components | List | Components ẩn |

**Example**:

| Breakpoint | Min | Max | Layout Changes | Hidden |
|------------|-----|-----|----------------|--------|
| Mobile | 0 | 599 | Single column, hamburger menu | Desktop nav |
| Tablet | 600 | 959 | 2 columns, collapsed sidebar | - |
| Desktop | 960 | 1279 | Full layout | - |
| Wide | 1280 | ∞ | Centered max-width 1200px | - |

---

## 5. Mẫu Tham Khảo (サンプル)

### 5.1 Template Structure

```markdown
# Screen Design - [Screen Name]

## Document Information
| Item | Value |
|------|-------|
| Screen ID | SCR-XXX |
| Screen Name | [JP] / [EN] |
| URL | /path |
| Version | 1.0 |
| Last Updated | YYYY-MM-DD |

## 1. Overview

### 1.1 Purpose
[Screen purpose description]

### 1.2 User Story
As a [user type], I want to [action] so that [benefit].

### 1.3 Prerequisites
- [Condition 1]
- [Condition 2]

## 2. Screen Layout

### 2.1 Layout Diagram
[ASCII wireframe or image reference]

### 2.2 Layout Annotations
| # | Component | Description |
|---|-----------|-------------|
| [1] | Header | ... |
| [2] | ... | ... |

## 3. Component Specifications

### 3.1 Component List
[Component table]

### 3.2 Component Details

#### [Component Name 1]
- Type: [type]
- Size: [dimensions]
- States: [default, hover, active, disabled]

## 4. Input Fields

### 4.1 Field List
[Input field table]

### 4.2 Validation Rules
[Validation table]

## 5. Actions & Navigation

### 5.1 Button Actions
[Button actions table]

### 5.2 Navigation
[Screen transition from this screen]

## 6. Error Handling

### 6.1 Validation Errors
[Field-level errors]

### 6.2 System Errors
[System error handling]

## 7. Responsive Design (if applicable)
[Breakpoints and adaptations]

## 8. Accessibility
- Tab order: [1] → [2] → [3]
- ARIA labels: [specifications]
```

### 5.2 Ví Dụ Thực Tế: Order Creation Screen

```markdown
# Screen Design - Create Order Screen

## Document Information
| Item | Value |
|------|-------|
| Screen ID | SCR-005 |
| Screen Name | 注文作成 / Create Order |
| URL | /orders/new |
| Parent | SCR-003 (Order List) |
| Version | 1.0 |
| Last Updated | 2025-01-20 |

## 1. Overview

### 1.1 Purpose
This screen allows users to create a new order by entering
customer information and selecting products.

### 1.2 User Story
As a sales representative, I want to create orders for customers
so that I can process their purchases.

### 1.3 Prerequisites
- User is authenticated
- User has "create_order" permission
- At least one product exists in catalog

## 2. Screen Layout

### 2.1 Layout Diagram

```
┌─────────────────────────────────────────────────────────┐
│ [1] Header                                              │
├─────────────────────────────────────────────────────────┤
│                                                         │
│ [2] Breadcrumb: Dashboard > Orders > Create Order       │
│                                                         │
│ [3] Page Title: 新規注文作成 (Create New Order)          │
│                                                         │
│ ┌─────────────────────────────────────────────────────┐ │
│ │ [4] Customer Information                            │ │
│ │ ┌─────────────────────┐ ┌─────────────────────┐    │ │
│ │ │ Customer Name *     │ │ Email *             │    │ │
│ │ │ [____________]      │ │ [____________]      │    │ │
│ │ └─────────────────────┘ └─────────────────────┘    │ │
│ │ ┌─────────────────────┐ ┌─────────────────────┐    │ │
│ │ │ Phone               │ │ Order Date *        │    │ │
│ │ │ [____________]      │ │ [📅 2025-01-20]     │    │ │
│ │ └─────────────────────┘ └─────────────────────┘    │ │
│ └─────────────────────────────────────────────────────┘ │
│                                                         │
│ ┌─────────────────────────────────────────────────────┐ │
│ │ [5] Order Items                                     │ │
│ │ ┌───────────────┬─────────┬─────────┬───────┬────┐ │ │
│ │ │ Product       │ Price   │ Qty     │ Total │ X  │ │ │
│ │ ├───────────────┼─────────┼─────────┼───────┼────┤ │ │
│ │ │ [Dropdown ▼]  │ ¥1,000  │ [1]     │ ¥1,000│ 🗑 │ │ │
│ │ └───────────────┴─────────┴─────────┴───────┴────┘ │ │
│ │                                                     │ │
│ │ [+ Add Item]                                        │ │
│ │                                                     │ │
│ │ Subtotal: ¥1,000                                    │ │
│ │ Tax (10%): ¥100                                     │ │
│ │ Total: ¥1,100                                       │ │
│ └─────────────────────────────────────────────────────┘ │
│                                                         │
│ ┌─────────────────────────────────────────────────────┐ │
│ │ [6] Notes                                           │ │
│ │ ┌─────────────────────────────────────────────────┐ │ │
│ │ │                                                 │ │ │
│ │ │                                                 │ │ │
│ │ └─────────────────────────────────────────────────┘ │ │
│ └─────────────────────────────────────────────────────┘ │
│                                                         │
│ [7] Actions                                             │
│ ┌─────────────┐ ┌─────────────┐                        │
│ │ キャンセル    │ │ 保存        │                        │
│ └─────────────┘ └─────────────┘                        │
│                                                         │
│ [8] Footer                                              │
└─────────────────────────────────────────────────────────┘
```

## 3. Component Specifications

### 3.1 Component List

| ID | Type | Label | Position | Required |
|----|------|-------|----------|----------|
| SCR-005-FLD-001 | TextInput | Customer Name | [4] | Yes |
| SCR-005-FLD-002 | TextInput | Email | [4] | Yes |
| SCR-005-FLD-003 | TextInput | Phone | [4] | No |
| SCR-005-FLD-004 | DatePicker | Order Date | [4] | Yes |
| SCR-005-TBL-001 | EditableTable | Order Items | [5] | Yes |
| SCR-005-FLD-005 | TextArea | Notes | [6] | No |
| SCR-005-BTN-001 | Button | Cancel | [7] | - |
| SCR-005-BTN-002 | Button | Save | [7] | - |

## 4. Input Fields

### 4.1 Field Specifications

| Field ID | Type | Max | Min | Required | Format |
|----------|------|-----|-----|----------|--------|
| FLD-001 | String | 100 | 1 | Yes | - |
| FLD-002 | Email | 255 | 5 | Yes | RFC 5322 |
| FLD-003 | Phone | 15 | - | No | ^\d{2,4}-\d{2,4}-\d{4}$ |
| FLD-004 | Date | - | Today | Yes | YYYY-MM-DD |
| FLD-005 | Text | 500 | - | No | - |

### 4.2 Validation Rules

| Rule | Field | Condition | Error |
|------|-------|-----------|-------|
| VAL-001 | FLD-001 | NOT NULL | ERR-001 |
| VAL-002 | FLD-002 | Valid Email | ERR-003 |
| VAL-003 | FLD-004 | >= Today | ERR-007 |
| VAL-004 | TBL-001 | At least 1 item | ERR-008 |

## 5. Actions

| Button | Action | Target | Confirm? |
|--------|--------|--------|----------|
| Cancel | Navigate | SCR-003 | Yes |
| Save | POST API | /api/orders | No |

## 6. Error Messages

| ID | Message (JP) | Display |
|----|--------------|---------|
| ERR-001 | この項目は必須です | Inline |
| ERR-003 | 有効なメールアドレスを入力してください | Inline |
| ERR-007 | 過去の日付は選択できません | Inline |
| ERR-008 | 最低1つの商品を追加してください | Toast |
```

---

## 6. Checklist Review

### 6.1 Completeness

| # | Item | ✓ |
|---|------|---|
| 1 | All screens listed? | ☐ |
| 2 | Screen transition diagram complete? | ☐ |
| 3 | All input fields specified? | ☐ |
| 4 | All validation rules defined? | ☐ |
| 5 | All error messages documented? | ☐ |
| 6 | All button actions specified? | ☐ |

### 6.2 Quality

| # | Item | ✓ |
|---|------|---|
| 1 | Consistent with Basic Design? | ☐ |
| 2 | Follows Design System? | ☐ |
| 3 | Accessibility considered? | ☐ |
| 4 | Responsive design specified? | ☐ |

---

*Document Version: 1.0*
*Reference: IPA Japan 共通フレーム2013*
